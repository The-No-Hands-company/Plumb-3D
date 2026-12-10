//! Visual Shader Node Editor (`ShaderNodeGraph`) UI panel with live PBR compilation.

use crate::state::AppState;
use crate::ui::shader_editor_nodes::{
    draw_node_inline_controls, node_header_color, node_sockets, node_title,
};
use graph_engine::{
    BuiltInPreset, GradientType, MathOp, MixBlendType, NodeData, ShaderNodeGraph, ShaderNodeKind,
    VoronoiFeature, WaveType,
};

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

fn draw_shader_toolbar(ui: &mut egui::Ui, state: &mut AppState) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        // ── Original nodes ───────────────────────────────────────────────────
        if ui.button("+ Principled").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::PrincipledBsdf {
                base_color: [0.8, 0.8, 0.8, 1.0],
                metallic: 0.0,
                roughness: 0.45,
                emissive: 0.0,
                ior: 1.45,
                subsurface: 0.0,
                coat: 0.0,
            });
            changed = true;
        }
        if ui.button("+ Mix Shader").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MixShader { factor: 0.5 });
            changed = true;
        }
        if ui.button("+ Color Ramp").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ColorRamp {
                stops: vec![(0.0, [0.1, 0.1, 0.1, 1.0]), (1.0, [0.95, 0.95, 0.95, 1.0])],
            });
            changed = true;
        }
        if ui.button("+ Fresnel").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Fresnel { ior: 1.45 });
            changed = true;
        }
        if ui.button("+ Bump").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Bump {
                strength: 0.5,
                distance: 0.1,
            });
            changed = true;
        }
        if ui.button("+ Normal Map").clicked() {
            state
                .shader_node_graph
                .add_node(ShaderNodeKind::NormalMap { strength: 1.0, texture_path: None });
            changed = true;
        }
        if ui.button("+ Mapping").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Mapping {
                offset: [0.0; 3],
                scale: [1.0; 3],
            });
            changed = true;
        }
        if ui.button("+ Image Tex").clicked() {
            state
                .shader_node_graph
                .add_node(ShaderNodeKind::ImageTexture { path: String::new() });
            changed = true;
        }
        if ui.button("+ Value").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Value(0.5));
            changed = true;
        }
        if ui.button("+ RGB").clicked() {
            state
                .shader_node_graph
                .add_node(ShaderNodeKind::Rgb([0.85, 0.45, 0.25, 1.0]));
            changed = true;
        }

        ui.separator();

        // ── BSDF nodes (v1.138.0) ────────────────────────────────────────────
        if ui.button("+ Glass").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GlassBsdf {
                color: [0.9, 0.95, 1.0, 1.0],
                roughness: 0.05,
                ior: 1.52,
            });
            changed = true;
        }
        if ui.button("+ Transparent").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::TransparentBsdf {
                color: [1.0, 1.0, 1.0, 1.0],
            });
            changed = true;
        }
        if ui.button("+ Glossy").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GlossyBsdf {
                color: [0.95, 0.95, 0.95, 1.0],
                roughness: 0.1,
            });
            changed = true;
        }
        if ui.button("+ Emission").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Emission {
                color: [1.0, 0.95, 0.8, 1.0],
                strength: 1.0,
            });
            changed = true;
        }
        if ui.button("+ SSS").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SubsurfaceScattering {
                color: [0.9, 0.65, 0.5, 1.0],
                scale: 0.3,
                sharpness: 0.0,
            });
            changed = true;
        }
        if ui.button("+ Vol.Scatter").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VolumeScatter {
                color: [0.5, 0.7, 1.0, 1.0],
                density: 1.0,
                anisotropy: 0.0,
            });
            changed = true;
        }
        if ui.button("+ Vol.Absorb").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VolumeAbsorption {
                color: [0.3, 0.6, 0.9, 1.0],
                density: 1.0,
            });
            changed = true;
        }

        ui.separator();

        // ── Texture nodes (v1.138.0) ─────────────────────────────────────────
        if ui.button("+ Noise").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::NoiseTexture {
                scale: 5.0,
                detail: 4.0,
                roughness: 0.5,
                distortion: 0.0,
            });
            changed = true;
        }
        if ui.button("+ Voronoi").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VoronoiTexture {
                scale: 5.0,
                feature: VoronoiFeature::F1,
            });
            changed = true;
        }
        if ui.button("+ Wave").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::WaveTexture {
                scale: 5.0,
                distortion: 0.0,
                detail: 2.0,
                wave_type: WaveType::Bands,
            });
            changed = true;
        }
        if ui.button("+ Checker").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CheckerTexture {
                color1: [0.1, 0.1, 0.1, 1.0],
                color2: [0.9, 0.9, 0.9, 1.0],
                scale: 5.0,
            });
            changed = true;
        }
        if ui.button("+ Gradient").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GradientTexture {
                gradient_type: GradientType::Linear,
            });
            changed = true;
        }
        if ui.button("+ Sky").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SkyTexture {
                sun_direction: [0.0, 1.0, 0.0],
                turbidity: 2.0,
            });
            changed = true;
        }

        ui.separator();

        // ── Utility nodes (v1.138.0) ─────────────────────────────────────────
        if ui.button("+ Math").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MathNode {
                operation: MathOp::Multiply,
                value1: 1.0,
                value2: 1.0,
                clamp_result: false,
            });
            changed = true;
        }
        if ui.button("+ RGB→BW").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RgbToBw);
            changed = true;
        }
        if ui.button("+ Mix RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MixRgb {
                blend_type: MixBlendType::Mix,
                factor: 0.5,
            });
            changed = true;
        }
        if ui.button("+ RGB Curves").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RgbCurves {
                points: vec![(0.0, 0.0), (1.0, 1.0)],
            });
            changed = true;
        }
        if ui.button("+ Hue/Sat").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::HueSatValue {
                hue: 0.0,
                saturation: 1.0,
                value: 1.0,
                factor: 1.0,
            });
            changed = true;
        }
        if ui.button("+ AO").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::AmbientOcclusion {
                samples: 16,
                distance: 1.0,
            });
            changed = true;
        }
        if ui.button("+ Displace").clicked() {
            state
                .shader_node_graph
                .add_node(ShaderNodeKind::Displacement { scale: 0.1, midlevel: 0.5 });
            changed = true;
        }
        if ui.button("+ World").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::WorldShader {
                sky_top: [0.14, 0.22, 0.36],
                sky_horizon: [0.32, 0.36, 0.44],
                ambient: [0.08, 0.08, 0.10],
                sun_intensity: 1.0,
            });
            changed = true;
        }

        ui.separator();

        // ── Material presets ─────────────────────────────────────────────────
        egui::ComboBox::from_id_salt("mat_preset")
            .selected_text("Presets…")
            .show_ui(ui, |ui| {
                for &preset in BuiltInPreset::ALL {
                    if ui.selectable_label(false, preset.label()).clicked() {
                        state.shader_node_graph = preset.build_graph();
                        state.shader_editor_state.node_positions.clear();
                        changed = true;
                    }
                }
            });

        ui.separator();

        ui.checkbox(&mut state.shader_editor_state.auto_compile_live, "Live");
        if ui.button("Compile & Apply").clicked() {
            apply_shader_graph_to_selection(state);
            state.set_status_message("Compiled ShaderNodeGraph to active material slot");
        }
        if ui.button("Reset").clicked() {
            state.shader_node_graph = ShaderNodeGraph::new_principled("Material.001");
            state.shader_editor_state = ShaderEditorState::default();
            changed = true;
        }
    });
    changed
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
