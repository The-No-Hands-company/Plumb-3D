//! Sculpt Topology HUD (v2.12.0).
//!
//! Floating panel with:
//! - Voxel remesh controls (resolution slider + apply button).
//! - Trim / Fill / Plane-Flatten brush quick-actions.
//! - Mask flood fill + edge loop / ring mask selection.

use core_math::Vec3;
use geo_kernel::BrushFalloff;
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_topology_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;

    egui::Area::new(egui::Id::new("sculpt_topology_hud"))
        .fixed_pos(egui::pos2(10.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 14, 28, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(200, 100, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(210.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🔀 TOPOLOGY")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(200, 100, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                    ).frame(false))
                                    .on_hover_text("Close")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();

                        // ── Voxel Remesh ──
                        ui.collapsing("Voxel Remesh", |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.voxel_remesh_resolution, 8u32..=64)
                                    .text("Resolution"),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "⚠ Remesh replaces the mesh with uniform triangles.",
                                )
                                .size(8.5)
                                .weak(),
                            );
                            if ui
                                .button("Apply Voxel Remesh")
                                .on_hover_text("Resample mesh via marching-cubes SDF grid")
                                .clicked()
                            {
                                op = Some("voxel_remesh");
                            }
                        });

                        ui.separator();

                        // ── Trim & Fill ──
                        ui.collapsing("Trim & Fill Brush", |ui| {
                            ui.label(
                                egui::RichText::new("Applied at mesh centroid, brush = 50% radius.")
                                    .size(8.5)
                                    .weak(),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Trim ↓")
                                    .on_hover_text("Pull geometry above the XZ plane down to it")
                                    .clicked()
                                {
                                    op = Some("trim");
                                }
                                if ui
                                    .button("Fill ↑")
                                    .on_hover_text("Push geometry below the XZ plane up to it")
                                    .clicked()
                                {
                                    op = Some("fill");
                                }
                            });
                            if ui
                                .button("Plane Flatten")
                                .on_hover_text("Project all vertices onto the XZ plane")
                                .clicked()
                            {
                                op = Some("plane_flatten");
                            }
                        });

                        ui.separator();

                        // ── Mask & Edge Loop ──
                        ui.collapsing("Mask & Edge Select", |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Flood Fill Mask")
                                    .on_hover_text("Flood fill sculpt_mask from nearest unmasked vertex")
                                    .clicked()
                                {
                                    op = Some("flood_fill");
                                }
                                if ui
                                    .button("Clear Mask")
                                    .on_hover_text("Set all sculpt_mask to 0")
                                    .clicked()
                                {
                                    op = Some("clear_mask");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Loop → Mask")
                                    .on_hover_text("Mask vertices on the first edge loop")
                                    .clicked()
                                {
                                    op = Some("loop_mask");
                                }
                                if ui
                                    .button("Ring → Mask")
                                    .on_hover_text("Mask vertices on the first edge ring")
                                    .clicked()
                                {
                                    op = Some("ring_mask");
                                }
                            });
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("🔀: Topology panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_topology_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("voxel_remesh") => apply_voxel_remesh(state),
        Some("trim") => apply_trim(state),
        Some("fill") => apply_fill(state),
        Some("plane_flatten") => apply_plane_flatten(state),
        Some("flood_fill") => apply_flood_fill(state),
        Some("clear_mask") => clear_mask(state),
        Some("loop_mask") => apply_loop_mask(state),
        Some("ring_mask") => apply_ring_mask(state),
        _ => {}
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn selected_mesh_centroid(state: &AppState) -> Vec3 {
    let Some(id) = state.selected_node else { return Vec3::ZERO };
    let Some(node) = state.scene.nodes.get(id) else { return Vec3::ZERO };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return Vec3::ZERO };
    let n = base_mesh.vertices.len().max(1) as f32;
    base_mesh.vertices.values().fold(Vec3::ZERO, |a, v| a + v.position) / n
}

fn selected_mesh_radius(state: &AppState, center: Vec3) -> f32 {
    let Some(id) = state.selected_node else { return 1.0 };
    let Some(node) = state.scene.nodes.get(id) else { return 1.0 };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return 1.0 };
    base_mesh.vertices.values()
        .map(|v| (v.position - center).length())
        .fold(0.0_f32, f32::max)
        .max(0.1)
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn mark_dirty_and_sync(state: &mut AppState) {
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) {
            n.is_dirty = true;
        }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

// ─── Ops ─────────────────────────────────────────────────────────────────────

fn apply_voxel_remesh(state: &mut AppState) {
    let resolution = state.voxel_remesh_resolution;
    let Some(sel_id) = state.selected_node else { return };

    // Build new mesh from immutable borrow.
    let new_mesh = {
        let Some(node) = state.scene.nodes.get(sel_id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.sculpt_voxel_remesh(resolution)
    };

    // Replace via mutable borrow.
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    *base_mesh = new_mesh;
    node.is_dirty = true;

    state.sync_gpu_meshes();
    state.set_status_message(format!("Voxel remesh ×{} applied", resolution));
    state.window.request_redraw();
}

fn apply_trim(state: &mut AppState) {
    let center = selected_mesh_centroid(state);
    let radius = selected_mesh_radius(state, center);
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.apply_trim_brush(center, Vec3::Y, radius * 0.5, 0.8, BrushFalloff::Smooth);
    }
    mark_dirty_and_sync(state);
    state.set_status_message("Trim brush applied (above XZ plane)");
}

fn apply_fill(state: &mut AppState) {
    let center = selected_mesh_centroid(state);
    let radius = selected_mesh_radius(state, center);
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.apply_fill_brush(center, Vec3::Y, radius * 0.5, 0.8, BrushFalloff::Smooth);
    }
    mark_dirty_and_sync(state);
    state.set_status_message("Fill brush applied (below XZ plane)");
}

fn apply_plane_flatten(state: &mut AppState) {
    let center = selected_mesh_centroid(state);
    let radius = selected_mesh_radius(state, center);
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.apply_plane_flatten_brush(center, Vec3::Y, radius, 0.6, BrushFalloff::Smooth);
    }
    mark_dirty_and_sync(state);
    state.set_status_message("Plane flatten applied");
}

fn apply_flood_fill(state: &mut AppState) {
    let seed = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.vertices.keys().next()
    };
    let Some(seed_key) = seed else { return };
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_flood_fill(seed_key, 1.0, 0.5);
        state.set_status_message(format!("Flood fill masked {} vertices", n));
    }
    state.window.request_redraw();
}

fn clear_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 0.0; }
    }
    state.set_status_message("Sculpt mask cleared");
    state.window.request_redraw();
}

fn apply_loop_mask(state: &mut AppState) {
    let first_edge = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.first_edge()
    };
    let Some(ek) = first_edge else { return };
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_from_edge_loop(ek, 1.0);
        state.set_status_message(format!("Edge loop masked {} vertices", n));
    }
    state.window.request_redraw();
}

fn apply_ring_mask(state: &mut AppState) {
    let first_edge = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.first_edge()
    };
    let Some(ek) = first_edge else { return };
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_from_edge_ring(ek, 1.0);
        state.set_status_message(format!("Edge ring masked {} vertices", n));
    }
    state.window.request_redraw();
}

#[cfg(test)]
mod tests {
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_sculpt_voxel_remesh_accessible() {
        let mesh = Primitives::create_cube(2.0);
        let remeshed = mesh.sculpt_voxel_remesh(12);
        assert!(!remeshed.vertices.is_empty());
    }
}
