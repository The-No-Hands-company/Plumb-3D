//! Command palette items for 3D Gaussian Splatting

use super::items::{PaletteAction, PaletteItem};

pub static GAUSSIAN_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "3D Gaussian Splats: Open Splat Inspector",
        category: "Rendering",
        shortcut: "Alt+G S",
        keywords: &["gaussian", "splat", "radiance", "point", "cloud", "render"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::GaussianSplat;
            state.show_inspector = true;
            state.set_status_message("Opened 3D Gaussian Splatting Inspector");
        }),
    },
    PaletteItem {
        name: "3D Gaussian Splats: Synthesize from Active Mesh",
        category: "Modeling",
        shortcut: "Shift+Alt+G",
        keywords: &[
            "gaussian",
            "synthesize",
            "splat",
            "mesh",
            "convert",
            "cloud",
            "radiance",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd =
                    crate::commands::modeling::gaussian::SynthesizeGaussianFromMeshCommand::new(
                        target, 0.05,
                    );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Gaussian synthesis failed: {e}"));
                } else {
                    state.set_status_message("Synthesized 3D Gaussian radiance cloud from mesh");
                }
            } else {
                state.set_status_message("Select a mesh node to synthesize Gaussian splats");
            }
        }),
    },
    PaletteItem {
        name: "3D Gaussian Splats: Toggle Viewport Visibility",
        category: "View",
        shortcut: "Alt+G V",
        keywords: &["gaussian", "splat", "toggle", "visibility", "hide", "show"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.show_gaussian_splats = !state.show_gaussian_splats;
            state.set_status_message(if state.show_gaussian_splats {
                "3D Gaussian Splats: Visible"
            } else {
                "3D Gaussian Splats: Hidden"
            });
        }),
    },
];
