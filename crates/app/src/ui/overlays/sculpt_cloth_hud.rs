//! Sculpt Cloth & Cavity HUD (v2.10.0).
//!
//! Floating panel combining cloth brush settings, cavity/convexity auto-mask
//! controls, and quick-access Snake Hook / Clay operations.

use core_math::Vec3;
use geo_kernel::BrushFalloff;
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_cloth_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut cloth = state.cloth_settings.clone();
    let mut op: Option<&'static str> = None;

    egui::Area::new(egui::Id::new("sculpt_cloth_hud"))
        .fixed_pos(egui::pos2(10.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 22, 18, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 255, 160, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(205.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🧵 CLOTH & CAVITY")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 255, 160)),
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

                        // ── Cloth settings ──
                        ui.collapsing("Cloth Brush Settings", |ui| {
                            ui.add(
                                egui::Slider::new(&mut cloth.stiffness, 0.0..=1.0)
                                    .text("Stiffness"),
                            );
                            ui.add(
                                egui::Slider::new(&mut cloth.damping, 0.0..=1.0)
                                    .text("Damping"),
                            );
                            ui.add(
                                egui::Slider::new(&mut cloth.iterations, 1..=16)
                                    .text("Iterations"),
                            );
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut cloth.floor_enabled, "Floor");
                                ui.add(
                                    egui::DragValue::new(&mut cloth.floor_y)
                                        .speed(0.05)
                                        .prefix("Y: "),
                                );
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Apply Cloth Step").on_hover_text("Run one cloth simulation step on the mesh").clicked() {
                                    op = Some("cloth_step");
                                }
                                if ui.button("Pin Mask").on_hover_text("Pin masked vertices so cloth won't move them").clicked() {
                                    op = Some("pin");
                                }
                            });
                        });

                        ui.separator();

                        // ── Cavity / Convexity mask ──
                        ui.collapsing("Auto-Mask", |ui| {
                            if ui.button("Mask by Cavity").on_hover_text("Fill sculpt mask with cavity (concave) regions").clicked() {
                                op = Some("mask_cavity");
                            }
                            if ui.button("Mask by Convexity").on_hover_text("Fill sculpt mask with convex (peak/ridge) regions").clicked() {
                                op = Some("mask_convexity");
                            }
                            if ui.button("Mask by Occlusion").on_hover_text("Approximate ambient occlusion auto-mask").clicked() {
                                op = Some("mask_occlusion");
                            }
                            if ui.button("Threshold Mask (0.5)").on_hover_text("Binarise mask at 0.5").clicked() {
                                op = Some("threshold");
                            }
                        });

                        ui.separator();

                        // ── Snake hook / Clay quick actions ──
                        ui.collapsing("Hook & Clay", |ui| {
                            ui.label(egui::RichText::new("Applied at mesh centroid as preview:").size(9.0).weak());
                            ui.horizontal(|ui| {
                                if ui.button("Snake Hook ↑").on_hover_text("Pull geometry upward with snake hook").clicked() {
                                    op = Some("hook_up");
                                }
                                if ui.button("Clay +").on_hover_text("Add clay toward +Y surface").clicked() {
                                    op = Some("clay");
                                }
                            });
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("C: Cloth & Cavity panel").size(8.5).weak());
                    });
                });
        });

    state.cloth_settings = cloth;

    if close_hud {
        state.sculpt_cloth_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("cloth_step") => apply_cloth_step(state),
        Some("pin") => pin_masked(state),
        Some("mask_cavity") => run_cavity_mask(state),
        Some("mask_convexity") => run_convexity_mask(state),
        Some("mask_occlusion") => run_occlusion_mask(state),
        Some("threshold") => threshold_mask(state),
        Some("hook_up") => apply_hook(state),
        Some("clay") => apply_clay(state),
        _ => {}
    }
}

// ─── Ops ─────────────────────────────────────────────────────────────────────

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn mesh_centroid(state: &AppState) -> Vec3 {
    let Some(sel_id) = state.selected_node else { return Vec3::ZERO };
    let Some(node) = state.scene.nodes.get(sel_id) else { return Vec3::ZERO };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return Vec3::ZERO };
    let n = base_mesh.vertices.len().max(1) as f32;
    base_mesh.vertices.values().fold(Vec3::ZERO, |a, v| a + v.position) / n
}

fn mesh_radius(state: &AppState, center: Vec3) -> f32 {
    let Some(sel_id) = state.selected_node else { return 1.0 };
    let Some(node) = state.scene.nodes.get(sel_id) else { return 1.0 };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return 1.0 };
    base_mesh.vertices.values()
        .map(|v| (v.position - center).length())
        .fold(0.0_f32, f32::max)
        .max(0.1)
}

fn apply_cloth_step(state: &mut AppState) {
    let settings = state.cloth_settings.clone();
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    let center = base_mesh.vertices.values().fold(Vec3::ZERO, |a, v| a + v.position)
        / base_mesh.vertices.len().max(1) as f32;
    let radius = base_mesh.vertices.values().map(|v| (v.position - center).length()).fold(0.0_f32, f32::max).max(0.1);
    base_mesh.apply_cloth_brush(center, radius, 0.5, BrushFalloff::Smooth, &settings, 0.016);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Cloth step applied");
    state.window.request_redraw();
}

fn pin_masked(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        for v in mesh.vertices.values_mut() {
            if v.sculpt_mask > 0.5 {
                v.sculpt_mask = 1.0;
            }
        }
    }
    state.set_status_message("Masked vertices pinned for cloth");
    state.window.request_redraw();
}

fn run_cavity_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.update_normals();
        mesh.mask_from_cavity(1.0);
    }
    state.set_status_message("Cavity auto-mask applied");
    state.window.request_redraw();
}

fn run_convexity_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.update_normals();
        mesh.mask_from_convexity(1.0);
    }
    state.set_status_message("Convexity auto-mask applied");
    state.window.request_redraw();
}

fn run_occlusion_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.update_normals();
        mesh.mask_from_occlusion_approx(12, 2.0, 1.0);
    }
    state.set_status_message("Occlusion auto-mask applied");
    state.window.request_redraw();
}

fn threshold_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.threshold_sculpt_mask(0.5);
    }
    state.set_status_message("Mask thresholded at 0.5");
    state.window.request_redraw();
}

fn apply_hook(state: &mut AppState) {
    let center = mesh_centroid(state);
    let radius = mesh_radius(state, center) * 0.5;
    let Some(sel_id) = state.selected_node else { return };
    // Snapshot for undo before mutable borrow.
    if let Some(node) = state.scene.nodes.get(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            state.sculpt_history.push(base_mesh);
        }
    }
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.apply_snake_hook_brush(center, center + Vec3::Y * radius * 0.3, radius, 0.5, BrushFalloff::Smooth);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Snake hook applied");
    state.window.request_redraw();
}

fn apply_clay(state: &mut AppState) {
    let center = mesh_centroid(state);
    let radius = mesh_radius(state, center) * 0.5;
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.update_normals();
    base_mesh.apply_clay_accumulate_brush(center + Vec3::Y * radius * 0.5, Vec3::Y, radius, 0.3, BrushFalloff::Smooth);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Clay accumulate applied");
    state.window.request_redraw();
}

#[cfg(test)]
mod tests {
    use geo_kernel::ClothSculptSettings;

    #[test]
    fn test_cloth_settings_defaults() {
        let s = ClothSculptSettings::default();
        assert!(s.stiffness > 0.0 && s.stiffness <= 1.0);
        assert!(s.iterations >= 1);
    }
}
