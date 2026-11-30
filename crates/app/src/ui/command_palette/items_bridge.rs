//! Command palette items for Universal Multi-Kernel Geometry Bridge & Cross-Representation Matrix

use super::items::{PaletteAction, PaletteItem};
use geo_kernel::kernel_bridge::{BridgeOptions, KernelRepresentation};

pub static BRIDGE_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Bridge: Open Universal Multi-Kernel Geometry Inspector",
        category: "Modeling",
        shortcut: "Alt+U B",
        keywords: &[
            "bridge",
            "kernel",
            "bmesh",
            "corner-table",
            "radial",
            "winged",
            "polyhedral",
            "openvdb",
            "nanovdb",
            "meshlet",
            "nurbs",
            "matrix",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Bridge;
            state.show_inspector = true;
            state.set_status_message("Opened Universal Multi-Kernel Geometry Bridge");
        }),
    },
    PaletteItem {
        name: "Bridge: Convert Active Mesh to Corner-Table DynTopo",
        category: "Modeling",
        shortcut: "Shift+Alt+B C",
        keywords: &[
            "bridge",
            "convert",
            "corner-table",
            "dyntopo",
            "clay",
            "representation",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::bridge::ConvertRepresentationCommand::new(
                    target,
                    KernelRepresentation::CornerTable,
                    BridgeOptions::default(),
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Bridge conversion failed: {e}"));
                } else {
                    state.set_status_message("Converted to Corner-Table DynTopo Representation");
                }
            } else {
                state.set_status_message("Select a mesh node to convert representation");
            }
        }),
    },
    PaletteItem {
        name: "Bridge: Convert Active Mesh to OpenVDB / NanoVDB Level Set",
        category: "Modeling",
        shortcut: "Shift+Alt+B V",
        keywords: &[
            "bridge", "convert", "openvdb", "nanovdb", "sdf", "volume", "voxels",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::bridge::ConvertRepresentationCommand::new(
                    target,
                    KernelRepresentation::OpenVdbLevelSet,
                    BridgeOptions::default(),
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Bridge conversion failed: {e}"));
                } else {
                    state.set_status_message("Converted to OpenVDB / NanoVDB Representation");
                }
            } else {
                state.set_status_message("Select a mesh node to convert representation");
            }
        }),
    },
    PaletteItem {
        name: "Bridge: Convert Active Mesh to Meshlet DAG Hierarchy",
        category: "Modeling",
        shortcut: "Shift+Alt+B M",
        keywords: &[
            "bridge", "convert", "meshlet", "dag", "nanite", "cluster", "lod",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::bridge::ConvertRepresentationCommand::new(
                    target,
                    KernelRepresentation::MeshletDag,
                    BridgeOptions::default(),
                );
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Bridge conversion failed: {e}"));
                } else {
                    state.set_status_message("Converted to Meshlet DAG Representation");
                }
            } else {
                state.set_status_message("Select a mesh node to convert representation");
            }
        }),
    },
];
