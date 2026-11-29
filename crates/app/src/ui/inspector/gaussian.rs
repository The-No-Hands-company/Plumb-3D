//! 3D Gaussian Radiance Splatting Inspector Panel
//!
//! Provides telemetry, scale/opacity tuning, PLY import/export,
//! and mesh-to-splat radiance synthesis controls.

use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::gaussian::{
    ClearGaussianCloudCommand, SynthesizeGaussianFromMeshCommand,
};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Gaussian Splat inspector panel
#[derive(Debug, Clone)]
pub struct GaussianUiState {
    pub synthesis_radius: f32,
    pub status_message: Option<String>,
}

impl Default for GaussianUiState {
    fn default() -> Self {
        Self {
            synthesis_radius: 0.05,
            status_message: None,
        }
    }
}

/// Renders the 3D Gaussian Radiance Splatting Inspector panel
pub fn draw_gaussian_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("3D Gaussian Splatting");
    ui.label(
        egui::RichText::new("Real-time viewport radiance field rasterizer with depth occlusion.")
            .small()
            .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("gaussian_ui_state");
    let mut g_state = ui
        .data_mut(|d| d.get_temp::<GaussianUiState>(state_id))
        .unwrap_or_default();

    // 1. Splat Cloud Telemetry
    ui.group(|ui| {
        ui.label(egui::RichText::new("Radiance Cloud Telemetry").strong());
        if let Some(cloud) = &state.active_gaussian_cloud {
            let count = cloud.splat_count;
            let vram_kb = (count as f32 * 64.0) / 1024.0;
            ui.label(format!("Active Splats: {count}"));
            if vram_kb > 1024.0 {
                ui.label(format!("VRAM Footprint: {:.2} MB", vram_kb / 1024.0));
            } else {
                ui.label(format!("VRAM Footprint: {:.1} KB", vram_kb));
            }

            let aabb = cloud.cloud.compute_aabb();
            let extents = aabb.max - aabb.min;
            ui.label(format!(
                "Bounds: {:.2} x {:.2} x {:.2}",
                extents.x, extents.y, extents.z
            ));
        } else {
            ui.colored_label(
                egui::Color32::from_rgb(180, 180, 180),
                "No active 3D Gaussian cloud loaded.",
            );
        }
    });

    ui.add_space(8.0);

    // 2. Viewport Rasterization Parameters
    ui.group(|ui| {
        ui.label(egui::RichText::new("Viewport Rasterization").strong());

        ui.checkbox(&mut state.show_gaussian_splats, "Render Splats in Viewport");

        ui.horizontal(|ui| {
            ui.label("Splat Scale:");
            ui.add(
                egui::DragValue::new(&mut state.gaussian_splat_scale)
                    .range(0.01..=5.0)
                    .speed(0.02),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Opacity Scale:");
            ui.add(
                egui::DragValue::new(&mut state.gaussian_opacity_scale)
                    .range(0.01..=2.0)
                    .speed(0.02),
            );
        });

        ui.checkbox(
            &mut state.gaussian_depth_sort,
            "Dynamic Back-to-Front Depth Sort",
        );
    });

    ui.add_space(8.0);

    // 3. Mesh Synthesis & Actions
    ui.group(|ui| {
        ui.label(egui::RichText::new("Radiance Cloud Operators").strong());

        let has_mesh = sel_id.is_some_and(|id| {
            state
                .scene
                .nodes
                .get(id)
                .is_some_and(|n| matches!(n.data, NodeData::Mesh { .. }))
        });

        ui.horizontal(|ui| {
            ui.label("Splat Radius:");
            ui.add(
                egui::DragValue::new(&mut g_state.synthesis_radius)
                    .range(0.001..=1.0)
                    .speed(0.005),
            );
        });

        if ui
            .add_enabled(has_mesh, egui::Button::new("Synthesize from Active Mesh"))
            .clicked()
        {
            if let Some(target) = sel_id {
                let mut cmd = SynthesizeGaussianFromMeshCommand::new(
                    target,
                    g_state.synthesis_radius,
                );
                if let Err(e) = cmd.execute(state) {
                    g_state.status_message = Some(format!("Error: {e}"));
                } else {
                    g_state.status_message = Some("Synthesized Gaussian cloud from mesh".to_string());
                }
            }
        }

        if state.active_gaussian_cloud.is_some() {
            ui.horizontal(|ui| {
                if ui.button("Clear Cloud").clicked() {
                    let mut cmd = ClearGaussianCloudCommand::new();
                    if let Err(e) = cmd.execute(state) {
                        g_state.status_message = Some(format!("Error: {e}"));
                    } else {
                        g_state.status_message = Some("Cleared active Gaussian cloud".to_string());
                    }
                }
            });
        }
    });

    if let Some(msg) = &g_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(100, 200, 100), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, g_state));
}
