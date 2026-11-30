//! Command palette items for 3D Voronoi Solid Fracture & Volumetric Polyhedral Mesh

use super::items::{PaletteAction, PaletteItem};

pub static FRACTURE_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Fracture: Open Voronoi Fracture Inspector",
        category: "Modeling",
        shortcut: "Alt+F R",
        keywords: &[
            "fracture",
            "voronoi",
            "polyhedral",
            "half-face",
            "shatter",
            "shard",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Fracture;
            state.show_inspector = true;
            state.set_status_message("Opened 3D Voronoi Fracture Inspector");
        }),
    },
    PaletteItem {
        name: "Fracture: 3D Voronoi Solid Fracture (Active Mesh)",
        category: "Modeling",
        shortcut: "Shift+Alt+F",
        keywords: &["fracture", "voronoi", "shatter", "explode", "polyhedra"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let config = geo_kernel::VoronoiFractureConfig {
                    cell_count: 8,
                    distribution: geo_kernel::SeedDistribution::PoissonDisk,
                    random_seed: 42,
                    explosion_distance: 0.2,
                };
                let mut cmd = crate::commands::modeling::fracture::VoronoiFractureCommand::new(
                    target, config,
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Voronoi fracture failed: {e}"));
                } else {
                    state.set_status_message("Fractured solid into 8 Voronoi polyhedral shards");
                }
            } else {
                state.set_status_message("Select a mesh node to fracture");
            }
        }),
    },
];
