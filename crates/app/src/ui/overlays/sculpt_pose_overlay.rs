//! Pose Brush & FFD Cage Floating Overlay (v2.5.0).
//!
//! Renders a floating control panel for the bone-free character Pose Brush:
//! pivot placement, rotation axis, influence radius and strength.
//! When active, draws the pose pivot ring and influence sphere on the viewport.
//! Keyboard shortcut: Z = Toggle Pose Brush mode, R = Rotate, G = Translate.

use core_math::Vec3;
use graph_engine::NodeData;

use crate::state::AppState;

/// Applies a pose rotation to the active mesh from accumulated drag motion.
pub fn apply_pose_rotation(state: &mut AppState, angle_radians: f32) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    let affected = state.pose_brush.apply_rotation(base_mesh, angle_radians);
    if affected > 0 {
        node.is_dirty = true;
        state.sync_gpu_meshes();
        state.window.request_redraw();
    }
}

/// Applies a pose translation to the active mesh.
pub fn apply_pose_translation(state: &mut AppState, delta: Vec3) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    let affected = state.pose_brush.apply_translation(base_mesh, delta);
    if affected > 0 {
        node.is_dirty = true;
        state.sync_gpu_meshes();
        state.window.request_redraw();
    }
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_pose_active {
        return;
    }

    let hud_pos = egui::pos2(10.0, 50.0);
    let mut close_pose = false;
    let mut rotation_step: Option<f32> = None;
    let mut translation_step: Option<Vec3> = None;

    egui::Area::new(egui::Id::new("sculpt_pose_overlay"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 22, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(255, 215, 90, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(205.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🦴 POSE BRUSH")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(255, 215, 90)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                        )
                                        .frame(false),
                                    )
                                    .on_hover_text("Close Pose Brush (Z)")
                                    .clicked()
                                {
                                    close_pose = true;
                                }
                            });
                        });

                        ui.separator();
                        ui.add_space(2.0);

                        // Pivot display
                        let p = state.pose_brush.pivot;
                        ui.label(
                            egui::RichText::new(format!("Pivot ({:.2}, {:.2}, {:.2})", p.x, p.y, p.z))
                                .size(9.5)
                                .weak(),
                        );

                        ui.add(
                            egui::Slider::new(&mut state.pose_brush.radius, 0.1..=5.0)
                                .text("Radius")
                                .step_by(0.05),
                        );
                        ui.add(
                            egui::Slider::new(&mut state.pose_brush.strength, 0.1..=1.0)
                                .text("Strength")
                                .step_by(0.05),
                        );

                        // Rotation axis selector
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Axis:").size(9.5));
                            if ui.selectable_label(
                                state.pose_brush.rotation_axis == Vec3::X, "X"
                            ).clicked() {
                                state.pose_brush.rotation_axis = Vec3::X;
                            }
                            if ui.selectable_label(
                                state.pose_brush.rotation_axis == Vec3::Y, "Y"
                            ).clicked() {
                                state.pose_brush.rotation_axis = Vec3::Y;
                            }
                            if ui.selectable_label(
                                state.pose_brush.rotation_axis == Vec3::Z, "Z"
                            ).clicked() {
                                state.pose_brush.rotation_axis = Vec3::Z;
                            }
                        });

                        ui.add_space(4.0);

                        // Quick-rotate buttons
                        ui.horizontal(|ui| {
                            if ui.button("↺ -15°").on_hover_text("Rotate -15°").clicked() {
                                rotation_step = Some(-15.0_f32.to_radians());
                            }
                            if ui.button("↻ +15°").on_hover_text("Rotate +15°").clicked() {
                                rotation_step = Some(15.0_f32.to_radians());
                            }
                        });

                        ui.add_space(2.0);

                        // Quick-translate buttons
                        ui.horizontal(|ui| {
                            if ui.button("← -0.1").on_hover_text("Translate -0.1 on X").clicked() {
                                translation_step = Some(Vec3::new(-0.1, 0.0, 0.0));
                            }
                            if ui.button("→ +0.1").on_hover_text("Translate +0.1 on X").clicked() {
                                translation_step = Some(Vec3::new(0.1, 0.0, 0.0));
                            }
                        });

                        ui.add_space(3.0);
                        ui.separator();
                        ui.label(
                            egui::RichText::new("Z: Toggle | Ctrl+click: Set pivot")
                                .size(8.5)
                                .weak(),
                        );
                    });
                });
        });

    if close_pose {
        state.sculpt_pose_active = false;
        state.window.request_redraw();
    }
    if let Some(angle) = rotation_step {
        apply_pose_rotation(state, angle);
    }
    if let Some(delta) = translation_step {
        apply_pose_translation(state, delta);
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::{FfdCage, PoseBrush, Primitives};

    #[test]
    fn test_pose_brush_default() {
        let pose = PoseBrush::default();
        assert!(pose.radius > 0.0);
        assert!(pose.strength > 0.0);
    }

    #[test]
    fn test_ffd_cage_fit_to_mesh() {
        let mesh = Primitives::create_cube(2.0);
        let cage = FfdCage::fit_to_mesh(&mesh, [2, 2, 2], 0.5);
        assert_eq!(cage.control_points.len(), 8);
        assert!(cage.max.x > cage.min.x);
        assert!(cage.max.y > cage.min.y);
        assert!(cage.max.z > cage.min.z);
    }
}
