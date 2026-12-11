use crate::state::AppState;
use crate::types::{SnapTarget, TransformOrientation};
use graph_engine::NodeId;
use render_viewport::GizmoMode;

pub fn draw_transform_panel(ui: &mut egui::Ui, state: &mut AppState, sel_id: NodeId) {
    let unit_scale = state.unit_scale().max(1e-5);
    let unit_suf = state.unit_suffix();
    let mut auto_key_transform: Option<core_math::Transform> = None;
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        egui::CollapsingHeader::new("Transform")
            .default_open(true)
            .show(ui, |ui| {
            let mut pos = node.local_transform.translation;
            let mut disp_pos = pos * unit_scale;
            let mut changed = false;

            ui.label(egui::RichText::new(format!("Position ({})", unit_suf)).small().strong());
            ui.columns(3, |cols| {
                let speed = 0.05 * unit_scale;
                let suf = format!(" {}", unit_suf);
                if cols[0]
                    .add_sized(
                        [cols[0].available_width(), 20.0],
                        egui::DragValue::new(&mut disp_pos.x).speed(speed).prefix("X: ").suffix(&suf),
                    )
                    .changed()
                {
                    pos.x = disp_pos.x / unit_scale;
                    changed = true;
                }
                if cols[1]
                    .add_sized(
                        [cols[1].available_width(), 20.0],
                        egui::DragValue::new(&mut disp_pos.y).speed(speed).prefix("Y: ").suffix(&suf),
                    )
                    .changed()
                {
                    pos.y = disp_pos.y / unit_scale;
                    changed = true;
                }
                if cols[2]
                    .add_sized(
                        [cols[2].available_width(), 20.0],
                        egui::DragValue::new(&mut disp_pos.z).speed(speed).prefix("Z: ").suffix(&suf),
                    )
                    .changed()
                {
                    pos.z = disp_pos.z / unit_scale;
                    changed = true;
                }
            });

            let mut scale = node.local_transform.scale;
            ui.add_space(2.0);
            ui.label(egui::RichText::new("Scale").small().strong());
            ui.columns(3, |cols| {
                changed |= cols[0]
                    .add_sized(
                        [cols[0].available_width(), 20.0],
                        egui::DragValue::new(&mut scale.x).speed(0.05).prefix("X: "),
                    )
                    .changed();
                changed |= cols[1]
                    .add_sized(
                        [cols[1].available_width(), 20.0],
                        egui::DragValue::new(&mut scale.y).speed(0.05).prefix("Y: "),
                    )
                    .changed();
                changed |= cols[2]
                    .add_sized(
                        [cols[2].available_width(), 20.0],
                        egui::DragValue::new(&mut scale.z).speed(0.05).prefix("Z: "),
                    )
                    .changed();
            });

            if changed {
                let clamp_scale = |s: f32| -> f32 {
                    if !s.is_finite() {
                        1.0
                    } else if s.abs() < 1e-4 {
                        if s < 0.0 { -1e-4 } else { 1e-4 }
                    } else {
                        s
                    }
                };
                if pos.is_finite() {
                    node.local_transform.translation = pos;
                }
                node.local_transform.scale = core_math::vec3(
                    clamp_scale(scale.x),
                    clamp_scale(scale.y),
                    clamp_scale(scale.z),
                );
                auto_key_transform = Some(node.local_transform);
            }
        });

        ui.separator();
        ui.label(egui::RichText::new("Transform Tool (W / E / R)").strong());
        ui.horizontal(|ui| {
            if ui
                .selectable_label(state.gizmo.mode == GizmoMode::Translate, "Translate (W)")
                .clicked()
            {
                state.gizmo.mode = GizmoMode::Translate;
            }
            if ui
                .selectable_label(state.gizmo.mode == GizmoMode::Rotate, "Rotate (E)")
                .clicked()
            {
                state.gizmo.mode = GizmoMode::Rotate;
            }
            if ui
                .selectable_label(state.gizmo.mode == GizmoMode::Scale, "Scale (R)")
                .clicked()
            {
                state.gizmo.mode = GizmoMode::Scale;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Orientation (,):");
            egui::ComboBox::from_id_salt("transform_orientation_combo")
                .selected_text(match state.transform_orientation {
                    TransformOrientation::Global => "Global",
                    TransformOrientation::Local => "Local",
                    TransformOrientation::Normal => "Normal",
                    TransformOrientation::View => "View",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.transform_orientation,
                        TransformOrientation::Global,
                        "Global",
                    );
                    ui.selectable_value(
                        &mut state.transform_orientation,
                        TransformOrientation::Local,
                        "Local",
                    );
                    ui.selectable_value(
                        &mut state.transform_orientation,
                        TransformOrientation::Normal,
                        "Normal",
                    );
                    ui.selectable_value(
                        &mut state.transform_orientation,
                        TransformOrientation::View,
                        "View",
                    );
                });
        });
        let default_snap_open =
            state.current_workspace == crate::ui::workspaces::WorkspaceTemplate::CadPrecision;
        let snap_header = if state.app_profile == crate::types::AppProfile::Modeler {
            "Snapping & Precision"
        } else {
            "CAD Snapping & Precision"
        };
        egui::CollapsingHeader::new(snap_header)
            .default_open(default_snap_open)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Snapping:");
                    ui.checkbox(&mut state.snap_enabled, "Enable (Shift+Tab)");
                });
                if state.snap_enabled {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Target:");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::Vertex, "Vert (V)");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::EdgeMidpoint, "Mid");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::FaceCenter, "Face");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::Perpendicular, "Perp");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::Tangent, "Tan");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::ObjectCenter, "Obj");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::FaceProject, "FaceProj");
                        ui.selectable_value(&mut state.snap_target, SnapTarget::Grid, "Grid");
                    });
                    if state.snap_target == SnapTarget::Grid {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Step:");
                            for (val, lbl) in [(0.001, "1mm"), (0.01, "10mm"), (0.1, "10cm"), (1.0, "1m")] {
                                if ui
                                    .selectable_label((state.grid_snap_size - val).abs() < 1e-4, lbl)
                                    .clicked()
                                {
                                    state.grid_snap_size = val;
                                }
                            }
                            ui.add(
                                egui::DragValue::new(&mut state.grid_snap_size)
                                    .speed(0.01)
                                    .range(0.001..=10.0)
                                    .suffix("m"),
                            );
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.snap_angle, "Angle Snap");
                    if state.snap_angle {
                        ui.add(
                            egui::DragValue::new(&mut state.angle_snap_degrees)
                                .speed(1.0)
                                .range(1.0..=180.0)
                                .suffix(" deg"),
                        );
                    }
                });
            });
        ui.separator();
    }
    // Auto Key: insert keyframe whenever transform changed and auto_key is enabled
    if state.animation.auto_key {
        if let Some(xform) = auto_key_transform {
            let frame = state.animation.current_frame.round();
            let interp = state.animation.default_interp;
            state.animation.insert_keyframe(sel_id, frame, xform, interp);
        }
    }
}
