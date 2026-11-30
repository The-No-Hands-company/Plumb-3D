//! GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry Inspector Panel
//!
//! Provides telemetry, culling controls (frustum + normal cone),
//! Nanite-style false-color cluster visualization, hierarchical DAG continuous LOD,
//! and partitioning operators.

use geo_kernel::MeshletConfig;
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::meshlet::PartitionMeshletsCommand;
use crate::commands::modeling::meshlet_dag::BuildMeshletDagCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Meshlet Inspector panel
#[derive(Debug, Clone)]
pub struct MeshletUiState {
    pub max_vertices: usize,
    pub max_triangles: usize,
    pub max_dag_levels: usize,
    pub target_error_px: f32,
    pub status_message: Option<String>,
}

impl Default for MeshletUiState {
    fn default() -> Self {
        Self {
            max_vertices: 64,
            max_triangles: 128,
            max_dag_levels: 5,
            target_error_px: 1.0,
            status_message: None,
        }
    }
}

/// Renders the Meshlet Cluster Inspector panel
pub fn draw_meshlet_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("GPU Meshlet Cluster Pipeline");
    ui.label(
        egui::RichText::new(
            "Nanite-style virtualized geometry with hierarchical DAG continuous LOD.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("meshlet_ui_state");
    let mut m_state = ui
        .data_mut(|d| d.get_temp::<MeshletUiState>(state_id))
        .unwrap_or_default();

    // 1. Telemetry Group
    ui.group(|ui| {
        ui.label(egui::RichText::new("Virtualized Geometry Telemetry").strong());

        let tel = state.meshlet_telemetry;
        if tel.total_clusters > 0 {
            ui.label(format!(
                "Active Clusters: {} / {}",
                tel.visible_clusters, tel.total_clusters
            ));
            ui.label(format!("Frustum Culled: {}", tel.frustum_culled));
            ui.label(format!("Normal Cone Culled: {}", tel.cone_culled));
            ui.label(format!("Culling Efficiency: {:.1}%", tel.culling_rate));

            if tel.base_triangles > 0 {
                ui.separator();
                ui.label(format!(
                    "Active Triangles: {} / {}",
                    tel.active_triangles, tel.base_triangles
                ));
                ui.label(format!(
                    "LOD Triangle Reduction: {:.1}%",
                    tel.triangle_reduction_rate
                ));
                ui.label(format!("Active DAG Levels: {}", tel.active_dag_levels));
            }
        } else {
            ui.colored_label(
                egui::Color32::from_rgb(180, 180, 180),
                "No active meshlet clusters rendered in frame.",
            );
        }
    });

    ui.add_space(8.0);

    // 2. Culling & Color Mode Controls
    ui.group(|ui| {
        ui.label(egui::RichText::new("Pipeline & Display Modes").strong());

        ui.checkbox(
            &mut state.enable_meshlet_pipeline,
            "Enable Meshlet Rasterizer",
        );
        ui.checkbox(
            &mut state.meshlet_frustum_culling,
            "Bounding Sphere Frustum Culling",
        );
        ui.checkbox(
            &mut state.meshlet_cone_culling,
            "Cluster Normal Cone Backface Culling",
        );

        ui.add_space(4.0);
        ui.label("Shading & Debug Coloring:");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut state.meshlet_color_mode, 0, "Shaded");
            ui.selectable_value(&mut state.meshlet_color_mode, 1, "Cluster ID");
            ui.selectable_value(&mut state.meshlet_color_mode, 2, "LOD Level");
        });
    });

    ui.add_space(8.0);

    // 3. Hierarchical DAG Continuous LOD Operators
    ui.group(|ui| {
        ui.label(egui::RichText::new("Hierarchical Meshlet DAG (Nanite LOD)").strong());

        let has_mesh = sel_id.is_some_and(|id| {
            state
                .scene
                .nodes
                .get(id)
                .is_some_and(|n| matches!(n.data, NodeData::Mesh { .. }))
        });

        ui.horizontal(|ui| {
            ui.label("Max DAG Levels:");
            ui.add(egui::Slider::new(&mut m_state.max_dag_levels, 2..=8));
        });

        ui.horizontal(|ui| {
            ui.label("Screen Error Tolerance (px):");
            if ui
                .add(egui::Slider::new(
                    &mut state.meshlet_target_error_px,
                    0.2..=5.0,
                ))
                .changed()
            {
                m_state.target_error_px = state.meshlet_target_error_px;
            }
        });

        if ui
            .add_enabled(
                has_mesh,
                egui::Button::new("Build Hierarchical Meshlet DAG"),
            )
            .clicked()
        {
            if let Some(target) = sel_id {
                let mut cmd = BuildMeshletDagCommand::new(
                    target,
                    m_state.max_dag_levels,
                    state.meshlet_target_error_px,
                );
                if let Err(e) = cmd.execute(state) {
                    m_state.status_message = Some(format!("Error: {e}"));
                } else {
                    let levels = state
                        .meshlet_dag_cache
                        .get(&target)
                        .map(|d| d.level_count())
                        .unwrap_or(0);
                    let nodes = state
                        .meshlet_dag_cache
                        .get(&target)
                        .map(|d| d.total_nodes())
                        .unwrap_or(0);
                    m_state.status_message = Some(format!(
                        "Built DAG with {levels} levels and {nodes} total clusters"
                    ));
                }
            }
        }
    });

    ui.add_space(8.0);

    // 4. Flat Leaf Partitioning Operator
    ui.group(|ui| {
        ui.label(egui::RichText::new("Base Cluster Partitioning").strong());

        let has_mesh = sel_id.is_some_and(|id| {
            state
                .scene
                .nodes
                .get(id)
                .is_some_and(|n| matches!(n.data, NodeData::Mesh { .. }))
        });

        ui.horizontal(|ui| {
            ui.label("Max Vertices:");
            ui.add(egui::Slider::new(&mut m_state.max_vertices, 16..=128));
        });

        ui.horizontal(|ui| {
            ui.label("Max Triangles:");
            ui.add(egui::Slider::new(&mut m_state.max_triangles, 32..=256));
        });

        if ui
            .add_enabled(
                has_mesh,
                egui::Button::new("Partition Active Mesh (Leaf Only)"),
            )
            .clicked()
        {
            if let Some(target) = sel_id {
                let config = MeshletConfig {
                    max_vertices: m_state.max_vertices,
                    max_triangles: m_state.max_triangles,
                };
                let mut cmd = PartitionMeshletsCommand::new(target, config);
                if let Err(e) = cmd.execute(state) {
                    m_state.status_message = Some(format!("Error: {e}"));
                } else {
                    let count = state
                        .meshlet_cache
                        .get(&target)
                        .map(|m| m.descriptors.len())
                        .unwrap_or(0);
                    m_state.status_message =
                        Some(format!("Partitioned into {count} leaf clusters"));
                }
            }
        }

        if !state.meshlet_cache.is_empty() || !state.meshlet_dag_cache.is_empty() {
            ui.add_space(4.0);
            if ui.button("Clear Meshlet & DAG Cache").clicked() {
                state.meshlet_cache.clear();
                state.meshlet_dag_cache.clear();
                state.enable_meshlet_pipeline = false;
                state.meshlet_telemetry = Default::default();
                m_state.status_message = Some("Cleared meshlet and DAG cluster cache".to_string());
            }
        }
    });

    if let Some(msg) = &m_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(100, 200, 100), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, m_state));
}
