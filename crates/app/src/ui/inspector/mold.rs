//! Mold & Die Tooling Design Inspector Panel
//!
//! Provides interactive draft angle analysis, parting line silhouette extraction,
//! thermoplastic shrinkage compensation, and automated Core & Cavity mold block generation.

use core_math::Vec3;
use geo_kernel::{
    DraftAnalysisReport, MoldSplitResult, MoldToolingConfig, PartingLineReport,
    PlasticShrinkageMaterial,
};
use graph_engine::{Command, NodeData, NodeId};

use crate::commands::modeling::{
    ExtractPartingLineCommand, RunDraftAnalysisCommand, SplitMoldCoreCavityCommand,
};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Mold & Die Tooling panel
#[derive(Debug, Clone)]
pub struct MoldUiState {
    pub pull_axis: usize, // 0: +Z, 1: -Z, 2: +X, 3: -X, 4: +Y, 5: -Y
    pub min_draft_deg: f32,
    pub zero_draft_tol_deg: f32,
    pub material: PlasticShrinkageMaterial,
    pub custom_shrinkage_pct: f32,
    pub mold_margin_mm: f32,
    pub parting_stroke_mm: f32,
    pub last_draft_report: Option<DraftAnalysisReport>,
    pub last_parting_report: Option<PartingLineReport>,
    pub last_split_result: Option<MoldSplitResult>,
    pub status_message: Option<String>,
}

impl Default for MoldUiState {
    fn default() -> Self {
        Self {
            pull_axis: 0, // +Z
            min_draft_deg: 1.5,
            zero_draft_tol_deg: 0.2,
            material: PlasticShrinkageMaterial::Abs,
            custom_shrinkage_pct: 0.6,
            mold_margin_mm: 40.0,
            parting_stroke_mm: 50.0,
            last_draft_report: None,
            last_parting_report: None,
            last_split_result: None,
            status_message: None,
        }
    }
}

pub fn draw_mold_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Mold & Die Tooling Design");
    ui.label(
        egui::RichText::new("Draft Angle Diagnostics, Parting Lines & Core/Cavity Mold Splitting.")
            .small()
            .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("mold_tooling_ui_state");
    let mut mold_state = ui
        .data_mut(|d| d.get_temp::<MoldUiState>(state_id))
        .unwrap_or_default();

    if mold_state.last_draft_report.is_none() && state.draft_report.is_some() {
        mold_state.last_draft_report = state.draft_report.clone();
    }

    let target_node_id = sel_id.or_else(|| {
        state.scene.nodes.iter().find_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some(id)
            } else {
                None
            }
        })
    });

    if let Some(node_id) = target_node_id {
        let node_name = state
            .scene
            .nodes
            .get(node_id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        ui.label(format!("Molded Part: {}", node_name));
    } else {
        ui.label(
            egui::RichText::new("Select a 3D solid part in the viewport or outliner.").italics(),
        );
    }
    ui.add_space(4.0);

    // SECTION 1: Pull Direction & Draft Parameters
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. Pull Vector & Draft Criteria").strong());

        ui.horizontal(|ui| {
            ui.label("Draw Direction:");
            egui::ComboBox::from_id_salt("mold_pull_axis_combo")
                .selected_text(match mold_state.pull_axis {
                    0 => "+Z (Top Draw)",
                    1 => "-Z (Bottom Draw)",
                    2 => "+X (Right Draw)",
                    3 => "-X (Left Draw)",
                    4 => "+Y (Front Draw)",
                    5 => "-Y (Rear Draw)",
                    _ => "+Z",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut mold_state.pull_axis, 0, "+Z (Top Draw)");
                    ui.selectable_value(&mut mold_state.pull_axis, 1, "-Z (Bottom Draw)");
                    ui.selectable_value(&mut mold_state.pull_axis, 2, "+X (Right Draw)");
                    ui.selectable_value(&mut mold_state.pull_axis, 3, "-X (Left Draw)");
                    ui.selectable_value(&mut mold_state.pull_axis, 4, "+Y (Front Draw)");
                    ui.selectable_value(&mut mold_state.pull_axis, 5, "-Y (Rear Draw)");
                });
        });

        ui.horizontal(|ui| {
            ui.label("Min Draft Angle:");
            ui.add(egui::Slider::new(&mut mold_state.min_draft_deg, 0.5..=5.0).suffix("°"));
        });

        let pull_dir = match mold_state.pull_axis {
            0 => Vec3::Z,
            1 => -Vec3::Z,
            2 => Vec3::X,
            3 => -Vec3::X,
            4 => Vec3::Y,
            5 => -Vec3::Y,
            _ => Vec3::Z,
        };

        if let Some(node_id) = target_node_id {
            if ui.button("Run Draft Angle Diagnostics").clicked() {
                let config = MoldToolingConfig {
                    pull_direction: pull_dir,
                    min_draft_angle_deg: mold_state.min_draft_deg,
                    zero_draft_tolerance_deg: mold_state.zero_draft_tol_deg,
                    material: mold_state.material,
                    mold_base_margin_mm: mold_state.mold_margin_mm,
                    parting_stroke_offset_mm: mold_state.parting_stroke_mm,
                };
                let mut cmd = RunDraftAnalysisCommand::new(node_id, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    mold_state.last_draft_report = cmd.report.clone();
                    state.draft_report = cmd.report;
                    state.draft_node_id = Some(node_id);
                    state.show_draft_heatmap = true;
                    mold_state.status_message = Some("Draft angle analysis completed.".into());
                }
            }
        }

        if state.draft_report.is_some() {
            ui.horizontal(|ui| {
                ui.checkbox(&mut state.show_draft_heatmap, "Viewport Draft Heatmap");
                if ui.button("Clear Heatmap").clicked() {
                    state.draft_report = None;
                    state.show_draft_heatmap = false;
                    state.draft_node_id = None;
                    mold_state.last_draft_report = None;
                }
            });
        }

        // Display Diagnostics
        if let Some(ref rep) = mold_state.last_draft_report {
            ui.add_space(4.0);
            let (bg_color, text_color, title) = if rep.is_direct_demoldable {
                (
                    egui::Color32::from_rgb(20, 80, 40),
                    egui::Color32::GREEN,
                    "100% DIRECTLY DEMOLDABLE (2-Plate Tool)",
                )
            } else {
                (
                    egui::Color32::from_rgb(90, 20, 20),
                    egui::Color32::RED,
                    "UNDERCUT DETECTED (Side Sliders Required)",
                )
            };

            egui::Frame::none()
                .fill(bg_color)
                .rounding(4.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.colored_label(text_color, egui::RichText::new(title).strong());
                });

            ui.add_space(4.0);
            egui::Grid::new("draft_stats_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Positive Draft:");
                    ui.colored_label(
                        egui::Color32::GREEN,
                        format!(
                            "{:.1}% ({:.1} cm²)",
                            rep.positive_draft_pct,
                            rep.positive_draft_area_m2 * 1e4
                        ),
                    );
                    ui.end_row();

                    ui.label("Zero Draft Warning:");
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        format!(
                            "{:.1}% ({:.1} cm²)",
                            rep.zero_draft_pct,
                            rep.zero_draft_area_m2 * 1e4
                        ),
                    );
                    ui.end_row();

                    ui.label("Undercut Negative:");
                    ui.colored_label(
                        egui::Color32::RED,
                        format!(
                            "{:.1}% ({:.1} cm²)",
                            rep.undercut_pct,
                            rep.undercut_area_m2 * 1e4
                        ),
                    );
                    ui.end_row();
                });
        }
    });

    ui.add_space(6.0);

    // SECTION 2: Parting Line Silhouette Extraction
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Parting Line Silhouette").strong());

        let pull_dir = match mold_state.pull_axis {
            0 => Vec3::Z,
            1 => -Vec3::Z,
            2 => Vec3::X,
            3 => -Vec3::X,
            4 => Vec3::Y,
            5 => -Vec3::Y,
            _ => Vec3::Z,
        };

        if let Some(node_id) = target_node_id {
            if ui.button("Extract Parting Line Silhouette").clicked() {
                let config = MoldToolingConfig {
                    pull_direction: pull_dir,
                    min_draft_angle_deg: mold_state.min_draft_deg,
                    zero_draft_tolerance_deg: mold_state.zero_draft_tol_deg,
                    material: mold_state.material,
                    mold_base_margin_mm: mold_state.mold_margin_mm,
                    parting_stroke_offset_mm: mold_state.parting_stroke_mm,
                };
                let mut cmd = ExtractPartingLineCommand::new(node_id, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    mold_state.last_parting_report = cmd.report;
                }
            }
        }

        if let Some(ref pl) = mold_state.last_parting_report {
            ui.add_space(4.0);
            ui.label(format!("Silhouette Edges: {}", pl.total_silhouette_edges));
            ui.label(format!(
                "Closed Parting Loops: {}",
                pl.loops.iter().filter(|l| l.is_closed).count()
            ));
            ui.label(format!(
                "Total Perimeter: {:.1} mm",
                pl.total_perimeter_length * 1000.0
            ));
        }
    });

    ui.add_space(6.0);

    // SECTION 3: Core & Cavity Mold Block Generation
    ui.group(|ui| {
        ui.label(egui::RichText::new("3. Core & Cavity Mold Block Splitter").strong());

        ui.horizontal(|ui| {
            ui.label("Material Shrinkage:");
            egui::ComboBox::from_id_salt("mold_material_combo")
                .selected_text(mold_state.material.display_name())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Abs,
                        "ABS (0.6% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Polypropylene,
                        "Polypropylene PP (1.8% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Polycarbonate,
                        "Polycarbonate PC (0.7% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Nylon66,
                        "Nylon 66 PA66 (1.5% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Hdpe,
                        "High-Density Polyethylene HDPE (2.0% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::PomAcetal,
                        "Acetal POM (2.0% shrinkage)",
                    );
                    ui.selectable_value(
                        &mut mold_state.material,
                        PlasticShrinkageMaterial::Custom(mold_state.custom_shrinkage_pct),
                        "Custom Shrinkage Rate",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Mold Margin:");
            ui.add(egui::Slider::new(&mut mold_state.mold_margin_mm, 10.0..=100.0).suffix(" mm"));
        });

        ui.horizontal(|ui| {
            ui.label("Ejection Parting Stroke:");
            ui.add(egui::Slider::new(&mut mold_state.parting_stroke_mm, 0.0..=150.0).suffix(" mm"));
        });

        let pull_dir = match mold_state.pull_axis {
            0 => Vec3::Z,
            1 => -Vec3::Z,
            2 => Vec3::X,
            3 => -Vec3::X,
            4 => Vec3::Y,
            5 => -Vec3::Y,
            _ => Vec3::Z,
        };

        if let Some(node_id) = target_node_id {
            if ui.button("Generate Core & Cavity Mold Plates").clicked() {
                let config = MoldToolingConfig {
                    pull_direction: pull_dir,
                    min_draft_angle_deg: mold_state.min_draft_deg,
                    zero_draft_tolerance_deg: mold_state.zero_draft_tol_deg,
                    material: mold_state.material,
                    mold_base_margin_mm: mold_state.mold_margin_mm,
                    parting_stroke_offset_mm: mold_state.parting_stroke_mm,
                };
                let mut cmd = SplitMoldCoreCavityCommand::new(node_id, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    mold_state.last_split_result = cmd.result;
                    mold_state.status_message =
                        Some("Core and Cavity mold plates generated in scene graph.".into());
                }
            }
        }

        if let Some(ref split) = mold_state.last_split_result {
            ui.add_space(4.0);
            ui.colored_label(egui::Color32::GREEN, "Tooling Plates Spawned into Scene");
            ui.label(format!(
                "Thermal Shrinkage Factor: {:.4} (+{:.2}%)",
                split.shrinkage_scale,
                (split.shrinkage_scale - 1.0) * 100.0
            ));
            ui.label(format!(
                "Mold Base Dimensions: {:.0} x {:.0} x {:.0} mm",
                split.mold_base_dimensions_mm.x,
                split.mold_base_dimensions_mm.y,
                split.mold_base_dimensions_mm.z
            ));
        }
    });

    ui.data_mut(|d| d.insert_temp(state_id, mold_state));
}
