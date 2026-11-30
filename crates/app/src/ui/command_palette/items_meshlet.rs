//! Command palette items for GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry

use super::items::{PaletteAction, PaletteItem};

pub static MESHLET_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Meshlets: Open Meshlet Inspector",
        category: "Rendering",
        shortcut: "Alt+M L",
        keywords: &[
            "meshlet",
            "cluster",
            "nanite",
            "virtualized",
            "culling",
            "dag",
            "lod",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Meshlet;
            state.show_inspector = true;
            state.set_status_message("Opened GPU Meshlet Inspector");
        }),
    },
    PaletteItem {
        name: "Meshlets: Build Hierarchical Meshlet DAG (Nanite LOD)",
        category: "Modeling",
        shortcut: "Ctrl+Alt+M",
        keywords: &[
            "meshlet",
            "dag",
            "lod",
            "nanite",
            "hierarchy",
            "virtualized",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::meshlet_dag::BuildMeshletDagCommand::new(
                    target,
                    state.meshlet_max_levels,
                    state.meshlet_target_error_px,
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("DAG build failed: {e}"));
                } else {
                    let levels = state
                        .meshlet_dag_cache
                        .get(&target)
                        .map(|d| d.level_count())
                        .unwrap_or(0);
                    state.set_status_message(format!(
                        "Built Hierarchical Meshlet DAG with {levels} levels"
                    ));
                }
            } else {
                state.set_status_message("Select a mesh node to build hierarchical meshlet DAG");
            }
        }),
    },
    PaletteItem {
        name: "Meshlets: Cycle Display Mode (Shaded / Cluster ID / LOD Level)",
        category: "View",
        shortcut: "Alt+M D",
        keywords: &["meshlet", "display", "color", "tint", "lod", "level"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.meshlet_color_mode = (state.meshlet_color_mode + 1) % 3;
            let mode_str = match state.meshlet_color_mode {
                0 => "Standard Shaded",
                1 => "Cluster ID Hash (Nanite)",
                2 => "Hierarchical LOD Level Tinting",
                _ => "Unknown",
            };
            state.set_status_message(format!("Meshlet Color Mode: {mode_str}"));
        }),
    },
    PaletteItem {
        name: "Meshlets: Partition Active Mesh (Leaf Only)",
        category: "Modeling",
        shortcut: "Shift+Alt+M",
        keywords: &["meshlet", "partition", "cluster", "nanite", "culling"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let config = geo_kernel::MeshletConfig {
                    max_vertices: 64,
                    max_triangles: 128,
                };
                let mut cmd = crate::commands::modeling::meshlet::PartitionMeshletsCommand::new(
                    target, config,
                );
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
