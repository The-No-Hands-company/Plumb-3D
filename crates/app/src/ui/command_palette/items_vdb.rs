//! Command palette items for OpenVDB Sparse Volumetric Grids & NanoVDB

use super::items::{PaletteAction, PaletteItem};

pub static VDB_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Volumetrics: Open OpenVDB & NanoVDB Inspector",
        category: "Modeling",
        shortcut: "Alt+V B",
        keywords: &[
            "vdb",
            "openvdb",
            "nanovdb",
            "volume",
            "volumetrics",
            "fog",
            "levelset",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::OpenVdb;
            state.show_inspector = true;
            state.set_status_message("Opened OpenVDB & NanoVDB Inspector");
        }),
    },
    PaletteItem {
        name: "Volumetrics: Level Set Voxel Remesh (Active Mesh)",
        category: "Modeling",
        shortcut: "Shift+Alt+V",
        keywords: &["remesh", "vdb", "levelset", "sdf", "openvdb", "manifold"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::vdb::VdbRemeshCommand::new(target, 0.08);
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Level set remesh failed: {e}"));
                } else {
                    state.set_status_message("Executed OpenVDB Level Set Remesh");
                }
            } else {
                state.set_status_message("Select a mesh node to remesh");
            }
        }),
    },
    PaletteItem {
        name: "Volumetrics: Export Active Volume to NanoVDB Buffer",
        category: "Modeling",
        shortcut: "",
        keywords: &["nanovdb", "export", "nvdb", "buffer", "gpu", "contiguous"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(target) {
                    if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                        let config = geo_kernel::LevelSetConfig {
                            voxel_size: 0.1,
                            half_width_voxels: 3.0,
                        };
                        let grid = geo_kernel::mesh_to_level_set(base_mesh, config);
                        let nano = geo_kernel::NanoGridBuffer::from_vdb_grid(&grid);
                        let bytes = nano.to_bytes();
                        state.set_status_message(format!(
                            "Exported NanoVDB buffer: {} bytes ({} active bricks)",
                            bytes.len(),
                            nano.header.brick_count
                        ));
                    }
                }
            } else {
                state.set_status_message("Select a mesh node to export NanoVDB buffer");
            }
        }),
    },
];
