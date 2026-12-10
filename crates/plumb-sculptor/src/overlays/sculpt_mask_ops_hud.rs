//! Sculpt Mask Operations Floating HUD (v2.6.0).
//!
//! One-click access to grow/shrink/blur the sculpt mask, extract the masked
//! region as a new mesh node, auto-mask by surface curvature, and step backward
//! through the sculpt history ring buffer.

use core_math::Transform;
use graph_engine::{NodeData, SceneNode};

use app::state::AppState;

/// Grows the active mesh sculpt mask outward one vertex ring.
pub fn grow_mask(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.grow_sculpt_mask(0.5);
    state.set_status_message("Mask: Grow applied");
    state.window.request_redraw();
}

/// Shrinks the active mesh sculpt mask inward one vertex ring.
pub fn shrink_mask(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.shrink_sculpt_mask(0.5);
    state.set_status_message("Mask: Shrink applied");
    state.window.request_redraw();
}

/// Blurs (smooths) the active mesh sculpt mask over three Laplacian passes.
pub fn blur_mask(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.blur_sculpt_mask(3);
    state.set_status_message("Mask: Blur (3 passes) applied");
    state.window.request_redraw();
}

/// Extracts all faces above the mask threshold into a new scene mesh node.
pub fn extract_masked_mesh(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Mask Extract: Select a mesh node first");
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        state.set_status_message("Mask Extract: Active object is not a mesh");
        return;
    };
    let extracted = base_mesh.extract_masked_mesh(0.5);
    if extracted.vertices.is_empty() {
        state.set_status_message("Mask Extract: No vertices above threshold (paint some mask first)");
        return;
    }
    let vert_count = extracted.vertices.len();
    let new_node = SceneNode::new_mesh("Mask Extract", Transform::default(), extracted);
    let new_id = state.scene.nodes.insert(new_node);
    state.selected_node = Some(new_id);
    state.sync_gpu_meshes();
    state.set_status_message(format!("Mask Extract: New mesh with {} vertices created", vert_count));
    state.window.request_redraw();
}

/// Auto-masks the active mesh by surface curvature (concave areas get higher mask).
pub fn mask_from_curvature(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.update_normals();
    base_mesh.mask_from_curvature(0.8);
    state.set_status_message("Mask: Curvature mask applied (strength 0.8)");
    state.window.request_redraw();
}

/// Undoes the last sculpt stroke via the history ring buffer.
pub fn sculpt_undo(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    if state.sculpt_history.undo(base_mesh) {
        node.is_dirty = true;
        state.sync_gpu_meshes();
        state.set_status_message(format!(
            "Sculpt Undo: {} step(s) remaining",
            state.sculpt_history.len()
        ));
        state.window.request_redraw();
    } else {
        state.set_status_message("Sculpt Undo: Nothing left to undo");
    }
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_mask_ops_hud_active {
        return;
    }

    let hud_pos = egui::pos2(10.0, 260.0);
    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let history_len = state.sculpt_history.len();

    egui::Area::new(egui::Id::new("sculpt_mask_ops_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 22, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(100, 180, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(190.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("◼ MASK OPS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(100, 180, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                    ).frame(false))
                                    .on_hover_text("Close HUD")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();
                        ui.add_space(2.0);

                        // Mask operation buttons
                        ui.columns(2, |cols| {
                            if cols[0].button("+ Grow").on_hover_text("Expand mask one vertex ring").clicked() {
                                op = Some("grow");
                            }
                            if cols[1].button("− Shrink").on_hover_text("Contract mask one vertex ring").clicked() {
                                op = Some("shrink");
                            }
                        });
                        if ui.button("~ Blur (3×)").on_hover_text("Laplacian smooth the mask edge (3 passes)").clicked() {
                            op = Some("blur");
                        }
                        if ui.button("◎ Mask from Curvature").on_hover_text("Auto-mask concave surface areas").clicked() {
                            op = Some("curvature");
                        }
                        if ui.button("⬡ Extract Masked Mesh").on_hover_text("Create a new mesh node from masked faces").clicked() {
                            op = Some("extract");
                        }

                        ui.add_space(3.0);
                        ui.separator();

                        // Sculpt History undo
                        ui.label(
                            egui::RichText::new(format!("History: {} step(s)", history_len))
                                .size(9.5)
                                .weak(),
                        );
                        let undo_btn = egui::Button::new(
                            egui::RichText::new("↩ Undo Last Stroke [Ctrl+Z]")
                                .size(9.5)
                                .color(if history_len > 0 {
                                    egui::Color32::from_rgb(220, 220, 100)
                                } else {
                                    egui::Color32::DARK_GRAY
                                }),
                        );
                        if ui
                            .add_enabled(history_len > 0, undo_btn)
                            .on_hover_text("Step back one sculpt stroke")
                            .clicked()
                        {
                            op = Some("undo");
                        }

                        ui.add_space(3.0);
                        ui.separator();
                        ui.label(egui::RichText::new("M: Mask ops | Ctrl+Z: Undo stroke").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_mask_ops_hud_active = false;
        state.window.request_redraw();
    }
    match op {
        Some("grow") => grow_mask(state),
        Some("shrink") => shrink_mask(state),
        Some("blur") => blur_mask(state),
        Some("curvature") => mask_from_curvature(state),
        Some("extract") => extract_masked_mesh(state),
        Some("undo") => sculpt_undo(state),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::{Primitives, SculptHistory};

    #[test]
    fn test_sculpt_history_undo_round_trip() {
        let original = Primitives::create_cube(2.0);
        let mut mesh = original.clone();
        let mut history = SculptHistory::new(8);
        history.push(&mesh);
        let vk = mesh.vertices.keys().next().expect("cube has vertices");
        let orig_y = mesh.vertices[vk].position.y;
        mesh.vertices
            .get_mut(vk)
            .expect("vertex key exists")
            .position
            .y += 10.0;
        assert!(history.undo(&mut mesh));
        assert!((mesh.vertices[vk].position.y - orig_y).abs() < 1e-5);
    }
}
