//! GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry Inspector Panel
//!
//! Provides telemetry, culling controls (frustum + normal cone),
//! Nanite-style false-color cluster visualization, and partitioning operators.

use geo_kernel::MeshletConfig;
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::meshlet::PartitionMeshletsCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Meshlet Inspector panel
#[derive(Debug, Clone)]
pub struct MeshletUiState {
    pub max_vertices: usize,
    pub max_triangles: usize,
    pub status_message: Option<String>,
}

impl Default for MeshletUiState {
    fn default() -> Self {
        Self {
            max_vertices: 64,
            max_triangles: 128,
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
        egui::RichText::new("Nanite-style virtualized geometry with bounding sphere and normal cone culling.")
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
        ui.label(egui::RichText::new("Cluster Culling Telemetry").strong());

        let tel = state.meshlet_telemetry;
        if tel.total_clusters > 0 {
            ui.label(format!("Total Clusters: {}", tel.total_clusters));
            ui.label(format!("Visible Clusters: {}", tel.visible_clusters));
            ui.label(format!("Frustum Culled: {}", tel.frustum_culled));
            ui.label(format!("Normal Cone Culled: {}", tel.cone_culled));
            ui.label(format!("Culling Efficiency: {:.1}%", tel.culling_rate));
        } else {
            ui.colored_label(
                egui::Color32::from_rgb(180, 180, 180),
                "No active meshlet clusters rendered in frame.",
            );
        }
    });

    ui.add_space(8.0);

    // 2. Culling & Shading Controls
    ui.group(|ui| {
        ui.label(egui::RichText::new("Pipeline & Culling Passes").strong());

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
        ui.checkbox(
            &mut state.meshlet_visualize_clusters,
            "Nanite False-Color Cluster Display",
        );
    });

    ui.add_space(8.0);

    // 3. Partitioning Operators
    ui.group(|ui| {
        ui.label(egui::RichText::new("Cluster Partitioning").strong());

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
            .add_enabled(has_mesh, egui::Button::new("Partition Active Mesh into Meshlets"))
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
                        Some(format!("Partitioned into {count} bounded meshlet clusters"));
                }
            }
        }

        if !state.meshlet_cache.is_empty() {
            ui.add_space(4.0);
            if ui.button("Clear Meshlet Cache").clicked() {
                state.meshlet_cache.clear();
                state.enable_meshlet_pipeline = false;
                state.meshlet_telemetry = Default::default();
                m_state.status_message = Some("Cleared meshlet cluster cache".to_string());
            }
        }
    });

    if let Some(msg) = &m_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(100, 200, 100), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, m_state));
}
