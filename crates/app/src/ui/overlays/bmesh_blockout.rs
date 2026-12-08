use geo_kernel::bmesh_skeleton::SkeletonGraph;

use crate::state::AppState;
use crate::ui::actions::spawning::spawn_primitive_node;

/// Persistent UI state for Dust3D-style B-Mesh Skeleton-to-Base-Mesh blockout.
#[derive(Debug, Clone)]
pub struct BMeshBlockoutState {
    pub show_window: bool,
    pub skeleton: SkeletonGraph,
    pub selected_node_id: Option<u32>,
    pub subdiv_levels: u32,
}

impl Default for BMeshBlockoutState {
    fn default() -> Self {
        Self {
            show_window: false,
            skeleton: SkeletonGraph::humanoid_female_a_pose(),
            selected_node_id: Some(1),
            subdiv_levels: 1,
        }
    }
}

/// Draws the B-Mesh Skeleton Blockout floating window and live 3D skeleton overlay.
pub fn draw_bmesh_blockout_panel(state: &mut AppState) {
    if !state.bmesh_blockout.show_window {
        return;
    }

    draw_skeleton_viewport_overlay(state);

    let mut is_open = state.bmesh_blockout.show_window;
    let mut generate_clicked = false;
    let egui_ctx = state.egui_ctx.clone();

    egui::Window::new("B-Mesh Skeleton Blockout (Dust3D Style)")
        .open(&mut is_open)
        .default_size(egui::vec2(340.0, 440.0))
        .resizable(true)
        .show(&egui_ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Female A-Pose (1.70m)").clicked() {
                    state.bmesh_blockout.skeleton = SkeletonGraph::humanoid_female_a_pose();
                    state.bmesh_blockout.selected_node_id = Some(1);
                }
                if ui.small_button("Clear").clicked() {
                    let mut g = SkeletonGraph::new();
                    let root = g.add_node("Root", core_math::Vec3::new(0.0, 0.5, 0.0), 0.12, false);
                    state.bmesh_blockout.skeleton = g;
                    state.bmesh_blockout.selected_node_id = Some(root);
                }
            });

            ui.horizontal(|ui| {
                ui.label("SubD Smoothing:");
                ui.add(egui::Slider::new(&mut state.bmesh_blockout.subdiv_levels, 0..=2));
            });
            ui.separator();

            ui.label(egui::RichText::new("Skeleton Nodes (Select to edit Pos / Radius / Mirror):").strong());
            egui::ScrollArea::vertical()
                .max_height(170.0)
                .show(ui, |ui| {
                    for n in &state.bmesh_blockout.skeleton.nodes {
                        let sel = state.bmesh_blockout.selected_node_id == Some(n.id);
                        let lbl = format!(
                            "{}  (r={:.2}m{})",
                            n.name,
                            n.radius,
                            if n.mirror_x { ", MirrorX" } else { "" }
                        );
                        if ui.selectable_label(sel, lbl).clicked() {
                            state.bmesh_blockout.selected_node_id = Some(n.id);
                        }
                    }
                });

            ui.separator();
            if let Some(sel_id) = state.bmesh_blockout.selected_node_id {
                let mut add_child = false;
                if let Some(node) = state
                    .bmesh_blockout
                    .skeleton
                    .nodes
                    .iter_mut()
                    .find(|n| n.id == sel_id)
                {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut node.name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Pos:");
                        ui.add(egui::DragValue::new(&mut node.position.x).speed(0.01).prefix("X:"));
                        ui.add(egui::DragValue::new(&mut node.position.y).speed(0.01).prefix("Y:"));
                        ui.add(egui::DragValue::new(&mut node.position.z).speed(0.01).prefix("Z:"));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut node.radius, 0.01..=0.5).text("Radius"));
                        ui.checkbox(&mut node.mirror_x, "Mirror X");
                    });
                    if ui.small_button("+ Extrude Child Node").clicked() {
                        add_child = true;
                    }
                }
                if add_child {
                    if let Some(parent) = state
                        .bmesh_blockout
                        .skeleton
                        .nodes
                        .iter()
                        .find(|n| n.id == sel_id)
                        .cloned()
                    {
                        let child_pos = parent.position + core_math::Vec3::new(0.0, 0.2, 0.0);
                        let cid = state.bmesh_blockout.skeleton.add_node(
                            format!("{}_Ext", parent.name),
                            child_pos,
                            (parent.radius * 0.85).max(0.02),
                            parent.mirror_x,
                        );
                        state.bmesh_blockout.skeleton.connect(sel_id, cid);
                        state.bmesh_blockout.selected_node_id = Some(cid);
                    }
                }
            }

            ui.separator();
            if ui
                .button("Generate Base Mesh (+ Auto-Rig & UVs)")
                .on_hover_text("Skin the skeleton graph into a quad-dominant mesh with VertexGroup weights & UVs")
                .clicked()
            {
                generate_clicked = true;
            }
        });

    state.bmesh_blockout.show_window = is_open;

    if generate_clicked {
        match state
            .bmesh_blockout
            .skeleton
            .generate_mesh(state.bmesh_blockout.subdiv_levels)
        {
            Ok(res) => {
                let name = "BMesh_Character";
                state.interaction_mode = crate::types::InteractionMode::Object;
                spawn_primitive_node(state, name, res.mesh);
                state.set_status_message(format!(
                    "Generated B-Mesh Base Mesh with {} auto-rigged Vertex Groups!",
                    res.expanded_nodes.len()
                ));
            }
            Err(e) => state.set_status_message(format!("B-Mesh failed: {:?}", e)),
        }
    }
}

fn draw_skeleton_viewport_overlay(state: &AppState) {
    let w = state.surface_config.width as f32;
    let h = state.surface_config.height as f32;
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let vp_mat = state.camera.view_projection_matrix();
    let project = |p: core_math::Vec3| -> Option<egui::Pos2> {
        let clip = vp_mat * p.extend(1.0);
        if clip.w <= 0.001 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        Some(egui::pos2((ndc.x * 0.5 + 0.5) * w, (0.5 - ndc.y * 0.5) * h))
    };

    let (nodes, edges) = state.bmesh_blockout.skeleton.expand_mirrored();
    let by_id: std::collections::HashMap<u32, _> = nodes.iter().map(|n| (n.id, n)).collect();
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("bmesh_skeleton_overlay"),
    ));

    for e in &edges {
        if let (Some(a), Some(b)) = (by_id.get(&e.from_id), by_id.get(&e.to_id)) {
            if let (Some(sa), Some(sb)) = (project(a.position), project(b.position)) {
                painter.line_segment(
                    [sa, sb],
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(90, 210, 255)),
                );
            }
        }
    }
    for n in &nodes {
        if let Some(sp) = project(n.position) {
            let sel = state.bmesh_blockout.selected_node_id == Some(n.id);
            let col = if sel {
                egui::Color32::from_rgb(255, 210, 60)
            } else {
                egui::Color32::from_rgb(90, 210, 255)
            };
            painter.circle_filled(sp, if sel { 6.0_f32 } else { 4.0_f32 }, col);
        }
    }
}
