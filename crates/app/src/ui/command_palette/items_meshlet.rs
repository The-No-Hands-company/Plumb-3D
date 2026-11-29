//! Command palette items for GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry

use super::items::{PaletteAction, PaletteItem};

pub static MESHLET_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Meshlets: Open Meshlet Inspector",
        category: "Rendering",
        shortcut: "Alt+M L",
        keywords: &["meshlet", "cluster", "nanite", "virtualized", "culling"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Meshlet;
            state.show_inspector = true;
            state.set_status_message("Opened GPU Meshlet Inspector");
        }),
    },
    PaletteItem {
        name: "Meshlets: Partition Active Mesh (64v / 128t)",
        category: "Modeling",
        shortcut: "Shift+Alt+M",
        keywords: &["meshlet", "partition", "cluster", "nanite", "culling"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let config = geo_kernel::MeshletConfig {
                    max_vertices: 64,
                    max_triangles: 128,
                };
                let mut cmd =
                    crate::commands::modeling::meshlet::PartitionMeshletsCommand::new(target, config);
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Meshlet partition failed: {e}"));
                } else {
                    state.set_status_message("Partitioned mesh into bounded meshlet clusters");
                }
            } else {
                state.set_status_message("Select a mesh node to partition into meshlets");
            }
        }),
    },
    PaletteItem {
        name: "Meshlets: Toggle Meshlet Pipeline",
        category: "View",
        shortcut: "Alt+M P",
        keywords: &["meshlet", "pipeline", "toggle", "virtualized"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.enable_meshlet_pipeline = !state.enable_meshlet_pipeline;
            state.set_status_message(if state.enable_meshlet_pipeline {
                "Meshlet Pipeline: Enabled"
            } else {
                "Meshlet Pipeline: Disabled (Standard Rasterizer)"
            });
        }),
    },
    PaletteItem {
        name: "Meshlets: Toggle False-Color Cluster Display",
        category: "View",
        shortcut: "Alt+M C",
        keywords: &["meshlet", "cluster", "color", "false", "nanite", "visualize"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.meshlet_visualize_clusters = !state.meshlet_visualize_clusters;
            state.set_status_message(if state.meshlet_visualize_clusters {
                "Meshlet False-Color Display: ON"
            } else {
                "Meshlet False-Color Display: OFF"
            });
        }),
    },
    PaletteItem {
        name: "Meshlets: Toggle Normal Cone Backface Culling",
        category: "View",
        shortcut: "Alt+M N",
        keywords: &["meshlet", "cone", "culling", "backface", "normal"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.meshlet_cone_culling = !state.meshlet_cone_culling;
            state.set_status_message(if state.meshlet_cone_culling {
                "Meshlet Normal Cone Culling: Active"
            } else {
                "Meshlet Normal Cone Culling: Disabled"
            });
        }),
    },
];
