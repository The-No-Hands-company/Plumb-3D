//! Discrete Differential Geometry & Keenan Crane Geodesic Heat Inspector Panel

use geo_kernel::{CotangentWeights, GeodesicHeatSolver, HarmonicFieldSolver};
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::differential::{GeodesicHeatCommand, MeanCurvatureSmoothCommand};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Differential Geometry inspector panel
#[derive(Debug, Clone)]
pub struct DifferentialUiState {
    pub time_step_multiplier: f32,
    pub isoline_spacing: f32,
    pub smooth_iterations: usize,
    pub smooth_lambda: f32,
    pub preserve_volume: bool,
    pub last_min_dist: f32,
    pub last_max_dist: f32,
    pub last_isoline_count: usize,
    pub status_message: Option<String>,
}

impl Default for DifferentialUiState {
    fn default() -> Self {
        Self {
            time_step_multiplier: 1.0,
            isoline_spacing: 0.2,
            smooth_iterations: 3,
            smooth_lambda: 0.05,
            preserve_volume: true,
            last_min_dist: 0.0,
            last_max_dist: 0.0,
            last_isoline_count: 0,
            status_message: None,
        }
    }
}

/// Renders the Discrete Differential Geometry & Geodesic Heat inspector panel
pub fn draw_differential_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Differential Geometry & Geodesic Heat");
    ui.label(
        egui::RichText::new("Keenan Crane (2013) Heat Method for surface geodesics, Cotangent-Laplacian & Curvature Flow.")
            .small()
            .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("differential_ui_state");
    let mut d_state = ui
        .data_mut(|d| d.get_temp::<DifferentialUiState>(state_id))
        .unwrap_or_default();

    let active_node = sel_id.and_then(|id| state.scene.nodes.get(id));
    let has_mesh = active_node
        .map(|n| matches!(&n.data, NodeData::Mesh { .. }))
        .unwrap_or(false);

    if !has_mesh {
        ui.label(
            egui::RichText::new("Select a polygonal mesh node to apply differential operators.")
                .italics(),
        );
        return;
    }

    let Some(node_id) = sel_id else {
        return;
    };

    // 1. Geodesic Heat Method Group
    ui.group(|ui| {
        ui.label(egui::RichText::new("Keenan Crane Geodesic Heat Method").strong());
        ui.label(
            egui::RichText::new("Solves heat diffusion (M - t*L)u = δ and Poisson -Lφ = div(X) for true curved-surface distances.")
                .small()
                .weak(),
        );
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label("Time Step Factor t:");
            ui.add(egui::Slider::new(&mut d_state.time_step_multiplier, 0.1..=5.0).text("x h^2"));
        });

        ui.horizontal(|ui| {
            ui.label("Isoline Spacing:");
            ui.add(egui::Slider::new(&mut d_state.isoline_spacing, 0.01..=2.0).text("units"));
        });

        if ui.button("Compute Geodesic Distances").clicked() {
            let mut cmd = GeodesicHeatCommand::new(node_id, Vec::new(), d_state.time_step_multiplier);
            match cmd.execute(state) {
                Ok(_) => {
                    if let Some(NodeData::Mesh { base_mesh, .. }) = state.scene.nodes.get(node_id).map(|n| &n.data) {
                        if let Ok(weights) = CotangentWeights::build(base_mesh) {
                            let sources = if let Some(vk) = base_mesh.vertices.keys().next() {
                                vec![vk]
                            } else {
                                Vec::new()
                            };
                            if let Ok(res) = GeodesicHeatSolver::compute_distances(base_mesh, &sources, d_state.time_step_multiplier) {
                                d_state.last_min_dist = res.min_distance;
                                d_state.last_max_dist = res.max_distance;
                                let lines = res.extract_isolines(base_mesh, &weights, d_state.isoline_spacing);
                                d_state.last_isoline_count = lines.len();
                            }
                        }
                    }
                    d_state.status_message = Some("Computed geodesic distances and applied heatmap!".to_string());
                }
                Err(err) => {
                    d_state.status_message = Some(format!("Geodesic error: {}", err));
                }
            }
        }

        if d_state.last_max_dist > 0.0 {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("Min Dist: {:.4}", d_state.last_min_dist));
                ui.separator();
                ui.label(format!("Max Dist: {:.4}", d_state.last_max_dist));
                ui.separator();
                ui.label(format!("Isolines: {}", d_state.last_isoline_count));
            });
        }
    });

    ui.add_space(6.0);

    // 2. Mean Curvature Flow Surface Smoothing
    ui.group(|ui| {
        ui.label(egui::RichText::new("Mean Curvature Flow Smoothing").strong());
        ui.label(
            egui::RichText::new(
                "Attenuates surface noise via discrete Laplace-Beltrami mean curvature normals.",
            )
            .small()
            .weak(),
        );
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label("Iterations:");
            ui.add(egui::Slider::new(&mut d_state.smooth_iterations, 1..=15));
        });

        ui.horizontal(|ui| {
            ui.label("Step Lambda λ:");
            ui.add(egui::Slider::new(&mut d_state.smooth_lambda, 0.005..=0.2).logarithmic(true));
        });

        ui.checkbox(&mut d_state.preserve_volume, "Preserve Volume & Centroid");

        if ui.button("Apply Mean Curvature Smoothing").clicked() {
            let mut cmd = MeanCurvatureSmoothCommand::new(
                node_id,
                d_state.smooth_iterations,
                d_state.smooth_lambda,
                d_state.preserve_volume,
            );
            match cmd.execute(state) {
                Ok(_) => {
                    d_state.status_message =
                        Some("Applied Mean Curvature Flow smoothing!".to_string());
                }
                Err(err) => {
                    d_state.status_message = Some(format!("Smoothing error: {}", err));
                }
            }
        }
    });

    ui.add_space(6.0);

    // 3. Harmonic Scalar Field Solve
    ui.group(|ui| {
        ui.label(egui::RichText::new("Harmonic Field Parameterization").strong());
        ui.label(
            egui::RichText::new("Solves Δφ = 0 between extreme boundary poles (min/max Y).")
                .small()
                .weak(),
        );
        ui.add_space(4.0);

        if ui
            .button("Solve Harmonic Field (Pole A -> Pole B)")
            .clicked()
        {
            if let Some(NodeData::Mesh { base_mesh, .. }) =
                state.scene.nodes.get_mut(node_id).map(|n| &mut n.data)
            {
                if let Ok(weights) = CotangentWeights::build(base_mesh) {
                    let mut pole_a = weights.idx_to_key[0];
                    let mut pole_b = weights.idx_to_key[0];
                    let mut max_y = f32::NEG_INFINITY;
                    let mut min_y = f32::INFINITY;

                    for &vk in &weights.idx_to_key {
                        let p = base_mesh.vertices[vk].position;
                        if p.y > max_y {
                            max_y = p.y;
                            pole_a = vk;
                        }
                        if p.y < min_y {
                            min_y = p.y;
                            pole_b = vk;
                        }
                    }

                    match HarmonicFieldSolver::solve(base_mesh, &[pole_a], &[pole_b]) {
                        Ok(field) => {
                            for (vk, val) in field {
                                if let Some(v) = base_mesh.vertices.get_mut(vk) {
                                    v.color = geo_kernel::Mesh::weight_to_heatmap_rgb(val);
                                }
                            }
                            base_mesh.update_normals();
                            d_state.status_message =
                                Some("Harmonic scalar field computed and visualized!".to_string());
                        }
                        Err(err) => {
                            d_state.status_message = Some(format!("Harmonic solve error: {}", err));
                        }
                    }
                }
            }
        }
    });

    if let Some(msg) = &d_state.status_message {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(msg).color(egui::Color32::from_rgb(100, 220, 140)));
    }

    ui.data_mut(|d| d.insert_temp(state_id, d_state));
}
