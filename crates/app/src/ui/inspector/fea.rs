//! FEA Structural Simulation & Stress Tensor Inspector Panel.
//!
//! Provides linear elasticity solving, material presets, applied loads/supports,
//! and Von Mises equivalent stress + Factor of Safety (FoS) failure analysis.

use crate::commands::modeling::RunFeaSimulationCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;
use core_math::Vec3;
use geo_kernel::{
    AppliedLoad, FeaConfig, FeaMaterial, FeaReport, MaterialPreset, SupportConstraint,
};
use graph_engine::{Command, NodeData, NodeId};

/// Persistent UI State for the FEA Structural Simulation panel
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FeaUiState {
    pub preset: MaterialPreset,
    pub custom_youngs_gpa: f32,
    pub custom_poissons: f32,
    pub custom_yield_mpa: f32,
    pub load_force_z: f32,
    pub include_gravity: bool,
    pub deformation_scale: f32,
    pub last_report: Option<FeaReport>,
}

impl Default for FeaUiState {
    fn default() -> Self {
        Self {
            preset: MaterialPreset::StructuralSteel,
            custom_youngs_gpa: 210.0,
            custom_poissons: 0.30,
            custom_yield_mpa: 250.0,
            load_force_z: -500.0,
            include_gravity: true,
            deformation_scale: 100.0,
            last_report: None,
        }
    }
}

pub fn draw_fea_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("FEA Structural Analysis");
    ui.label(
        egui::RichText::new(
            "Linear elasticity, Cauchy stress tensors, & Von Mises yield criteria.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = egui::Id::new("fea_inspector_ui_state");
    let mut fea_state: FeaUiState = ui.data_mut(|d| d.get_temp(state_id).unwrap_or_default());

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
                egui::RichText::new("Select a 3D solid mesh to run FEA simulation.").italics(),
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
    ui.label(format!("Active Body: {}", node_name));
    ui.add_space(4.0);

    // 1. Material Properties & Yield Standard
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. Structural Material").strong());

        ui.horizontal(|ui| {
            ui.label("Material:");
            egui::ComboBox::from_id_salt("fea_mat_combo")
                .selected_text(match fea_state.preset {
                    MaterialPreset::StructuralSteel => "Structural Steel (A36)",
                    MaterialPreset::Aluminum6061 => "Aluminum 6061-T6",
                    MaterialPreset::TitaniumTi6Al4V => "Titanium Ti-6Al-4V",
                    MaterialPreset::PlaPlastic => "PLA Plastic (3D Print)",
                    MaterialPreset::AbsPlastic => "ABS Plastic",
                    MaterialPreset::Custom => "Custom Material",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut fea_state.preset,
                        MaterialPreset::StructuralSteel,
                        "Structural Steel (A36)",
                    );
                    ui.selectable_value(
                        &mut fea_state.preset,
                        MaterialPreset::Aluminum6061,
                        "Aluminum 6061-T6",
                    );
                    ui.selectable_value(
                        &mut fea_state.preset,
                        MaterialPreset::TitaniumTi6Al4V,
                        "Titanium Ti-6Al-4V",
                    );
                    ui.selectable_value(
                        &mut fea_state.preset,
                        MaterialPreset::PlaPlastic,
                        "PLA Plastic (3D Print)",
                    );
                    ui.selectable_value(
                        &mut fea_state.preset,
                        MaterialPreset::AbsPlastic,
                        "ABS Plastic",
                    );
                });
        });

        let mat = FeaMaterial::from_preset(fea_state.preset);

        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(format!(
                "E = {:.1} GPa, ν = {:.2}, σ_yield = {:.1} MPa, ρ = {:.0} kg/m³",
                mat.youngs_modulus_gpa,
                mat.poissons_ratio,
                mat.yield_strength_mpa,
                mat.density_kg_m3
            ))
            .small()
            .weak(),
        );
    });

    ui.add_space(4.0);

    // 2. Loads, Supports & Boundary Setup
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Loads & Boundary Supports").strong());

        ui.horizontal(|ui| {
            ui.label("Applied Load (Fz):");
            ui.add(
                egui::DragValue::new(&mut fea_state.load_force_z)
                    .speed(10.0)
                    .range(-50000.0..=50000.0)
                    .suffix(" N"),
            );
        });

        ui.horizontal(|ui| {
            ui.checkbox(
                &mut fea_state.include_gravity,
                "Include Gravitational Body Load (-9.81 m/s²)",
            );
        });

        ui.horizontal(|ui| {
            ui.label("Deformation Scale:");
            ui.add(
                egui::DragValue::new(&mut fea_state.deformation_scale)
                    .speed(1.0)
                    .range(1.0..=1000.0)
                    .suffix("x"),
            );
        });
    });

    ui.add_space(6.0);

    // 3. Solve Simulation
    let mat = FeaMaterial::from_preset(fea_state.preset);
    if ui.button("⚡ Solve FEA Simulation").clicked() {
        if let Some(node) = state.scene.nodes.get(node_id) {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                let (min, max) = base_mesh.bounding_box();
                let threshold_z_bottom = min.z + (max.z - min.z) * 0.15;
                let threshold_z_top = max.z - (max.z - min.z) * 0.15;

                let mut bottom_nodes = Vec::new();
                let mut top_nodes = Vec::new();

                for (idx, (_, v)) in base_mesh.vertices.iter().enumerate() {
                    if v.position.z <= threshold_z_bottom {
                        bottom_nodes.push(idx);
                    } else if v.position.z >= threshold_z_top {
                        top_nodes.push(idx);
                    }
                }

                let config = FeaConfig {
                    material: mat,
                    supports: vec![SupportConstraint::new_fixed(bottom_nodes)],
                    loads: vec![AppliedLoad::new(
                        Vec3::new(0.0, 0.0, fea_state.load_force_z),
                        top_nodes,
                    )],
                    include_gravity: fea_state.include_gravity,
                    deformation_scale: fea_state.deformation_scale,
                };

                let mut cmd = RunFeaSimulationCommand::new(node_id, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    state.fea_report = cmd.report.clone();
                    state.fea_node_id = Some(node_id);
                    state.show_fea_heatmap = true;
                    fea_state.last_report = cmd.report;
                    state.scene.mark_dirty(node_id);
                }
            }
        }
    }

    // Synchronize if report exists in state
    if fea_state.last_report.is_none() && state.fea_report.is_some() {
        fea_state.last_report = state.fea_report.clone();
    }

    if fea_state.last_report.is_some() || state.fea_report.is_some() {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut state.show_fea_heatmap, "Display Viewport Heatmap");
            if ui.button("Clear Heatmap").clicked() {
                state.fea_report = None;
                state.fea_node_id = None;
                fea_state.last_report = None;
            }
        });
    }

    ui.add_space(4.0);

    // 4. Results & Integrity Display
    if let Some(ref report) = fea_state.last_report {
        ui.group(|ui| {
            ui.label(egui::RichText::new("3. Failure & Safety Analysis").strong());
            ui.label(format!(
                "Peak Von Mises: {:.2} MPa",
                report.max_von_mises_mpa
            ));
            ui.label(format!(
                "Max Displacement: {:.3} mm",
                report.max_displacement_mm
            ));

            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label("Factor of Safety (FoS):");
                let fos = report.min_factor_of_safety;
                let (color, status) = if fos >= 2.0 {
                    (egui::Color32::from_rgb(80, 220, 100), "SAFE")
                } else if fos >= 1.0 {
                    (egui::Color32::from_rgb(255, 200, 50), "MARGINAL")
                } else {
                    (egui::Color32::from_rgb(255, 70, 70), "CRITICAL YIELD")
                };
                ui.label(
                    egui::RichText::new(format!("FoS = {:.2} [{}]", fos, status))
                        .color(color)
                        .strong(),
                );
            });

            ui.label(
                egui::RichText::new(format!(
                    "Yield Exceeded: {} | Safety Margin: {:.1}%",
                    if report.is_yield_exceeded {
                        "YES (Plastic Deformation)"
                    } else {
                        "NO (Elastic)"
                    },
                    ((report.min_factor_of_safety - 1.0) * 100.0).max(-100.0)
                ))
                .small()
                .weak(),
            );
        });
    } else {
        ui.group(|ui| {
            ui.label(egui::RichText::new("3. Failure & Safety Analysis").strong());
            ui.label(
                egui::RichText::new("Click Solve FEA Simulation to compute stress tensors.").weak(),
            );
        });
    }

    ui.data_mut(|d| d.insert_temp(state_id, fea_state));
}
