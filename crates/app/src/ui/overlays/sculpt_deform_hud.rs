//! Sculpt Deform HUD (v2.7.0).
//!
//! One-panel access to procedural noise displacement, crease tools,
//! Bend/Twist/Taper deformers, and mesh symmetrize — all applied as
//! one-shot operations on the active sculpt mesh.

use core_math::Vec3;
use geo_kernel::{Axis3D, NoiseType};
use graph_engine::NodeData;

use crate::state::AppState;

// ─── Mesh operation helpers ───────────────────────────────────────────────────

pub fn apply_noise_displacement(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Noise Displace: Select a mesh node first");
        return;
    };
    let settings = state.noise_displace_settings.clone();
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.apply_noise_displacement(&settings);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Noise displacement applied");
    state.window.request_redraw();
}

pub fn apply_auto_crease(state: &mut AppState, angle: f32) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.update_normals();
    base_mesh.auto_crease_by_angle(angle);
    state.set_status_message(format!("Auto-crease at {:.0}°", angle));
    state.window.request_redraw();
}

pub fn clear_creases(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    base_mesh.clear_all_creases();
    state.set_status_message("All creases cleared");
    state.window.request_redraw();
}

pub fn apply_bend(state: &mut AppState, axis: Axis3D, angle_per_unit: f32) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    state.sculpt_history.push(base_mesh);
    base_mesh.bend(axis, angle_per_unit, Vec3::ZERO);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Bend applied");
    state.window.request_redraw();
}

pub fn apply_twist(state: &mut AppState, axis: Axis3D, angle_per_unit: f32) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    state.sculpt_history.push(base_mesh);
    base_mesh.twist(axis, angle_per_unit, Vec3::ZERO);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Twist applied");
    state.window.request_redraw();
}

pub fn apply_symmetrize(state: &mut AppState, axis: Axis3D) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    state.sculpt_history.push(base_mesh);
    base_mesh.sculpt_symmetrize(axis);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message(format!("Symmetrize {:?} applied", axis));
    state.window.request_redraw();
}

// ─── Render ───────────────────────────────────────────────────────────────────

pub fn render(state: &mut AppState) {
    if !state.sculpt_deform_hud_active {
        return;
    }

    let hud_pos = egui::pos2(10.0, 50.0);
    let mut close_hud = false;
    let mut noise_settings = state.noise_displace_settings.clone();
    let mut op: Option<&'static str> = None;
    let mut bend_axis = Axis3D::Y;
    let mut sym_axis = Axis3D::X;

    egui::Area::new(egui::Id::new("sculpt_deform_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 22, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(200, 100, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(205.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ DEFORM OPS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(200, 100, 255)),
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

                        // ── Noise Displacement ──
                        ui.collapsing("Noise Displacement", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Type:").size(9.5));
                                ui.selectable_value(&mut noise_settings.noise_type, NoiseType::Value, "Value");
                                ui.selectable_value(&mut noise_settings.noise_type, NoiseType::Turbulence, "Turb");
                                ui.selectable_value(&mut noise_settings.noise_type, NoiseType::Cellular, "Cell");
                            });
                            ui.add(egui::Slider::new(&mut noise_settings.scale, 0.1..=10.0).text("Scale").logarithmic(true));
                            ui.add(egui::Slider::new(&mut noise_settings.strength, 0.0..=1.0).text("Strength"));
                            ui.add(egui::Slider::new(&mut noise_settings.octaves, 1..=8).text("Octaves"));
                            ui.add(egui::Slider::new(&mut noise_settings.roughness, 0.0..=1.0).text("Roughness"));
                            if ui.button("Apply Noise Displacement").on_hover_text("Displace all vertices by noise along normals").clicked() {
                                op = Some("noise");
                            }
                        });

                        ui.separator();

                        // ── Crease Tools ──
                        ui.collapsing("Crease Tools", |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Auto-Crease 45°").on_hover_text("Mark edges sharper than 45° as creased").clicked() {
                                    op = Some("crease_45");
                                }
                                if ui.button("Auto-Crease 60°").on_hover_text("Mark edges sharper than 60°").clicked() {
                                    op = Some("crease_60");
                                }
                            });
                            if ui.button("Clear All Creases").on_hover_text("Remove all crease weights").clicked() {
                                op = Some("clear_crease");
                            }
                        });

                        ui.separator();

                        // ── Bend / Twist ──
                        ui.collapsing("Bend / Twist", |ui| {
                            ui.label(egui::RichText::new("Axis:").size(9.5));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut bend_axis, Axis3D::X, "X");
                                ui.selectable_value(&mut bend_axis, Axis3D::Y, "Y");
                                ui.selectable_value(&mut bend_axis, Axis3D::Z, "Z");
                            });
                            ui.columns(2, |cols| {
                                if cols[0].button("Bend −15°").on_hover_text("Bend mesh -15° per unit along axis").clicked() {
                                    op = Some("bend_neg");
                                }
                                if cols[1].button("Bend +15°").on_hover_text("Bend mesh +15° per unit").clicked() {
                                    op = Some("bend_pos");
                                }
                            });
                            ui.columns(2, |cols| {
                                if cols[0].button("Twist −45°").on_hover_text("Twist mesh -45° per unit around axis").clicked() {
                                    op = Some("twist_neg");
                                }
                                if cols[1].button("Twist +45°").on_hover_text("Twist mesh +45° per unit").clicked() {
                                    op = Some("twist_pos");
                                }
                            });
                        });

                        ui.separator();

                        // ── Symmetrize ──
                        ui.collapsing("Symmetrize", |ui| {
                            ui.label(egui::RichText::new("Copy positive → negative side:").size(9.5).weak());
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut sym_axis, Axis3D::X, "X");
                                ui.selectable_value(&mut sym_axis, Axis3D::Y, "Y");
                                ui.selectable_value(&mut sym_axis, Axis3D::Z, "Z");
                            });
                            if ui.button("Symmetrize").on_hover_text("Mirror positive-side sculpt to negative side").clicked() {
                                op = Some("symmetrize");
                            }
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("N: Deform ops panel").size(8.5).weak());
                    });
                });
        });

    // Write settings back before mesh ops
    state.noise_displace_settings = noise_settings;

    if close_hud {
        state.sculpt_deform_hud_active = false;
        state.window.request_redraw();
    }

    let bend_per_unit = 15.0_f32.to_radians();
    let twist_per_unit = 45.0_f32.to_radians();

    match op {
        Some("noise") => apply_noise_displacement(state),
        Some("crease_45") => apply_auto_crease(state, 45.0),
        Some("crease_60") => apply_auto_crease(state, 60.0),
        Some("clear_crease") => clear_creases(state),
        Some("bend_neg") => apply_bend(state, bend_axis, -bend_per_unit),
        Some("bend_pos") => apply_bend(state, bend_axis, bend_per_unit),
        Some("twist_neg") => apply_twist(state, bend_axis, -twist_per_unit),
        Some("twist_pos") => apply_twist(state, bend_axis, twist_per_unit),
        Some("symmetrize") => apply_symmetrize(state, sym_axis),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::NoiseDisplaceSettings;

    #[test]
    fn test_noise_displace_settings_default() {
        let s = NoiseDisplaceSettings::default();
        assert!(s.scale > 0.0);
        assert!(s.octaves >= 1);
    }
}
