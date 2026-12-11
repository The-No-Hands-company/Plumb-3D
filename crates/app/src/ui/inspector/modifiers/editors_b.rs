use crate::ui::actions::UiActions;
use geo_kernel::*;
use graph_engine::{AnimationManager, InterpolationMode, NodeId};

pub(super) fn draw_modifier_params_secondary(
    ui: &mut egui::Ui,
    modifier: &mut (dyn Modifier + 'static),
    actions: &mut UiActions,
    animation: &mut AnimationManager,
    sel_id: NodeId,
    cur_frame: f32,
    i: usize,
    can_capture: bool,
) {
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
                                                ui.label("Friction:");
                                                ui.add(egui::Slider::new(&mut particle_mod.bounce_friction, 0.0..=1.0));
                                            }
                                        });
                                        ui.collapsing("Physics", |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label("Gravity:");
                                                ui.add(egui::DragValue::new(&mut particle_mod.gravity.x).speed(0.01).prefix("X:"));
                                                ui.add(egui::DragValue::new(&mut particle_mod.gravity.y).speed(0.01).prefix("Y:"));
                                                ui.add(egui::DragValue::new(&mut particle_mod.gravity.z).speed(0.01).prefix("Z:"));
                                            });
                                            ui.add(egui::Slider::new(&mut particle_mod.drag, 0.0..=5.0).text("Air Drag"));
                                        });
                                        ui.collapsing("Color & Seed", |ui| {
                                            ui.label("Start Color (RGBA):");
                                            ui.horizontal(|ui| {
                                                for (label, v) in [("R", 0usize), ("G", 1), ("B", 2), ("A", 3)] {
                                                    ui.add(egui::DragValue::new(&mut particle_mod.start_color[v]).speed(0.01).range(0.0..=1.0_f32).prefix(label));
                                                }
                                            });
                                            ui.label("End Color (RGBA):");
                                            ui.horizontal(|ui| {
                                                for (label, v) in [("R", 0usize), ("G", 1), ("B", 2), ("A", 3)] {
                                                    ui.add(egui::DragValue::new(&mut particle_mod.end_color[v]).speed(0.01).range(0.0..=1.0_f32).prefix(label));
                                                }
                                            });
                                            let mut seed_i64 = particle_mod.seed as i64;
                                            if ui.add(egui::DragValue::new(&mut seed_i64).speed(1.0).prefix("Seed: ")).changed() {
                                                particle_mod.seed = seed_i64.max(0) as u64;
                                                particle_mod.reset();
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
}
