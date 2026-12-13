use crate::state::AppState;
use core_math::{vec3, Transform, Vec3};
use egui::Ui;
use geo_kernel::{
    SphFluidSimulator, SphSettings,
};
use graph_engine::{CollisionShape, NodeData, NodeId, RigidBodyComponent, RigidBodyType, SceneNode};

use super::super::particles_tab::draw_particles_tab;

/// Selected physics simulation subsystem tab in the Inspector
use super::cloth_and_cables::{draw_catenary_cables_tab, draw_xpbd_cloth_tab};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PhysicsSubTab {
    #[default]
    RigidBody,
    Constraints,
    SphFluids,
    XpbdCloth,
    CatenaryCables,
    Particles,
}

#[allow(dead_code)]
pub fn draw_physics_panel(ui: &mut Ui, state: &mut AppState, sel_id: NodeId) {
    ui.heading("Dynamics & Simulation Hub");
    ui.separator();

    // Subsystem Tabs
    ui.horizontal(|ui| {
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::RigidBody,
                "Rigid Bodies",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::RigidBody;
        }
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::SphFluids,
                "SPH Fluids",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::SphFluids;
        }
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::XpbdCloth,
                "XPBD Cloth",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::XpbdCloth;
        }
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::CatenaryCables,
                "Cables",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::CatenaryCables;
        }
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::Constraints,
                "Constraints",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::Constraints;
        }
        if ui
            .selectable_label(
                state.physics_sub_tab == PhysicsSubTab::Particles,
                "Particles",
            )
            .clicked()
        {
            state.physics_sub_tab = PhysicsSubTab::Particles;
        }
    });
    ui.separator();

    match state.physics_sub_tab {
        PhysicsSubTab::RigidBody => draw_rigid_body_tab(ui, state, sel_id),
        PhysicsSubTab::SphFluids => draw_sph_fluids_tab(ui, state),
        PhysicsSubTab::XpbdCloth => draw_xpbd_cloth_tab(ui, state, sel_id),
        PhysicsSubTab::CatenaryCables => draw_catenary_cables_tab(ui, state, sel_id),
        PhysicsSubTab::Constraints => super::super::constraints_tab::draw_constraints_tab(ui, state),
        PhysicsSubTab::Particles => draw_particles_tab(ui, state),
    }
}

fn draw_rigid_body_tab(ui: &mut Ui, state: &mut AppState, sel_id: NodeId) {
    let has_body = state.physics.bodies.contains_key(&sel_id);

    if !has_body {
        ui.label("No Rigid Body component attached to active node.");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .button("+ Add Active Rigid Body")
                .on_hover_text("Dynamic body influenced by gravity and impulses")
                .clicked()
            {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    let shape = match &node.data {
                        NodeData::Mesh { base_mesh, .. } => {
                            let (min, max) = base_mesh.bounding_box();
                            let half_extents = (max - min) * 0.5;
                            CollisionShape::Box { half_extents }
                        }
                        _ => CollisionShape::Sphere { radius: 1.0 },
                    };
                    let body = RigidBodyComponent::new_active(
                        shape,
                        1.0,
                        node.local_transform.translation,
                        node.local_transform.rotation,
                    );
                    state.physics.add_body(sel_id, body);
                    state.set_status_message("Added active dynamic rigid body.");
                }
            }
            if ui
                .button("+ Add Passive Obstacle")
                .on_hover_text("Static obstacle collider (floor, wall, pillar)")
                .clicked()
            {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    let shape = match &node.data {
                        NodeData::Mesh { base_mesh, .. } => {
                            let (min, max) = base_mesh.bounding_box();
                            let half_extents = (max - min) * 0.5;
                            CollisionShape::Box { half_extents }
                        }
                        _ => CollisionShape::Box {
                            half_extents: Vec3::splat(1.0),
                        },
                    };
                    let body = RigidBodyComponent::new_passive(
                        shape,
                        node.local_transform.translation,
                        node.local_transform.rotation,
                    );
                    state.physics.add_body(sel_id, body);
                    state.set_status_message("Added passive static obstacle.");
                }
            }
        });
    } else {
        let mut remove_requested = false;
        if let Some(body) = state.physics.bodies.get_mut(&sel_id) {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Rigid Body Settings").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Remove").clicked() {
                            remove_requested = true;
                        }
                    });
                });
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Type:");
                    let is_active = body.body_type == RigidBodyType::Active;
                    if ui.selectable_label(is_active, "Active (Dynamic)").clicked() {
                        body.body_type = RigidBodyType::Active;
                        if body.mass <= 0.0 {
                            body.mass = 1.0;
                        }
                    }
                    if ui
                        .selectable_label(!is_active, "Passive (Static)")
                        .clicked()
                    {
                        body.body_type = RigidBodyType::Passive;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Collision Shape:");
                    let is_box = matches!(body.shape, CollisionShape::Box { .. });
                    let is_sphere = matches!(body.shape, CollisionShape::Sphere { .. });
                    let is_cyl = matches!(body.shape, CollisionShape::Cylinder { .. });
                    if ui.selectable_label(is_box, "Box").clicked() {
                        body.shape = CollisionShape::Box {
                            half_extents: Vec3::splat(0.5),
                        };
                    }
                    if ui.selectable_label(is_sphere, "Sphere").clicked() {
                        body.shape = CollisionShape::Sphere { radius: 0.5 };
                    }
                    if ui.selectable_label(is_cyl, "Cylinder").clicked() {
                        body.shape = CollisionShape::Cylinder {
                            radius: 1.0,
                            half_height: 2.0,
                        };
                    }
                });

                if body.body_type == RigidBodyType::Active {
                    ui.horizontal(|ui| {
                        ui.label("Mass (kg):");
                        ui.add(
                            egui::DragValue::new(&mut body.mass)
                                .speed(0.1)
                                .range(0.01..=1000.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Forward Kick (+Z)").clicked() {
                            body.apply_impulse(Vec3::new(0.0, 2.0, 8.0));
                        }
                        if ui.button("Upward Blast (+Y)").clicked() {
                            body.apply_impulse(Vec3::new(0.0, 10.0, 0.0));
                        }
                    });
                }

                ui.horizontal(|ui| {
                    ui.label("Restitution (Bounce):");
                    ui.add(egui::Slider::new(&mut body.restitution, 0.0..=1.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Friction:");
                    ui.add(egui::Slider::new(&mut body.friction, 0.0..=1.0));
                });
                ui.checkbox(&mut body.enabled, "Enabled in Simulation");
            });
        }

        if remove_requested {
            state.physics.remove_body(sel_id);
            state.set_status_message("Removed rigid body.");
        }
    }

    ui.add_space(8.0);
    ui.separator();
    ui.heading("World Physics Settings");
    ui.checkbox(
        &mut state.physics.is_simulating,
        "Active Simulation on Play",
    );

    let mut has_ground = state.physics.ground_plane_y.is_some();
    if ui
        .checkbox(&mut has_ground, "Floor Collision Plane (Y = 0)")
        .changed()
    {
        state.physics.ground_plane_y = if has_ground { Some(0.0) } else { None };
    }

    ui.horizontal(|ui| {
        ui.label("Gravity Y (m/s2):");
        ui.add(
            egui::DragValue::new(&mut state.physics.gravity.y)
                .speed(0.1)
                .range(-50.0..=50.0),
        );
    });

    ui.horizontal(|ui| {
        if ui.button("Reset Positions").clicked() {
            state.physics.reset_simulation(&mut state.scene);
            state.set_status_message("Reset physics positions.");
        }
        if ui.button("Bake to Keyframes").clicked() {
            let start = state.animation.start_frame as u32;
            let end = state.animation.end_frame as u32;
            let fps = state.animation.fps;
            state.physics.bake_to_keyframes(
                &mut state.scene,
                &mut state.animation,
                start,
                end,
                fps,
            );
            state.set_status_message("Baked physics motion to animation keyframes.");
        }
    });
}

fn draw_sph_fluids_tab(ui: &mut Ui, state: &mut AppState) {
    ui.heading("SPH Liquid Fluid Dynamics");
    ui.label(egui::RichText::new("Smoothed Particle Hydrodynamics (SPH) solver with Navier-Stokes pressure Poisson and Marching Cubes surface extraction.").small().weak());
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Fluid Viscosity:");
        ui.add(egui::Slider::new(&mut state.fluid_viscosity, 0.01..=1.0).text("Pa.s"));
    });

    ui.horizontal(|ui| {
        ui.label("Rest Density:");
        ui.add(egui::Slider::new(&mut state.fluid_rest_density, 500.0..=2000.0).text("kg/m3"));
    });

    ui.horizontal(|ui| {
        ui.label("Grid Resolution:");
        ui.add(egui::Slider::new(&mut state.fluid_grid_step, 0.08..=0.4).text("m"));
    });

    ui.add_space(4.0);
    ui.label("Particle Spawn Presets:");
    ui.horizontal(|ui| {
        if ui.button("Dam-Break Block (64p)").clicked() {
            let mut sim = SphFluidSimulator::new(SphSettings {
                viscosity: state.fluid_viscosity,
                rest_density: state.fluid_rest_density,
                ..Default::default()
            });
            sim.spawn_block(vec3(-0.3, 1.0, -0.3), vec3(0.6, 0.6, 0.6), 0.15);
            state.active_fluid_sim = Some(sim);
            state.set_status_message("Spawned 64 SPH fluid particles.");
        }
        if ui.button("Wave Column (216p)").clicked() {
            let mut sim = SphFluidSimulator::new(SphSettings {
                viscosity: state.fluid_viscosity,
                rest_density: state.fluid_rest_density,
                ..Default::default()
            });
            sim.spawn_block(vec3(-0.4, 0.5, -0.4), vec3(0.8, 1.2, 0.8), 0.15);
            state.active_fluid_sim = Some(sim);
            state.set_status_message("Spawned 216 SPH fluid particles in wave column.");
        }
        if ui.button("Droplet (27p)").clicked() {
            let mut sim = SphFluidSimulator::new(SphSettings {
                viscosity: state.fluid_viscosity,
                rest_density: state.fluid_rest_density,
                ..Default::default()
            });
            sim.spawn_block(vec3(-0.15, 2.5, -0.15), vec3(0.3, 0.3, 0.3), 0.1);
            state.active_fluid_sim = Some(sim);
            state.set_status_message("Spawned 27 droplet fluid particles.");
        }
    });

    ui.add_space(4.0);
    let mut step_dt = None;
    let mut clear_fluid = false;
    let mut reconstruct = false;

    if let Some(ref sim) = state.active_fluid_sim {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Active Particles: {}", sim.particles.len()));
                if ui.small_button("Clear Sim").clicked() {
                    clear_fluid = true;
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Step Physics (16ms)").clicked() {
                    step_dt = Some(0.016);
                }
                if ui.button("Step Physics (50ms)").clicked() {
                    step_dt = Some(0.05);
                }
            });
            ui.add_space(4.0);
            if ui
                .button("Reconstruct Watertight Fluid Mesh")
                .on_hover_text("Generates surface via Marching Cubes")
                .clicked()
            {
                reconstruct = true;
            }
        });
    }

    if clear_fluid {
        state.active_fluid_sim = None;
    } else if let Some(dt) = step_dt {
        if let Some(ref mut sim) = state.active_fluid_sim {
            sim.step(dt);
        }
    } else if reconstruct {
        if let Some(ref sim) = state.active_fluid_sim {
            let mesh = sim.reconstruct_surface_mesh(state.fluid_grid_step, 0.5);
            let node = SceneNode::new_mesh("FluidSurfaceMesh", Transform::IDENTITY, mesh);
            let id = state.scene.add_node(node);
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Reconstructed watertight fluid surface mesh.");
        }
    }
}

