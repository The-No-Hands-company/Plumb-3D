//! Generative Design & SIMP Topology Optimization Inspector Panel.
//!
//! Provides compliance minimization, volume fraction constraints, material selection,
//! and organic solid mesh reconstruction with load-path lattice generation.

use crate::commands::modeling::{ExtractGenerativeMeshCommand, RunTopologyOptimizationCommand};
use crate::state::AppState;
use crate::ui::actions::UiActions;
use core_math::Vec3;
use geo_kernel::{
    AppliedLoad, FeaConfig, FeaMaterial, GenerativeReconstructor, LatticeConfig, MaterialPreset,
    SupportConstraint, TetMesh, TopologyOptimizationConfig, TopologyOptimizationReport,
};
use graph_engine::{Command, NodeData, NodeId};

/// Persistent UI state for the Generative Design & Topology Optimization panel.
#[derive(Debug, Clone)]
pub struct GenerativeUiState {
    pub target_volume_fraction: f32,
    pub penalization_power: f32,
    pub filter_radius_mm: f32,
    pub max_iterations: usize,
    pub material_preset: MaterialPreset,
    pub load_z_n: f32,
    pub solid_threshold: f32,
    pub smooth_iterations: usize,
    pub spawn_new_node: bool,
    pub last_report: Option<TopologyOptimizationReport>,
    pub status_msg: Option<String>,
}

impl Default for GenerativeUiState {
    fn default() -> Self {
        Self {
            target_volume_fraction: 0.40,
            penalization_power: 3.0,
            filter_radius_mm: 12.0,
            max_iterations: 35,
            material_preset: MaterialPreset::Aluminum6061,
            load_z_n: -500.0,
            solid_threshold: 0.40,
            smooth_iterations: 3,
            spawn_new_node: true,
            last_report: None,
            status_msg: None,
        }
    }
}

pub fn draw_generative_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Generative Design & Topology Optimization");
    ui.label(
        egui::RichText::new("SIMP compliance minimization, volume reduction & organic load paths.")
            .small()
            .weak(),
    );
    ui.separator();

    let target_node_id = sel_id.or_else(|| {
        state.scene.nodes.iter().find_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some(id)
            } else {
                None
            }
        })
    });

    let node_id = match target_node_id {
        Some(id) => id,
        None => {
            ui.label(
                egui::RichText::new("Select a 3D solid mesh to run generative optimization.")
                    .italics(),
            );
            return;
        }
    };

    let node_name = state
        .scene
        .nodes
        .get(node_id)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    ui.label(format!("Design Space Body: {}", node_name));
    ui.add_space(4.0);

    let state_id = ui.make_persistent_id("generative_ui_state");
    let mut gen_state = ui
        .data_mut(|d| d.get_temp::<GenerativeUiState>(state_id))
        .unwrap_or_default();

    // 1. Optimization Objectives & Constraints
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. Optimization Objectives").strong());

        ui.horizontal(|ui| {
            ui.label("Target Volume Fraction (Vf):");
            ui.add(
                egui::Slider::new(&mut gen_state.target_volume_fraction, 0.10..=0.80)
                    .custom_formatter(|v, _| {
                        format!("{:.0}% (Weight -{:.0}%)", v * 100.0, (1.0 - v) * 100.0)
                    }),
            );
        });

        ui.horizontal(|ui| {
            ui.label("SIMP Penalization (p):");
            ui.add(
                egui::DragValue::new(&mut gen_state.penalization_power)
                    .speed(0.1)
                    .range(1.0..=5.0),
            );

            ui.label("Filter Radius (Rmin):");
            ui.add(
                egui::DragValue::new(&mut gen_state.filter_radius_mm)
                    .speed(0.5)
                    .range(1.0..=50.0)
                    .suffix(" mm"),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Max Iterations:");
            ui.add(egui::DragValue::new(&mut gen_state.max_iterations).range(5..=100));
        });
    });

    ui.add_space(4.0);

    // 2. Material & Boundary Setup
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Material & Applied Loads").strong());

        ui.horizontal(|ui| {
            ui.label("Material:");
            egui::ComboBox::from_id_salt("gen_mat_combo")
                .selected_text(match gen_state.material_preset {
                    MaterialPreset::Aluminum6061 => "Aluminum 6061-T6",
                    MaterialPreset::StructuralSteel => "Structural Steel (A36)",
                    MaterialPreset::TitaniumTi6Al4V => "Titanium Ti-6Al-4V",
                    MaterialPreset::PlaPlastic => "PLA Plastic",
                    MaterialPreset::AbsPlastic => "ABS Plastic",
                    MaterialPreset::Custom => "Custom Material",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut gen_state.material_preset,
                        MaterialPreset::Aluminum6061,
                        "Aluminum 6061-T6",
                    );
                    ui.selectable_value(
                        &mut gen_state.material_preset,
                        MaterialPreset::StructuralSteel,
                        "Structural Steel (A36)",
                    );
                    ui.selectable_value(
                        &mut gen_state.material_preset,
                        MaterialPreset::TitaniumTi6Al4V,
                        "Titanium Ti-6Al-4V",
                    );
                    ui.selectable_value(
                        &mut gen_state.material_preset,
                        MaterialPreset::PlaPlastic,
                        "PLA Plastic",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Applied Force (Z):");
            ui.add(
                egui::DragValue::new(&mut gen_state.load_z_n)
                    .speed(10.0)
                    .suffix(" N"),
            );
            ui.label(
                egui::RichText::new("Base anchors auto-applied")
                    .small()
                    .weak(),
            );
        });
    });

    ui.add_space(6.0);

    // 3. Run Optimization Button
    ui.horizontal(|ui| {
        if ui
            .button(egui::RichText::new("⚡ Run Topology Optimization").strong())
            .clicked()
        {
            let material = FeaMaterial::from_preset(gen_state.material_preset);

            // Base supports and top loads
            let fea_cfg = FeaConfig {
                material,
                supports: vec![SupportConstraint::new_fixed(vec![0, 1, 2, 3])],
                loads: vec![AppliedLoad::new(
                    Vec3::new(0.0, 0.0, gen_state.load_z_n),
                    vec![4, 5, 6, 7],
                )],
                include_gravity: false,
                deformation_scale: 1.0,
            };

            let opt_cfg = TopologyOptimizationConfig {
                target_volume_fraction: gen_state.target_volume_fraction,
                penalization_power: gen_state.penalization_power,
                filter_radius_mm: gen_state.filter_radius_mm,
                max_iterations: gen_state.max_iterations,
                move_limit: 0.20,
                min_density: 0.001,
                convergence_tolerance: 0.01,
                solid_threshold: gen_state.solid_threshold,
                preserve_node_indices: Vec::new(),
                lattice: None,
            };

            let mut cmd = RunTopologyOptimizationCommand::new(node_id, fea_cfg, opt_cfg);
            if cmd.execute(&mut state.scene).is_ok() {
                gen_state.last_report = cmd.report;
                gen_state.status_msg = Some("Optimization completed successfully!".to_string());
            } else {
                gen_state.status_msg = Some("Optimization failed to solve".to_string());
            }
        }
    });

    if let Some(ref msg) = gen_state.status_msg {
        ui.label(
            egui::RichText::new(msg)
                .color(egui::Color32::from_rgb(100, 220, 150))
                .small(),
        );
    }

    // 4. Optimization Convergence & Results
    if let Some(ref r) = gen_state.last_report {
        ui.add_space(6.0);
        ui.group(|ui| {
            ui.label(egui::RichText::new("Optimization Metrics").strong());
            ui.label(format!(
                "Initial Compliance: {:.2} J | Final Compliance: {:.2} J",
                r.initial_compliance, r.final_compliance
            ));
            ui.label(format!(
                "Mass Reduction: {:.1}% | Volume Fraction: {:.1}% | Steps: {}",
                r.mass_reduction_percentage,
                r.final_volume_fraction * 100.0,
                r.iteration_history.len()
            ));

            let status_text = if r.converged {
                "CONVERGED (Optimal)"
            } else {
                "ITERATIONS COMPLETED"
            };
            ui.label(
                egui::RichText::new(status_text)
                    .color(if r.converged {
                        egui::Color32::from_rgb(80, 220, 120)
                    } else {
                        egui::Color32::YELLOW
                    })
                    .small()
                    .strong(),
            );
        });

        ui.add_space(6.0);
        // 5. Solid Mesh Reconstruction & Organic Lattice
        ui.group(|ui| {
            ui.label(egui::RichText::new("3. Reconstruction & Lattice Generation").strong());

            ui.horizontal(|ui| {
                ui.label("Density Threshold:");
                ui.add(egui::Slider::new(
                    &mut gen_state.solid_threshold,
                    0.15..=0.75,
                ));

                ui.label("Smoothing:");
                ui.add(egui::DragValue::new(&mut gen_state.smooth_iterations).range(0..=8));
            });

            ui.checkbox(&mut gen_state.spawn_new_node, "Spawn as New Scene Object");

            ui.horizontal(|ui| {
                if ui
                    .button(egui::RichText::new("🌱 Extract Optimized Solid Mesh").strong())
                    .clicked()
                {
                    if let Some(node) = state.scene.nodes.get(node_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let tet_mesh = TetMesh::from_surface_mesh(base_mesh);
                            let solid_mesh = GenerativeReconstructor::reconstruct_solid_mesh(
                                &tet_mesh,
                                &r.element_densities,
                                gen_state.solid_threshold,
                                &[],
                                gen_state.smooth_iterations,
                            );

                            let mut cmd = ExtractGenerativeMeshCommand::new(
                                node_id,
                                solid_mesh,
                                gen_state.spawn_new_node,
                            );
                            if cmd.execute(&mut state.scene).is_ok() {
                                gen_state.status_msg =
                                    Some("Extracted organic solid mesh into scene!".to_string());
                            }
                        }
                    }
                }

                if ui.button("🕸 Extract Organic Lattice").clicked() {
                    if let Some(node) = state.scene.nodes.get(node_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let tet_mesh = TetMesh::from_surface_mesh(base_mesh);
                            let lattice_cfg = LatticeConfig::default();
                            let lattice_mesh = GenerativeReconstructor::generate_lattice_mesh(
                                &tet_mesh,
                                &r.element_densities,
                                &lattice_cfg,
                            );

                            let mut cmd =
                                ExtractGenerativeMeshCommand::new(node_id, lattice_mesh, true);
                            if cmd.execute(&mut state.scene).is_ok() {
                                gen_state.status_msg =
                                    Some("Extracted organic lattice into scene!".to_string());
                            }
                        }
                    }
                }
            });
        });
    }

    ui.data_mut(|d| d.insert_temp(state_id, gen_state));
}
