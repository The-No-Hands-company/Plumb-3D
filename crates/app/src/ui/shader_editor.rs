//! Visual Shader Node Editor (`ShaderNodeGraph`) UI panel with live PBR compilation.

mod toolbar;

use crate::state::AppState;
use crate::ui::shader_editor_nodes::{
    draw_node_inline_controls, node_header_color, node_sockets, node_title,
};
use graph_engine::{NodeData, ShaderNodeGraph};
use toolbar::draw_shader_toolbar;

/// Persistent UI state for the visual Shader Node Editor canvas.
#[derive(Debug, Clone)]
pub struct ShaderEditorState {
    pub pan: egui::Vec2,
    pub node_positions: Vec<[f32; 2]>,
    pub pending_output: Option<(usize, usize)>,
    pub auto_compile_live: bool,
}

impl Default for ShaderEditorState {
    fn default() -> Self {
        Self {
            pan: egui::Vec2::ZERO,
            node_positions: vec![[80.0, 90.0], [360.0, 110.0]],
            pending_output: None,
            auto_compile_live: true,
        }
    }
}

impl ShaderEditorState {
    fn ensure_positions(&mut self, count: usize) {
        while self.node_positions.len() < count {
            let idx = self.node_positions.len();
            let col = (idx % 3) as f32;
            let row = (idx / 3) as f32;
            self.node_positions
                .push([60.0 + col * 240.0, 70.0 + row * 170.0]);
        }
    }
}

/// Applies the compiled `ShaderNodeGraph` PBR material to the selected mesh's active slot.
pub fn apply_shader_graph_to_selection(state: &mut AppState) {
    let mut compiled = state.shader_node_graph.evaluate_to_pbr();
    if state.shader_node_graph.is_procedural() {
        match super::shader_graph_bake::bake_shader_graph_to_files(&state.shader_node_graph) {
            Ok(paths) => {
                compiled.albedo_texture_path = Some(paths.albedo.to_string_lossy().into_owned());
                compiled.normal_texture_path =
                    paths.normal.map(|p| p.to_string_lossy().into_owned());
                compiled.base_color = [1.0, 1.0, 1.0, compiled.base_color[3]];
            }
            Err(err) => state.set_status_message(format!("Shader bake failed: {err}")),
        }
    }
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else {
        return;
    };
    if let NodeData::Mesh { materials, .. } = &mut node.data {
        if materials.is_empty() {
            materials.push(compiled.clone());
        } else {
            let slot = state.active_material_slot.min(materials.len() - 1);
            materials[slot] = compiled.clone();
        }
        state.object_colors.insert(
            sel_id,
            [
                compiled.base_color[0],
                compiled.base_color[1],
                compiled.base_color[2],
            ],
        );
        state.object_materials.insert(
            sel_id,
            [
                compiled.metallic,
                compiled.roughness,
                compiled.emissive,
                compiled.texture_pattern as f32,
            ],
        );
    }
}

/// Draws the floating Shader Node Editor window when `state.show_shader_editor` is true.
pub fn draw_shader_editor(state: &mut AppState) {
    if !state.show_shader_editor {
        return;
    }
    let mut open = state.show_shader_editor;
    let mut changed = false;

    let ctx = state.egui_ctx.clone();
    egui::Window::new("Shader Node Editor")
        .open(&mut open)
        .default_size([960.0, 500.0])
        .resizable(true)
        .show(&ctx, |ui| {
            changed |= draw_shader_toolbar(ui, state);
            ui.separator();
            changed |= draw_shader_canvas(
                ui,
                &mut state.shader_editor_state,
                &mut state.shader_node_graph,
            );
        });

    state.show_shader_editor = open;
    if changed && state.shader_editor_state.auto_compile_live {
        apply_shader_graph_to_selection(state);
    }
}

fn draw_shader_canvas(
    ui: &mut egui::Ui,
    ed: &mut ShaderEditorState,
    graph: &mut ShaderNodeGraph,
) -> bool {
    let mut changed = false;
    ed.ensure_positions(graph.nodes.len());

    let (canvas_rect, canvas_resp) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let painter = ui.painter_at(canvas_rect);
    painter.rect_filled(canvas_rect, 4.0, egui::Color32::from_rgb(24, 26, 30));

    if canvas_resp.dragged_by(egui::PointerButton::Middle) {
        ed.pan += canvas_resp.drag_delta();
    }

    let mut out_positions: Vec<Vec<egui::Pos2>> = vec![Vec::new(); graph.nodes.len()];
    let mut in_positions: Vec<Vec<egui::Pos2>> = vec![Vec::new(); graph.nodes.len()];
    let mut pending_new_link: Option<(usize, usize, usize, usize)> = None;

    let card_w = 195.0;
    for idx in 0..graph.nodes.len() {
        let (inputs, outputs) = node_sockets(&graph.nodes[idx]);
        let title = node_title(&graph.nodes[idx]);
        let header_col = node_header_color(&graph.nodes[idx]);
        let pos = canvas_rect.min
            + egui::vec2(ed.node_positions[idx][0], ed.node_positions[idx][1])
            + ed.pan;
        let rows = inputs.len().max(outputs.len()).max(1) as f32;
        let card_h = 34.0 + rows * 18.0 + 48.0;
        let rect = egui::Rect::from_min_size(pos, egui::vec2(card_w, card_h));

        painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(38, 41, 48));
        painter.rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_gray(70)),
        );

        let header_rect = egui::Rect::from_min_size(pos, egui::vec2(card_w, 22.0));
        painter.rect_filled(header_rect, 6.0, header_col);
        painter.text(
            header_rect.left_center() + egui::vec2(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        );

        let drag_resp =
            ui.interact(header_rect, ui.id().with(("shader_hdr", idx)), egui::Sense::drag());
        if drag_resp.dragged() {
            ed.node_positions[idx][0] += drag_resp.drag_delta().x;
            ed.node_positions[idx][1] += drag_resp.drag_delta().y;
        }

        for (s_idx, label) in inputs.iter().enumerate() {
            let sy = pos.y + 34.0 + s_idx as f32 * 18.0;
            let sp = egui::pos2(pos.x, sy);
            in_positions[idx].push(sp);
            painter.circle_filled(sp, 5.0, egui::Color32::from_rgb(130, 195, 255));
            painter.text(
                sp + egui::vec2(8.0, 0.0),
                egui::Align2::LEFT_CENTER,
                *label,
                egui::FontId::proportional(11.0),
                egui::Color32::LIGHT_GRAY,
            );
            let s_rect = egui::Rect::from_center_size(sp, egui::vec2(14.0, 14.0));
            if ui
                .interact(s_rect, ui.id().with(("sh_in", idx, s_idx)), egui::Sense::click())
                .clicked()
            {
                if let Some((from_n, from_s)) = ed.pending_output.take() {
                    if from_n != idx {
                        pending_new_link = Some((from_n, from_s, idx, s_idx));
                    }
                }
            }
        }

        for (s_idx, label) in outputs.iter().enumerate() {
            let sy = pos.y + 34.0 + s_idx as f32 * 18.0;
            let sp = egui::pos2(pos.x + card_w, sy);
            out_positions[idx].push(sp);
            painter.circle_filled(sp, 5.0, egui::Color32::from_rgb(245, 195, 90));
            painter.text(
                sp - egui::vec2(8.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                *label,
                egui::FontId::proportional(11.0),
                egui::Color32::LIGHT_GRAY,
            );
            let s_rect = egui::Rect::from_center_size(sp, egui::vec2(14.0, 14.0));
            if ui
                .interact(s_rect, ui.id().with(("sh_out", idx, s_idx)), egui::Sense::click())
                .clicked()
            {
                ed.pending_output = Some((idx, s_idx));
            }
        }

        let body_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x + 8.0, pos.y + 34.0 + rows * 18.0),
            egui::vec2(card_w - 16.0, 42.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
            changed |= draw_node_inline_controls(ui, &mut graph.nodes[idx]);
        });
    }

    if let Some((from_n, from_s, to_n, to_s)) = pending_new_link {
        graph.link(from_n, from_s, to_n, to_s);
        changed = true;
    }

    for link in &graph.links {
        if let (Some(p0), Some(p1)) = (
            out_positions.get(link.from_node).and_then(|v| v.get(link.from_socket)),
            in_positions.get(link.to_node).and_then(|v| v.get(link.to_socket)),
        ) {
            let ctrl = ((*p1 - *p0).x.abs() * 0.45).max(36.0);
            let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                [
                    *p0,
                    *p0 + egui::vec2(ctrl, 0.0),
                    *p1 - egui::vec2(ctrl, 0.0),
                    *p1,
                ],
                false,
                egui::Color32::TRANSPARENT,
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(220, 190, 110)),
            );
            painter.add(bezier);
        }
    }

    changed
}
