//! 3D Voronoi Solid Fracture & Volumetric Polyhedral Cell Inspector Panel

use geo_kernel::{SeedDistribution, VoronoiFractureConfig};
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::fracture::VoronoiFractureCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the 3D Voronoi Solid Fracture panel
#[derive(Debug, Clone)]
pub struct FractureUiState {
    pub cell_count: usize,
    pub distribution: SeedDistribution,
    pub explosion_distance: f32,
    pub random_seed: u64,
    pub status_message: Option<String>,
}

impl Default for FractureUiState {
    fn default() -> Self {
        Self {
            cell_count: 8,
            distribution: SeedDistribution::PoissonDisk,
            explosion_distance: 0.2,
            random_seed: 42,
            status_message: None,
        }
    }
}

/// Renders the 3D Voronoi Solid Fracture panel
pub fn draw_fracture_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("3D Voronoi Solid Fracture");
    ui.label(
        egui::RichText::new(
            "Half-Face / OpenVolumeMesh volumetric polyhedra with explosive shard separation.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("fracture_ui_state");
    let mut f_state = ui
        .data_mut(|d| d.get_temp::<FractureUiState>(state_id))
        .unwrap_or_default();

    let has_mesh = sel_id.is_some_and(|id| {
        state
            .scene
            .nodes
            .get(id)
            .is_some_and(|n| matches!(n.data, NodeData::Mesh { .. }))
    });

    // 1. Fracture Configuration Group
    ui.group(|ui| {
        ui.label(egui::RichText::new("Fracture Parameters").strong());

        ui.horizontal(|ui| {
            ui.label("Shard Count:");
            ui.add(egui::Slider::new(&mut f_state.cell_count, 2..=32));
        });

        ui.horizontal(|ui| {
            ui.label("Seed Distribution:");
            ui.selectable_value(
                &mut f_state.distribution,
                SeedDistribution::PoissonDisk,
                "Poisson",
            );
            ui.selectable_value(
                &mut f_state.distribution,
                SeedDistribution::Uniform,
                "Uniform",
            );
            ui.selectable_value(
                &mut f_state.distribution,
                SeedDistribution::ImpactCenter,
                "Impact",
            );
        });

        ui.horizontal(|ui| {
            ui.label("Explosion Distance:");
            ui.add(egui::Slider::new(
                &mut f_state.explosion_distance,
                0.0..=2.0,
            ));
        });

        ui.horizontal(|ui| {
            ui.label("Random Seed:");
            ui.add(egui::DragValue::new(&mut f_state.random_seed));
            if ui.button("Randomize").clicked() {
                f_state.random_seed = f_state.random_seed.wrapping_add(1337);
            }
        });
    });

    ui.add_space(8.0);

    // 2. Action Operators
    ui.group(|ui| {
        ui.label(egui::RichText::new("Volumetric Actions").strong());

        if ui
            .add_enabled(has_mesh, egui::Button::new("Fracture Active Solid Mesh"))
            .clicked()
        {
            if let Some(target) = sel_id {
                let config = VoronoiFractureConfig {
                    cell_count: f_state.cell_count,
                    distribution: f_state.distribution,
                    random_seed: f_state.random_seed,
                    explosion_distance: f_state.explosion_distance,
                };

                let mut cmd = VoronoiFractureCommand::new(target, config);
                if let Err(e) = cmd.execute(state) {
                    f_state.status_message = Some(format!("Fracture failed: {e}"));
                } else {
                    f_state.status_message = Some(format!(
                        "Successfully fractured solid into {} polyhedral chunks",
                        f_state.cell_count
                    ));
                }
            }
        }
    });

    if let Some(msg) = &f_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(100, 200, 100), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, f_state));
}
