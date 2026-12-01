//! CAD Quality, Certification, Mass Properties & Kernel Telemetry Inspector Panel
//!
//! Provides interactive 1-click model validation, 2-manifold watertightness certification,
//! exact physical mass properties & inertia tensors, Grübler-Kutzbach assembly mobility,
//! and geometric kernel benchmark telemetry.

use crate::commands::modeling::{
    AnalyzeAssemblyMobilityCommand, ComputeMassPropertiesCommand, DetectClashCommand,
    RunCadAuditCommand,
};
use crate::state::AppState;
use crate::ui::actions::UiActions;
use geo_kernel::{
    run_kernel_benchmarks, AssemblyMobilityReport, CadAuditConfig, CadAuditReport,
    CadBenchmarkReport, CadCertificationGrade, MaterialDensity, MobilityClassification,
};
use graph_engine::{Command, NodeData, NodeId};

/// Persistent UI state for the CAD Quality & Certification panel
#[derive(Debug, Clone)]
pub struct CadAuditUiState {
    pub material: MaterialDensity,
    pub tolerance_mm: f32,
    pub sliver_threshold: f32,
    pub min_area_mm2: f32,
    pub last_audit_report: Option<CadAuditReport>,
    pub last_mobility_report: Option<AssemblyMobilityReport>,
    pub last_benchmark_report: Option<CadBenchmarkReport>,
    pub status_message: Option<String>,
}

impl Default for CadAuditUiState {
    fn default() -> Self {
        Self {
            material: MaterialDensity::Aluminum6061,
            tolerance_mm: 0.01,
            sliver_threshold: 500.0,
            min_area_mm2: 0.001,
            last_audit_report: None,
            last_mobility_report: None,
            last_benchmark_report: None,
            status_message: None,
        }
    }
}

pub fn draw_cad_audit_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("CAD Solid Certification & Audit");
    ui.label(
        egui::RichText::new(
            "Watertightness, Mass Properties, Kinematic Mobility & Performance Benchmarks.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("cad_audit_ui_state");
    let mut audit_state = ui
        .data_mut(|d| d.get_temp::<CadAuditUiState>(state_id))
        .unwrap_or_default();

    let target_node_id = sel_id.or_else(|| {
        state.scene.nodes.iter().find_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some(id)
            } else {
                None
            }
        })
    });

    // 1. Target Mesh Node Info
    if let Some(node_id) = target_node_id {
        let node_name = state
            .scene
            .nodes
            .get(node_id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        ui.label(format!("Active Solid: {}", node_name));
    } else {
        ui.label(
            egui::RichText::new("No mesh selected. Select a solid in the viewport or outliner.")
                .italics(),
        );
    }
    ui.add_space(4.0);

    // SECTION 1: CAD Solid Health & Watertightness Audit
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. Topological Certification").strong());

        ui.horizontal(|ui| {
            ui.label("Material:");
            egui::ComboBox::from_id_salt("cad_audit_mat_combo")
                .selected_text(audit_state.material.display_name())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::Aluminum6061,
                        "Aluminum 6061-T6 (2700 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::StructuralSteel,
                        "Structural Steel (7850 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::TitaniumGrade5,
                        "Titanium Ti-6Al-4V (4430 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::Brass,
                        "Brass / Bronze (8500 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::CastIron,
                        "Cast Iron (7200 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::CarbonFiber,
                        "Carbon Fiber CFRP (1600 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::AbsPlastic,
                        "ABS Plastic (1040 kg/m³)",
                    );
                    ui.selectable_value(
                        &mut audit_state.material,
                        MaterialDensity::PlaPlastic,
                        "PLA Filament (1240 kg/m³)",
                    );
                });
        });

        ui.add_space(4.0);

        if let Some(node_id) = target_node_id {
            if ui.button("Run CAD Solid Health Audit").clicked() {
                let config = CadAuditConfig {
                    tolerance: audit_state.tolerance_mm * 1e-3,
                    min_face_area: audit_state.min_area_mm2 * 1e-6,
                    sliver_aspect_ratio_threshold: audit_state.sliver_threshold,
                    material: audit_state.material,
                };
                let mut cmd = RunCadAuditCommand::new(node_id, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    audit_state.last_audit_report = cmd.report;
                    audit_state.status_message = Some("CAD Audit completed successfully.".into());
                }
            }
        }

        // Display Audit Results
        if let Some(ref report) = audit_state.last_audit_report {
            ui.add_space(6.0);
            let (bg_color, text_color, grade_title) = match report.grade {
                CadCertificationGrade::GradeACertifiedWatertightSolid => (
                    egui::Color32::from_rgb(20, 80, 40),
                    egui::Color32::GREEN,
                    "GRADE A: CERTIFIED WATERTIGHT SOLID",
                ),
                CadCertificationGrade::GradeBValidOpenSheet => (
                    egui::Color32::from_rgb(90, 80, 20),
                    egui::Color32::YELLOW,
                    "GRADE B: VALID OPEN SURFACE SHEET",
                ),
                CadCertificationGrade::GradeFDefectiveNonManifold => (
                    egui::Color32::from_rgb(90, 20, 20),
                    egui::Color32::RED,
                    "GRADE F: DEFECTIVE / NON-MANIFOLD",
                ),
            };

            egui::Frame::none()
                .fill(bg_color)
                .rounding(4.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.colored_label(text_color, egui::RichText::new(grade_title).strong());
                    ui.label(format!(
                        "Topological Quality Score: {:.1}%",
                        report.topology.quality_score
                    ));
                });

            ui.add_space(4.0);
            egui::Grid::new("cad_audit_metrics_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Watertight:");
                    ui.label(if report.topology.is_watertight {
                        "Yes (Closed Solid)"
                    } else {
                        "No (Open Surface)"
                    });
                    ui.end_row();

                    ui.label("Euler Char (chi):");
                    ui.label(format!(
                        "{} (Genus: {})",
                        report.topology.euler_characteristic, report.topology.genus
                    ));
                    ui.end_row();

                    ui.label("Naked Edges:");
                    ui.label(format!(
                        "{} (across {} loops)",
                        report.topology.naked_edge_count, report.topology.boundary_loop_count
                    ));
                    ui.end_row();

                    ui.label("Non-Manifold Edges:");
                    ui.label(format!("{}", report.topology.non_manifold_edge_count));
                    ui.end_row();

                    ui.label("Bowtie Vertices:");
                    ui.label(format!("{}", report.topology.non_manifold_vertex_count));
                    ui.end_row();

                    ui.label("Sliver Faces:");
                    ui.label(format!("{}", report.topology.sliver_face_count));
                    ui.end_row();

                    ui.label("Degenerate Faces:");
                    ui.label(format!("{}", report.topology.degenerate_face_count));
                    ui.end_row();
                });
        }
    });

    ui.add_space(6.0);

    // SECTION 2: Physical Mass Properties & Inertia
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Physical Mass Properties & Inertia").strong());

        if let Some(node_id) = target_node_id {
            if ui.button("Compute Mass Properties").clicked() {
                let mut cmd = ComputeMassPropertiesCommand::new(node_id, audit_state.material);
                if cmd.execute(&mut state.scene).is_ok() {
                    if let Some(report) = &mut audit_state.last_audit_report {
                        if let Some(mp) = cmd.mass_properties {
                            report.mass_properties = mp;
                        }
                    }
                }
            }
        }

        if let Some(ref report) = audit_state.last_audit_report {
            let mp = &report.mass_properties;
            ui.add_space(4.0);
            egui::Grid::new("cad_mass_props_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Total Mass:");
                    ui.label(format!(
                        "{:.3} kg ({:.1} g)",
                        mp.mass_kg,
                        mp.mass_kg * 1000.0
                    ));
                    ui.end_row();

                    ui.label("Enclosed Volume:");
                    ui.label(format!(
                        "{:.6} m³ ({:.2} cm³)",
                        mp.volume_m3,
                        mp.volume_m3 * 1e6
                    ));
                    ui.end_row();

                    ui.label("Surface Area:");
                    ui.label(format!(
                        "{:.4} m² ({:.1} cm²)",
                        mp.surface_area_m2,
                        mp.surface_area_m2 * 1e4
                    ));
                    ui.end_row();

                    ui.label("Center of Mass:");
                    ui.label(format!(
                        "[{:.2}, {:.2}, {:.2}] mm",
                        mp.center_of_mass.x * 1000.0,
                        mp.center_of_mass.y * 1000.0,
                        mp.center_of_mass.z * 1000.0
                    ));
                    ui.end_row();

                    ui.label("Principal Inertia (I1, I2, I3):");
                    ui.label(format!(
                        "{:.4}, {:.4}, {:.4} kg·m²",
                        mp.principal_moments.x, mp.principal_moments.y, mp.principal_moments.z
                    ));
                    ui.end_row();

                    ui.label("Radii of Gyration:");
                    ui.label(format!(
                        "[{:.1}, {:.1}, {:.1}] mm",
                        mp.radius_of_gyration.x * 1000.0,
                        mp.radius_of_gyration.y * 1000.0,
                        mp.radius_of_gyration.z * 1000.0
                    ));
                    ui.end_row();
                });
        }
    });

    ui.add_space(6.0);

    // SECTION 3: Assembly Kinematic Mobility Analysis (Grübler-Kutzbach)
    ui.group(|ui| {
        ui.label(egui::RichText::new("3. Kinematic Mobility Analysis").strong());
        ui.label(
            egui::RichText::new("Spatial Grübler-Kutzbach criterion: M = 6(N - Ng) - sum(6 - fi)")
                .small()
                .weak(),
        );

        if ui.button("Analyze Assembly Mobility").clicked() {
            let solver = geo_kernel::AssemblySolver::default();
            let mut cmd = AnalyzeAssemblyMobilityCommand::new(solver);
            if cmd.execute(&mut state.scene).is_ok() {
                audit_state.last_mobility_report = cmd.report;
            }
        }

        if let Some(ref mob) = audit_state.last_mobility_report {
            ui.add_space(4.0);
            let (status_text, is_err) = match mob.classification {
                MobilityClassification::Mechanism { degrees_of_freedom } => (
                    format!("Movable Mechanism ({} DOFs)", degrees_of_freedom),
                    false,
                ),
                MobilityClassification::IsostaticStructure => (
                    "Statically Determinate Structure (0 DOFs)".to_string(),
                    false,
                ),
                MobilityClassification::OverConstrained {
                    redundant_constraints,
                } => (
                    format!("Over-Constrained ({} Redundancies)", redundant_constraints),
                    true,
                ),
            };

            ui.colored_label(
                if is_err {
                    egui::Color32::RED
                } else {
                    egui::Color32::GREEN
                },
                egui::RichText::new(status_text).strong(),
            );

            for diag in &mob.diagnostics {
                ui.label(format!("• {}", diag));
            }
        }
    });

    ui.add_space(6.0);

    // SECTION 4: Geometric Kernel Telemetry Benchmarks
    ui.group(|ui| {
        ui.label(egui::RichText::new("4. Geometric Kernel Benchmark Telemetry").strong());

        if ui.button("Run Telemetry Benchmarks").clicked() {
            let report = run_kernel_benchmarks();
            audit_state.last_benchmark_report = Some(report);
        }

        if let Some(ref bench) = audit_state.last_benchmark_report {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Composite Score:");
                ui.colored_label(
                    egui::Color32::GREEN,
                    egui::RichText::new(format!("{} pts", bench.composite_score)).strong(),
                );
                ui.label(format!("(Total: {:.1} ms)", bench.total_duration_ms));
            });

            ui.add_space(4.0);
            egui::Grid::new("cad_benchmark_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Subsystem").strong());
                    ui.label(egui::RichText::new("Latency").strong());
                    ui.label(egui::RichText::new("Throughput").strong());
                    ui.end_row();

                    for m in &bench.metrics {
                        ui.label(&m.name);
                        ui.label(format!("{:.2} ms", m.duration_us as f32 / 1000.0));
                        ui.label(format!("{:.0} {}", m.throughput, m.throughput_unit));
                        ui.end_row();
                    }
                });
        }
    });

    ui.group(|ui| {
        ui.label(egui::RichText::new("5. 3D Interference & Clash Detection").strong());
        let can_clash = state.selected_node.is_some()
            && state.previous_selected_node.is_some()
            && state.selected_node != state.previous_selected_node;
        if ui
            .add_enabled(
                can_clash,
                egui::Button::new("Check Clash (Active vs Previous)"),
            )
            .on_hover_text("Select two mesh objects to test for geometric intersection.")
            .clicked()
        {
            if let (Some(a), Some(b)) = (state.selected_node, state.previous_selected_node) {
                let mut cmd = DetectClashCommand::new(a, b, 0.001);
                match cmd.execute(&mut state.scene) {
                    Ok(()) => {
                        if let Some(res) = cmd.result {
                            audit_state.status_message = Some(match res.clash_type {
                                geo_kernel::ClashType::Interference {
                                    penetration_depth,
                                    clash_points,
                                    ..
                                } => format!(
                                    "INTERFERENCE: {} clash point(s), depth {:.4}m.",
                                    clash_points.len(),
                                    penetration_depth
                                ),
                                geo_kernel::ClashType::Contact { .. } => {
                                    "CONTACT: Bodies are touching at boundary surfaces.".to_string()
                                }
                                geo_kernel::ClashType::Clearance { min_distance } => format!(
                                    "CLEAR: No clash (minimum clearance {:.4}m).",
                                    min_distance
                                ),
                            });
                        }
                    }
                    Err(e) => {
                        audit_state.status_message = Some(format!("Clash check error: {}", e));
                    }
                }
            }
        }
    });

    ui.data_mut(|d| d.insert_temp(state_id, audit_state));
}
