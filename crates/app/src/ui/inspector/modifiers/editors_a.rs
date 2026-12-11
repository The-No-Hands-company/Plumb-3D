use crate::ui::actions::UiActions;
use geo_kernel::*;
use graph_engine::NodeId;

pub(super) fn draw_modifier_params_primary(
    ui: &mut egui::Ui,
    modifier: &mut (dyn Modifier + 'static),
    _actions: &mut UiActions,
    i: usize,
    node_name: &str,
    available_mesh_ids: &[(NodeId, String)],
    available_curve_names: &[String],
) {
                                    if let Some(curve_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::CurveModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Target Curve:");
                                            let cur_target = curve_mod.target_curve.as_deref().unwrap_or("None");
                                            egui::ComboBox::from_id_salt(format!("curve_mod_target_{}", i))
                                                .selected_text(cur_target)
                                                .show_ui(ui, |ui| {
                                                    for cname in available_curve_names {
                                                        if ui.selectable_label(curve_mod.target_curve.as_deref() == Some(cname.as_str()), cname).clicked() {
                                                            curve_mod.target_curve = Some(cname.clone());
                                                        }
                                                    }
                                                });
                                        });
                                    }

                                    if let Some(skin_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::SkinModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label(format!("Bound Bones: {}", skin_mod.bones.len()));
                                            ui.separator();
                                            let is_dqs = skin_mod.method == geo_kernel::modifiers::deform::skin::SkinningMethod::DualQuaternion;
                                            if ui.selectable_label(!is_dqs, "LBS").clicked() {
                                                skin_mod.method = geo_kernel::modifiers::deform::skin::SkinningMethod::LinearBlend;
                                            }
                                            if ui.selectable_label(is_dqs, "DQS").on_hover_text("Dual Quaternion Skinning prevents candy-wrapper joint twisting artifacts").clicked() {
                                                skin_mod.method = geo_kernel::modifiers::deform::skin::SkinningMethod::DualQuaternion;
                                            }
                                        });
                                    }

                                    if let Some(bool_mod) = modifier.downcast_mut::<geo_kernel::modifiers::topology::BooleanModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Cutter Target:");
                                            let cur_target = bool_mod.target_node_name.as_deref().unwrap_or("None");
                                            egui::ComboBox::from_id_salt(format!("bool_mod_target_{}", i))
                                                .selected_text(cur_target)
                                                .show_ui(ui, |ui| {
                                                    for (_, mname) in available_mesh_ids {
                                                        if mname != node_name
                                                            && ui.selectable_label(bool_mod.target_node_name.as_deref() == Some(mname.as_str()), mname).clicked() {
                                                                bool_mod.target_node_name = Some(mname.clone());
                                                            }
                                                    }
                                                });
                                        });
                                    }

                                    if let Some(vdb_bool) = modifier.downcast_mut::<geo_kernel::modifiers::topology::VdbBooleanModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Operand:");
                                            let cur_target = vdb_bool.target_node_name.as_deref().unwrap_or("Default Sphere");
                                            egui::ComboBox::from_id_salt(format!("vdb_bool_target_{}", i))
                                                .selected_text(cur_target)
                                                .show_ui(ui, |ui| {
                                                    for (_, mname) in available_mesh_ids {
                                                        if mname != node_name
                                                            && ui.selectable_label(vdb_bool.target_node_name.as_deref() == Some(mname.as_str()), mname).clicked() {
                                                                vdb_bool.target_node_name = Some(mname.clone());
                                                            }
                                                    }
                                                });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.selectable_value(&mut vdb_bool.operation, VdbBooleanOp::SmoothUnion, "Smooth");
                                            ui.selectable_value(&mut vdb_bool.operation, VdbBooleanOp::Union, "Union");
                                            ui.selectable_value(&mut vdb_bool.operation, VdbBooleanOp::Difference, "Diff");
                                            ui.selectable_value(&mut vdb_bool.operation, VdbBooleanOp::Intersection, "Intersect");
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Voxel:");
                                            ui.add(egui::DragValue::new(&mut vdb_bool.voxel_size).speed(0.005).range(0.03..=0.35));
                                            if vdb_bool.operation == VdbBooleanOp::SmoothUnion {
                                                ui.label("Blend:");
                                                ui.add(egui::DragValue::new(&mut vdb_bool.smooth_radius).speed(0.01).range(0.0..=1.0));
                                            }
                                        });
                                    }

                                    if let Some(bev_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::BevelModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Width:");
                                            ui.add(egui::DragValue::new(&mut bev_mod.width).speed(0.01).range(0.001..=5.0));
                                            ui.label("Min Angle:");
                                            let mut deg = bev_mod.min_angle_radians.to_degrees();
                                            if ui.add(egui::Slider::new(&mut deg, 0.0..=180.0).suffix(" deg")).changed() {
                                                bev_mod.min_angle_radians = deg.to_radians();
                                            }
                                        });
                                    }

                                    if let Some(cc_mod) = modifier.downcast_mut::<geo_kernel::CatmullClarkModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Iterations:");
                                            ui.add(egui::DragValue::new(&mut cc_mod.iterations).speed(0.1).range(1..=6));
                                            ui.checkbox(&mut cc_mod.evaluate_limit, "Limit Surface");
                                        });
                                    }

                                    if let Some(mirror_mod) = modifier.downcast_mut::<geo_kernel::MirrorModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Axis:");
                                            ui.selectable_value(&mut mirror_mod.axis, geo_kernel::MirrorAxis::X, "X");
                                            ui.selectable_value(&mut mirror_mod.axis, geo_kernel::MirrorAxis::Y, "Y");
                                            ui.selectable_value(&mut mirror_mod.axis, geo_kernel::MirrorAxis::Z, "Z");
                                        });
                                    }

                                    if let Some(sub_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::SubdivideModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Iterations:");
                                            ui.add(egui::DragValue::new(&mut sub_mod.iterations).speed(0.1).range(1..=6));
                                        });
                                    }

                                    if let Some(solidify_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::SolidifyModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Thickness:");
                                            ui.add(egui::DragValue::new(&mut solidify_mod.thickness).speed(0.01));
                                            ui.label("Offset:");
                                            ui.add(egui::Slider::new(&mut solidify_mod.offset, -1.0..=1.0));
                                            ui.checkbox(&mut solidify_mod.rim_only, "Rim Only");
                                        });
                                    }

                                    if let Some(array_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::ArrayModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Mode:");
                                            ui.selectable_value(&mut array_mod.mode, geo_kernel::ArrayMode::Linear, "Linear");
                                            ui.selectable_value(&mut array_mod.mode, geo_kernel::ArrayMode::Radial, "Radial / Spiral");
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Count:");
                                            ui.add(egui::DragValue::new(&mut array_mod.count).speed(0.2).range(1..=64));
                                            ui.checkbox(&mut array_mod.merge, "Merge Vertices");
                                            if array_mod.merge {
                                                ui.add(egui::DragValue::new(&mut array_mod.merge_distance).speed(0.001).prefix("Dist: "));
                                            }
                                        });
                                        match array_mod.mode {
                                            geo_kernel::ArrayMode::Linear => {
                                                ui.horizontal(|ui| {
                                                    ui.label("Rel Offset:");
                                                    ui.add(egui::DragValue::new(&mut array_mod.relative_offset.x).speed(0.05).prefix("X: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.relative_offset.y).speed(0.05).prefix("Y: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.relative_offset.z).speed(0.05).prefix("Z: "));
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Const Offset:");
                                                    ui.add(egui::DragValue::new(&mut array_mod.constant_offset.x).speed(0.05).prefix("X: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.constant_offset.y).speed(0.05).prefix("Y: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.constant_offset.z).speed(0.05).prefix("Z: "));
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Scale Step:");
                                                    ui.add(egui::DragValue::new(&mut array_mod.scale_step.x).speed(0.02).prefix("X: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.scale_step.y).speed(0.02).prefix("Y: "));
                                                    ui.add(egui::DragValue::new(&mut array_mod.scale_step.z).speed(0.02).prefix("Z: "));
                                                });
                                            }
                                            geo_kernel::ArrayMode::Radial => {
                                                ui.horizontal(|ui| {
                                                    ui.label("Total Angle (deg):");
                                                    ui.add(egui::DragValue::new(&mut array_mod.total_angle_degrees).speed(1.0).range(1.0..=720.0));
                                                    ui.label("Axis:");
                                                    ui.selectable_value(&mut array_mod.radial_axis, geo_kernel::RadialAxis::Y, "Y");
                                                    ui.selectable_value(&mut array_mod.radial_axis, geo_kernel::RadialAxis::X, "X");
                                                    ui.selectable_value(&mut array_mod.radial_axis, geo_kernel::RadialAxis::Z, "Z");
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Spiral Rise (step):");
                                                    ui.add(egui::DragValue::new(&mut array_mod.spiral_height_offset).speed(0.05));
                                                });
                                            }
                                        }
                                    }

                                    if let Some(smooth_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::SmoothModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Factor:");
                                            ui.add(egui::Slider::new(&mut smooth_mod.factor, 0.0..=1.0));
                                            ui.label("Iterations:");
                                            ui.add(egui::DragValue::new(&mut smooth_mod.iterations).range(1..=50));
                                        });
                                    }

                                    if let Some(shrink_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::ShrinkwrapModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Target Mesh:");
                                            let cur_target = shrink_mod.target_node_name.as_deref().unwrap_or("None");
                                            egui::ComboBox::from_id_salt(format!("shrink_mod_target_{}", i))
                                                .selected_text(cur_target)
                                                .show_ui(ui, |ui| {
                                                    for (_, mname) in available_mesh_ids {
                                                        if mname != node_name
                                                            && ui.selectable_label(shrink_mod.target_node_name.as_deref() == Some(mname.as_str()), mname).clicked() {
                                                                shrink_mod.target_node_name = Some(mname.clone());
                                                            }
                                                    }
                                                });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Method:");
                                            egui::ComboBox::from_id_salt(format!("shrink_mod_method_{}", i))
                                                .selected_text(match shrink_mod.method {
                                                    ShrinkwrapMethod::NearestSurfacePoint => "Nearest Surface",
                                                    ShrinkwrapMethod::ProjectNormal => "Project Normal",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut shrink_mod.method, ShrinkwrapMethod::NearestSurfacePoint, "Nearest Surface");
                                                    ui.selectable_value(&mut shrink_mod.method, ShrinkwrapMethod::ProjectNormal, "Project Normal");
                                                });
                                            ui.label("Offset:");
                                            ui.add(egui::DragValue::new(&mut shrink_mod.offset).speed(0.01));
                                        });
                                    }

                                    if let Some(deform_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::SimpleDeformModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Method:");
                                            egui::ComboBox::from_id_salt(format!("deform_mod_method_{}", i))
                                                .selected_text(match deform_mod.method {
                                                    SimpleDeformMethod::Twist => "Twist",
                                                    SimpleDeformMethod::Bend => "Bend",
                                                    SimpleDeformMethod::Taper => "Taper",
                                                    SimpleDeformMethod::Stretch => "Stretch",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut deform_mod.method, SimpleDeformMethod::Twist, "Twist");
                                                    ui.selectable_value(&mut deform_mod.method, SimpleDeformMethod::Bend, "Bend");
                                                    ui.selectable_value(&mut deform_mod.method, SimpleDeformMethod::Taper, "Taper");
                                                    ui.selectable_value(&mut deform_mod.method, SimpleDeformMethod::Stretch, "Stretch");
                                                });
                                            ui.label("Axis:");
                                            egui::ComboBox::from_id_salt(format!("deform_mod_axis_{}", i))
                                                .selected_text(match deform_mod.axis {
                                                    DeformAxis::X => "X",
                                                    DeformAxis::Y => "Y",
                                                    DeformAxis::Z => "Z",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut deform_mod.axis, DeformAxis::X, "X");
                                                    ui.selectable_value(&mut deform_mod.axis, DeformAxis::Y, "Y");
                                                    ui.selectable_value(&mut deform_mod.axis, DeformAxis::Z, "Z");
                                                });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Factor:");
                                            let speed = if matches!(deform_mod.method, SimpleDeformMethod::Twist | SimpleDeformMethod::Bend) { 0.05 } else { 0.02 };
                                            ui.add(egui::DragValue::new(&mut deform_mod.factor).speed(speed));
                                            ui.label("Limits:");
                                            ui.add(egui::Slider::new(&mut deform_mod.limits.0, 0.0..=1.0).text("Min"));
                                            ui.add(egui::Slider::new(&mut deform_mod.limits.1, 0.0..=1.0).text("Max"));
                                        });
                                    }

                                    // ── Geometry Nodes modifier inspector ──
                                    if let Some(gn_mod) = modifier.downcast_mut::<geo_nodes::GeometryNodesModifier>() {
                                        let node_count = gn_mod.graph.nodes.len();
                                        ui.horizontal(|ui| {
                                            ui.label(format!("Graph: {} node{}", node_count, if node_count == 1 { "" } else { "s" }));
                                            if ui.button("Open in Geo Node Editor").clicked() {
                                                _actions.open_geo_node_editor = true;
                                            }
                                        });
                                        ui.label(egui::RichText::new("Edit the graph in the Geometry Node Editor panel.")
                                            .small()
                                            .color(egui::Color32::from_gray(160)));
                                    }

}
