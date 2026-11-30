//! Command palette items for Discrete Differential Geometry & Geodesic Heat

use super::items::{PaletteAction, PaletteItem};

pub static DIFFERENTIAL_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Differential: Open Differential Geometry & Geodesic Inspector",
        category: "Modeling",
        shortcut: "Alt+D G",
        keywords: &[
            "differential",
            "ddg",
            "geodesic",
            "heat",
            "laplacian",
            "curvature",
            "harmonic",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Differential;
            state.show_inspector = true;
            state.set_status_message("Opened Differential Geometry Inspector");
        }),
    },
    PaletteItem {
        name: "Differential: Compute Geodesic Distance from Active Selection",
        category: "Modeling",
        shortcut: "Shift+Alt+D",
        keywords: &["geodesic", "distance", "heat", "crane", "metric", "surface"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::differential::GeodesicHeatCommand::new(
                    target,
                    Vec::new(),
                    1.0,
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Geodesic solve failed: {e}"));
                } else {
                    state.set_status_message("Computed Geodesic Heat Distances");
                }
            } else {
                state.set_status_message("Select a mesh node to compute geodesic distances");
            }
        }),
    },
    PaletteItem {
        name: "Differential: Apply Mean Curvature Flow Smoothing",
        category: "Modeling",
        shortcut: "",
        keywords: &[
            "smooth",
            "curvature",
            "flow",
            "laplacian",
            "laplace",
            "beltrami",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd =
                    crate::commands::modeling::differential::MeanCurvatureSmoothCommand::new(
                        target, 3, 0.05, true,
                    );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Curvature smoothing failed: {e}"));
                } else {
                    state.set_status_message("Applied Mean Curvature Flow Smoothing");
                }
            } else {
                state.set_status_message("Select a mesh node to apply curvature smoothing");
            }
        }),
    },
];
