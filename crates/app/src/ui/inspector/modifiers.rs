use crate::state::AppState;
use crate::ui::actions::UiActions;
use geo_kernel::*;
use graph_engine::{InterpolationMode, NodeData, NodeId};

pub fn draw_modifiers_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    actions: &mut UiActions,
    sel_id: NodeId,
    available_mesh_ids: &[(NodeId, String)],
    available_curve_names: &[String],
) {
    let can_capture = state.selected_node.is_some() && state.previous_selected_node.is_some();
    let cur_frame = state.animation.current_frame;
    let mut convert_stack_to_graph = false;
    let (scene, animation) = (&mut state.scene, &mut state.animation);

    if let Some(node) = scene.nodes.get_mut(sel_id) {
        ui.heading("Modifier Stack");
        let node_name = &node.name;

        if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
            ui.horizontal(|ui| {
                ui.menu_button("+ Add Modifier", |ui| {
                    ui.set_min_width(180.0);
                    ui.label(
                        egui::RichText::new("GENERATE")
                            .small()
                            .color(egui::Color32::from_rgb(100, 180, 255)),
                    );
                    if ui.button("Geometry Nodes").clicked() {
                        actions.add_geometry_nodes_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Subdivide (Catmull-Clark)").clicked() {
                        actions.add_catmull_clark_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Linear Subdivide").clicked() {
                        actions.add_subdivide_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Solidify (Thicken)").clicked() {
                        actions.add_solidify_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Array (Duplicate)").clicked() {
                        actions.add_array_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Bevel (Chamfer)").clicked() {
                        actions.add_bevel_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Boolean Cut (Difference)").clicked() {
                        actions.add_boolean_diff = true;
                        ui.close_menu();
                    }
                    if ui.button("VDB Smooth Boolean").clicked() {
                        actions.add_vdb_boolean_smooth_union = true;
                        ui.close_menu();
                    }
                    if ui.button("Decimate (QEM Simplify)").clicked() {
                        actions.add_decimate_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Screw (Lathe / Revolve)").clicked() {
                        actions.add_screw_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Triangulate").clicked() {
                        actions.add_triangulate_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Wireframe").clicked() {
                        actions.add_wireframe_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Skin Envelope (ZSpheres)").clicked() {
                        actions.add_skin_envelope_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Voxel Remesh (DynaMesh)").clicked() {
                        actions.add_remesh_to_selected = true;
                        ui.close_menu();
                    }

                    ui.separator();
                    ui.label(
                        egui::RichText::new("DEFORM")
                            .small()
                            .color(egui::Color32::from_rgb(255, 180, 100)),
                    );
                    if ui.button("Displace (Texture / Normal)").clicked() {
                        actions.add_displace_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Simple Deform (Twist/Bend)").clicked() {
                        actions.add_simple_deform_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Taper").clicked() {
                        actions.add_taper_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Smooth (Relax)").clicked() {
                        actions.add_smooth_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Shrinkwrap (Wrap onto mesh)").clicked() {
                        actions.add_shrinkwrap_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Curve Deform (Path follow)").clicked() {
                        actions.add_curve_mod_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Lattice (FFD Cage)").clicked() {
                        actions.add_lattice_to_selected = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("SIMULATION & DYNAMICS")
                            .small()
                            .color(egui::Color32::from_rgb(255, 140, 180)),
                    );
                    if ui.button("Cloth Simulation").clicked() {
                        actions.add_cloth_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Particle System").clicked() {
                        actions.add_particle_system_to_selected = true;
                        ui.close_menu();
                    }

                    ui.separator();
                    ui.label(
                        egui::RichText::new("MODIFY & NORMALS")
                            .small()
                            .color(egui::Color32::from_rgb(180, 255, 100)),
                    );
                    if ui.button("Mirror (Symmetry)").clicked() {
                        actions.add_mirror_to_selected = Some(MirrorAxis::X);
                        ui.close_menu();
                    }
                    if ui.button("Vertex Weld (Merge by dist)").clicked() {
                        actions.add_weld_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Weighted Normal").clicked() {
                        actions.add_weighted_normal_to_selected = true;
                        ui.close_menu();
                    }
                    if ui.button("Morpher (Blendshapes)").clicked() {
                        actions.add_morpher_to_selected = true;
                        ui.close_menu();
                    }
                });
            });

            ui.separator();
            let mod_count = modifier_stack.modifiers().len();
            for (i, modifier) in modifier_stack.modifiers_mut().iter_mut().enumerate() {
                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        let mut enabled = modifier.is_enabled();
                                        if ui.checkbox(&mut enabled, "").changed() {
                                            modifier.set_enabled(enabled);
                                        }
                                        ui.label(egui::RichText::new(format!("{}. {}", i + 1, modifier.name())).strong());
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("X").on_hover_text("Delete modifier").clicked() {
                                                actions.remove_modifier_idx = Some(i);
                                            }
                                            if ui.small_button("Apply").on_hover_text("Bake modifier into base mesh").clicked() {
                                                actions.apply_modifier_idx = Some((i, modifier.name().to_string()));
                                            }
                                            if ui.small_button("Dup").on_hover_text("Duplicate modifier").clicked() {
                                                actions.duplicate_modifier_idx = Some(i);
                                            }
                                            if i + 1 < mod_count && ui.small_button("▼").on_hover_text("Move Down").clicked() {
                                                actions.reorder_modifier = Some((i, i + 1));
                                            }
                                            if i > 0 && ui.small_button("▲").on_hover_text("Move Up").clicked() {
                                                actions.reorder_modifier = Some((i, i - 1));
                                            }
                                        });
                                    });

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

                                    if let Some(screw_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::ScrewModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Axis:");
                                            egui::ComboBox::from_id_salt(format!("screw_mod_axis_{}", i))
                                                .selected_text(match screw_mod.axis {
                                                    DeformAxis::X => "X",
                                                    DeformAxis::Y => "Y",
                                                    DeformAxis::Z => "Z",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut screw_mod.axis, DeformAxis::X, "X");
                                                    ui.selectable_value(&mut screw_mod.axis, DeformAxis::Y, "Y");
                                                    ui.selectable_value(&mut screw_mod.axis, DeformAxis::Z, "Z");
                                                });
                                            ui.label("Pitch:");
                                            ui.add(egui::DragValue::new(&mut screw_mod.screw_offset).speed(0.1));
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Angle:");
                                            ui.add(egui::DragValue::new(&mut screw_mod.angle).speed(0.1));
                                            ui.label("Steps:");
                                            ui.add(egui::DragValue::new(&mut screw_mod.steps).range(3..=64));
                                            ui.label("Iterations:");
                                            ui.add(egui::DragValue::new(&mut screw_mod.iterations).range(1..=16));
                                        });
                                    }

                                    if let Some(tri_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::TriangulateModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Quad:");
                                            egui::ComboBox::from_id_salt(format!("tri_mod_quad_{}", i))
                                                .selected_text(format!("{:?}", tri_mod.quad_method))
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut tri_mod.quad_method, QuadMethod::Beauty, "Beauty");
                                                    ui.selectable_value(&mut tri_mod.quad_method, QuadMethod::ShortestDiagonal, "Shortest Diagonal");
                                                    ui.selectable_value(&mut tri_mod.quad_method, QuadMethod::Fixed, "Fixed");
                                                    ui.selectable_value(&mut tri_mod.quad_method, QuadMethod::Alternate, "Alternate");
                                                });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("N-gon:");
                                            egui::ComboBox::from_id_salt(format!("tri_mod_ngon_{}", i))
                                                .selected_text(format!("{:?}", tri_mod.ngon_method))
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut tri_mod.ngon_method, NgonMethod::EarClipping, "Ear Clipping");
                                                    ui.selectable_value(&mut tri_mod.ngon_method, NgonMethod::Fan, "Fan");
                                                });
                                            ui.label("Min Verts:");
                                            ui.add(egui::DragValue::new(&mut tri_mod.min_vertices).range(4..=8));
                                        });
                                    }

                                    if let Some(wire_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::WireframeModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Thickness:");
                                            ui.add(egui::Slider::new(&mut wire_mod.thickness, 0.01..=0.5));
                                        });
                                    }

                                    if let Some(skin_env) = modifier.downcast_mut::<geo_kernel::modifiers::generate::SkinEnvelopeModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Radius (m):");
                                            ui.add(egui::DragValue::new(&mut skin_env.default_radius).speed(0.01).range(0.01..=5.0));
                                            ui.label("Smooth:");
                                            let mut steps = skin_env.smooth_iterations as u32;
                                            if ui.add(egui::DragValue::new(&mut steps).range(0..=8)).changed() {
                                                skin_env.smooth_iterations = steps as usize;
                                            }
                                        });
                                    }

                                    if let Some(remesh_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::RemeshModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Voxel Size (m):");
                                            ui.add(egui::DragValue::new(&mut remesh_mod.voxel_size).speed(0.005).range(0.02..=1.0));
                                            ui.checkbox(&mut remesh_mod.smooth_shading, "Smooth");
                                        });
                                    }

                                    if let Some(dec_mod) = modifier.downcast_mut::<geo_kernel::decimate::DecimateModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Ratio (QEM):");
                                            ui.add(egui::Slider::new(&mut dec_mod.ratio, 0.01..=1.0).text("Target Face %"));
                                        });
                                    }

                                    if let Some(cloth_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::ClothModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Stiffness:");
                                            ui.add(egui::Slider::new(&mut cloth_mod.stiffness, 0.1..=1.0));
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Damping:");
                                            ui.add(egui::Slider::new(&mut cloth_mod.damping, 0.0..=0.1));
                                            ui.checkbox(&mut cloth_mod.ground_collision, "Floor (Y=0)");
                                        });
                                        ui.horizontal(|ui| {
                                            if ui.button("Step (1/60s)").clicked() {
                                                cloth_mod.step(1.0 / 60.0);
                                            }
                                            if ui.button("Reset").clicked() {
                                                cloth_mod.reset();
                                            }
                                        });
                                    }

                                    if let Some(particle_mod) = modifier.downcast_mut::<geo_kernel::modifiers::generate::ParticleSystemModifier>() {
                                        ui.label(format!("Active Particles: {}", particle_mod.particles.len()));
                                        ui.horizontal(|ui| {
                                            ui.label("Rate (p/s):");
                                            ui.add(egui::Slider::new(&mut particle_mod.emission_rate, 1.0..=500.0));
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Lifetime (s):");
                                            ui.add(egui::Slider::new(&mut particle_mod.lifetime, 0.1..=10.0));
                                            ui.label("Size:");
                                            ui.add(egui::Slider::new(&mut particle_mod.particle_size, 0.01..=0.3));
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Speed:");
                                            ui.add(egui::Slider::new(&mut particle_mod.initial_speed, 0.0..=15.0));
                                            ui.label("Spread:");
                                            ui.add(egui::Slider::new(&mut particle_mod.spread, 0.0..=2.0));
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Shape:");
                                            egui::ComboBox::from_id_salt(format!("part_shape_{}", i))
                                                .selected_text(match particle_mod.render_shape {
                                                    ParticleRenderShape::Tetrahedron => "Tetrahedron",
                                                    ParticleRenderShape::Diamond => "Diamond",
                                                    ParticleRenderShape::Quad => "Quad",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut particle_mod.render_shape, ParticleRenderShape::Tetrahedron, "Tetrahedron");
                                                    ui.selectable_value(&mut particle_mod.render_shape, ParticleRenderShape::Diamond, "Diamond");
                                                    ui.selectable_value(&mut particle_mod.render_shape, ParticleRenderShape::Quad, "Quad");
                                                });
                                            ui.checkbox(&mut particle_mod.emit_only, "Emit Only");
                                        });
                                        ui.horizontal(|ui| {
                                            ui.checkbox(&mut particle_mod.floor_collision, "Floor Collision");
                                            if particle_mod.floor_collision {
                                                ui.label("Y:");
                                                ui.add(egui::DragValue::new(&mut particle_mod.floor_y).speed(0.1));
                                                ui.label("Bounce:");
                                                ui.add(egui::Slider::new(&mut particle_mod.bounce_restitution, 0.0..=1.0));
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            if ui.button("Reset Particles").clicked() {
                                                particle_mod.reset();
                                            }
                                        });
                                    }

                                    if let Some(wn_mod) = modifier.downcast_mut::<geo_kernel::modifiers::topology::WeightedNormalModifier>() {
                                        ui.horizontal(|ui| {
                                            ui.label("Weighting:");
                                            egui::ComboBox::from_id_salt(format!("wn_mode_{}", i))
                                                .selected_text(match wn_mod.mode {
                                                    WeightedNormalMode::FaceArea => "Face Area",
                                                    WeightedNormalMode::CornerAngle => "Corner Angle",
                                                    WeightedNormalMode::AreaAndAngle => "Area & Angle",
                                                })
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut wn_mod.mode, WeightedNormalMode::FaceArea, "Face Area");
                                                    ui.selectable_value(&mut wn_mod.mode, WeightedNormalMode::CornerAngle, "Corner Angle");
                                                    ui.selectable_value(&mut wn_mod.mode, WeightedNormalMode::AreaAndAngle, "Area & Angle");
                                                });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Weight:");
                                            ui.add(egui::Slider::new(&mut wn_mod.weight, 0.1..=10.0));
                                            ui.checkbox(&mut wn_mod.keep_sharp, "Keep Sharp");
                                        });
                                    }

                                    if let Some(morph_mod) = modifier.downcast_mut::<geo_kernel::modifiers::deform::MorpherModifier>() {
                                        let mut target_to_remove = None;
                                        ui.label(format!("Morph Targets ({} channels):", morph_mod.targets.len()));

                                        for (t_idx, target) in morph_mod.targets.iter_mut().enumerate() {
                                            ui.horizontal(|ui| {
                                                let channel_name = format!("morph:{}", target.name);
                                                let has_key = animation.has_scalar_keyframe(sel_id, &channel_name, cur_frame);
                                                let key_btn = if has_key {
                                                    egui::RichText::new("[K]").color(egui::Color32::from_rgb(255, 215, 0))
                                                } else {
                                                    egui::RichText::new("[ ]").color(egui::Color32::GRAY)
                                                };
                                                if ui.button(key_btn).on_hover_text("Insert / Remove Keyframe at Current Frame").clicked() {
                                                    if has_key {
                                                        animation.remove_scalar_keyframe(sel_id, &channel_name, cur_frame);
                                                    } else {
                                                        animation.insert_scalar_keyframe(sel_id, &channel_name, cur_frame, target.weight, InterpolationMode::Linear);
                                                    }
                                                }
                                                ui.label(format!("{}:", target.name));
                                                if ui.add(egui::Slider::new(&mut target.weight, 0.0..=1.0).text("Weight")).changed()
                                                    && has_key {
                                                        animation.insert_scalar_keyframe(sel_id, &channel_name, cur_frame, target.weight, InterpolationMode::Linear);
                                                    }
                                                if ui.small_button("X").clicked() {
                                                    target_to_remove = Some(t_idx);
                                                }
                                            });
                                        }

                                        if let Some(t_del) = target_to_remove {
                                            morph_mod.targets.remove(t_del);
                                        }

                                        ui.horizontal(|ui| {
                                            if ui.button("+ Add Empty Channel").clicked() {
                                                let count = morph_mod.targets.len() + 1;
                                                morph_mod.add_target(MorphTarget::new(format!("Channel_{}", count)));
                                            }
                                            if ui.add_enabled(can_capture, egui::Button::new("Capture Target from Selection")).clicked() {
                                                actions.trigger_capture_morph_target = true;
                                            }
                                            if ui.small_button("Zero All").on_hover_text("Reset all shape key weights to 0.0").clicked() {
                                                for t in &mut morph_mod.targets {
                                                    t.weight = 0.0;
                                                }
                                            }
                                        });
                                    }
                                });
            }
            if !modifier_stack.modifiers().is_empty() {
                ui.horizontal(|ui| {
                    if ui
                        .button("Collapse All Modifiers")
                        .on_hover_text("Bake entire stack into base mesh")
                        .clicked()
                    {
                        actions.collapse_modifiers = true;
                    }
                    if ui
                        .button("Convert Stack -> Node Graph")
                        .on_hover_text("Expose this Modifier Stack in the Visual Geometry Node Graph")
                        .clicked()
                    {
                        convert_stack_to_graph = true;
                    }
                });
            }
        }
    }

    if convert_stack_to_graph {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh {
                base_mesh,
                modifier_stack,
                ..
            } = &node.data
            {
                state.geo_node_graph =
                    geo_nodes::GeoNodeGraph::from_modifier_stack(modifier_stack, Some(base_mesh));
            }
        }
    }
}
