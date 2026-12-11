use crate::state::AppState;
use crate::ui::actions::UiActions;
use core_math::Vec3;
use geo_kernel::Spline;
use graph_engine::{
    AimConstraint, Constraint, CopyLocationConstraint, CopyRotationConstraint, IkConstraint,
    LimitDistanceConstraint, LimitDistanceMode, NodeId, ParentConstraint, PathConstraint,
};

#[allow(dead_code)]
pub fn draw_constraints_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: NodeId,
) {
    let (scene, constraints) = (&state.scene, &mut state.constraints);
    ui.collapsing("Scene Constraints & IK Rigging", |ui| {
        let mut remove_idx = None;
        for (i, c) in constraints.constraints.iter_mut().enumerate() {
            if c.target_node() == sel_id {
                ui.group(|ui| match c {
                    Constraint::Path(p) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut p.enabled, "Path Follow");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("X").clicked() {
                                        remove_idx = Some(i);
                                    }
                                },
                            );
                        });
                        ui.add(egui::Slider::new(&mut p.u, 0.0..=1.0).text("Param u"));
                        ui.checkbox(&mut p.follow_tangent, "Orient Tangent");
                    }
                    Constraint::Aim(a) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut a.enabled, "Aim Target");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("X").clicked() {
                                        remove_idx = Some(i);
                                    }
                                },
                            );
                        });
                        let current_target_name = scene
                            .nodes
                            .get(a.target_node)
                            .map(|n| n.name.as_str())
                            .unwrap_or("None");
                        ui.horizontal(|ui| {
                            ui.label("Target:");
                            egui::ComboBox::from_id_salt(format!("aim_target_{}", i))
                                .selected_text(current_target_name)
                                .show_ui(ui, |ui| {
                                    for (other_id, other_node) in &scene.nodes {
                                        if other_id != sel_id {
                                            ui.selectable_value(
                                                &mut a.target_node,
                                                other_id,
                                                &other_node.name,
                                            );
                                        }
                                    }
                                });
                        });
                    }
                    Constraint::Parent(pc) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut pc.enabled, "Parent Constraint");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("X").clicked() {
                                        remove_idx = Some(i);
                                    }
                                },
                            );
                        });
                        let current_target_name = scene
                            .nodes
                            .get(pc.target_node)
                            .map(|n| n.name.as_str())
                            .unwrap_or("None");
                        ui.horizontal(|ui| {
                            ui.label("Target:");
                            egui::ComboBox::from_id_salt(format!("parent_target_{}", i))
                                .selected_text(current_target_name)
                                .show_ui(ui, |ui| {
                                    for (other_id, other_node) in &scene.nodes {
                                        if other_id != sel_id {
                                            ui.selectable_value(
                                                &mut pc.target_node,
                                                other_id,
                                                &other_node.name,
                                            );
                                        }
                                    }
                                });
                        });
                        ui.checkbox(&mut pc.maintain_offset, "Maintain Offset");
                    }
                    Constraint::Ik(ik) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut ik.enabled, "Inverse Kinematics (IK)");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("X").clicked() {
                                        remove_idx = Some(i);
                                    }
                                },
                            );
                        });
                        let current_goal_name = scene
                            .nodes
                            .get(ik.target)
                            .map(|n| n.name.as_str())
                            .unwrap_or("None");
                        ui.horizontal(|ui| {
                            ui.label("IK Target Goal:");
                            egui::ComboBox::from_id_salt(format!("ik_goal_{}", i))
                                .selected_text(current_goal_name)
                                .show_ui(ui, |ui| {
                                    for (other_id, other_node) in &scene.nodes {
                                        if other_id != sel_id {
                                            ui.selectable_value(
                                                &mut ik.target,
                                                other_id,
                                                &other_node.name,
                                            );
                                        }
                                    }
                                });
                        });
                        let current_pole_name = ik
                            .pole_target
                            .and_then(|p| scene.nodes.get(p))
                            .map(|n| n.name.as_str())
                            .unwrap_or("None");
                        ui.horizontal(|ui| {
                            ui.label("Pole Vector:");
                            egui::ComboBox::from_id_salt(format!("ik_pole_{}", i))
                                .selected_text(current_pole_name)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut ik.pole_target, None, "None");
                                    for (other_id, other_node) in &scene.nodes {
                                        if other_id != sel_id {
                                            ui.selectable_value(
                                                &mut ik.pole_target,
                                                Some(other_id),
                                                &other_node.name,
                                            );
                                        }
                                    }
                                });
                        });
                        let mut pole_deg = ik.pole_angle.to_degrees();
                        if ui
                            .add(
                                egui::Slider::new(&mut pole_deg, -180.0..=180.0)
                                    .text("Pole Twist Angle (deg)"),
                            )
                            .changed()
                        {
                            ik.pole_angle = pole_deg.to_radians();
                        }
                        ui.add(
                            egui::Slider::new(&mut ik.weight, 0.0..=1.0).text("IK Weight / Blend"),
                        );
                        ui.label(format!(
                            "Chain Length: {} joints ({})",
                            ik.chain.len(),
                            if ik.chain.len() == 3 {
                                "2-Bone Analytic"
                            } else {
                                "CCD Multi-Bone"
                            }
                        ));
                    }
                    Constraint::CopyLocation(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Copy Location");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.use_x, "X");
                            ui.checkbox(&mut c.use_y, "Y");
                            ui.checkbox(&mut c.use_z, "Z");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Offset:");
                            ui.add(egui::DragValue::new(&mut c.offset.x).speed(0.01).prefix("X:"));
                            ui.add(egui::DragValue::new(&mut c.offset.y).speed(0.01).prefix("Y:"));
                            ui.add(egui::DragValue::new(&mut c.offset.z).speed(0.01).prefix("Z:"));
                        });
                    }
                    Constraint::CopyRotation(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Copy Rotation");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.use_x, "X");
                            ui.checkbox(&mut c.use_y, "Y");
                            ui.checkbox(&mut c.use_z, "Z");
                        });
                    }
                    Constraint::LimitDistance(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Limit Distance");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.add(egui::DragValue::new(&mut c.distance).speed(0.01).prefix("Distance: ").range(0.0..=1000.0_f32));
                        egui::ComboBox::from_label("Mode")
                            .selected_text(match c.clamp_region {
                                LimitDistanceMode::Inside => "Inside",
                                LimitDistanceMode::Outside => "Outside",
                                LimitDistanceMode::OnSurface => "On Surface",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut c.clamp_region, LimitDistanceMode::Inside, "Inside");
                                ui.selectable_value(&mut c.clamp_region, LimitDistanceMode::Outside, "Outside");
                                ui.selectable_value(&mut c.clamp_region, LimitDistanceMode::OnSurface, "On Surface");
                            });
                    }
                    Constraint::CopyScale(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Copy Scale");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.use_x, "X");
                            ui.checkbox(&mut c.use_y, "Y");
                            ui.checkbox(&mut c.use_z, "Z");
                        });
                    }
                    Constraint::CopyTransforms(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Copy Transforms");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                    }
                    Constraint::TrackTo(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Track To");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.label(egui::RichText::new("Tracks constrained axis toward target").small().weak());
                    }
                    Constraint::LimitLocation(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Limit Location");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Min:");
                            ui.add(egui::DragValue::new(&mut c.min.x).speed(0.1).prefix("X "));
                            ui.add(egui::DragValue::new(&mut c.min.y).speed(0.1).prefix("Y "));
                            ui.add(egui::DragValue::new(&mut c.min.z).speed(0.1).prefix("Z "));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Max:");
                            ui.add(egui::DragValue::new(&mut c.max.x).speed(0.1).prefix("X "));
                            ui.add(egui::DragValue::new(&mut c.max.y).speed(0.1).prefix("Y "));
                            ui.add(egui::DragValue::new(&mut c.max.z).speed(0.1).prefix("Z "));
                        });
                    }
                    Constraint::LimitRotation(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Limit Rotation");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                    }
                    Constraint::LimitScale(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Limit Scale");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Min:");
                            ui.add(egui::DragValue::new(&mut c.min.x).speed(0.01).range(0.001..=100.0_f32));
                        });
                    }
                    Constraint::StretchTo(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Stretch To");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.add(egui::DragValue::new(&mut c.rest_length).speed(0.01).prefix("Rest: ").range(0.001..=1000.0_f32));
                        ui.add(egui::Slider::new(&mut c.volume_variation, 0.0..=1.0).text("Volume"));
                    }
                    Constraint::ClampTo(c) => {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.enabled, "Clamp To");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("X").clicked() { remove_idx = Some(i); }
                            });
                        });
                        ui.checkbox(&mut c.cyclic, "Cyclic");
                    }
                });
            }
        }

        if let Some(idx) = remove_idx {
            constraints.constraints.remove(idx);
        }

        ui.add_space(4.0);
        ui.label(egui::RichText::new("Add Constraint:").small().weak());
        ui.horizontal_wrapped(|ui| {
            let other_node_id = scene.nodes.keys().find(|&id| id != sel_id);

            if let Some(target_id) = other_node_id {
                if ui.button("+ Aim").clicked() {
                    constraints.add(Constraint::Aim(AimConstraint::new(sel_id, target_id)));
                }
                if ui.button("+ Parent").clicked() {
                    constraints.add(Constraint::Parent(ParentConstraint::new(sel_id, target_id)));
                }
                if ui.button("+ Two-Bone IK").clicked() {
                    let mut chain = vec![sel_id];
                    if let Some(p) = scene.nodes.get(sel_id).and_then(|n| n.parent) {
                        chain.insert(0, p);
                        if let Some(gp) = scene.nodes.get(p).and_then(|n| n.parent) {
                            chain.insert(0, gp);
                        }
                    }
                    constraints.add(Constraint::Ik(IkConstraint::new(chain, target_id)));
                }
                if ui.button("+ Copy Location").clicked() {
                    constraints.add(Constraint::CopyLocation(CopyLocationConstraint::new(sel_id, target_id)));
                }
                if ui.button("+ Copy Rotation").clicked() {
                    constraints.add(Constraint::CopyRotation(CopyRotationConstraint::new(sel_id, target_id)));
                }
                if ui.button("+ Limit Distance").clicked() {
                    constraints.add(Constraint::LimitDistance(LimitDistanceConstraint::new(sel_id, target_id, 5.0)));
                }
            }
            if ui.button("+ Path (Circle)").clicked() {
                let spline = Spline::circle(4.0, Vec3::ZERO);
                constraints.add(Constraint::Path(PathConstraint::new(sel_id, spline)));
            }
            if ui.button("+ Path (Helix)").clicked() {
                let spline = Spline::helix(3.0, 6.0, 3.0, 12);
                constraints.add(Constraint::Path(PathConstraint::new(sel_id, spline)));
            }
        });
    });
}
