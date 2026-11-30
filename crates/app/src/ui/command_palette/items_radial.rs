//! Command palette items for Weiler Non-Manifold Radial-Edge & Winged-Edge Kernel

use super::items::{PaletteAction, PaletteItem};

pub static RADIAL_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Topology: Open Radial-Edge & Non-Manifold Inspector",
        category: "Modeling",
        shortcut: "Alt+R E",
        keywords: &[
            "radial",
            "edge",
            "non-manifold",
            "weiler",
            "bmesh",
            "winged",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Radial;
            state.show_inspector = true;
            state.set_status_message("Opened Weiler Radial-Edge Inspector");
        }),
    },
    PaletteItem {
        name: "Topology: Audit Non-Manifold Radial Edges",
        category: "Modeling",
        shortcut: "Shift+Alt+R",
        keywords: &["radial", "audit", "non-manifold", "wire", "manifold"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(target) {
                    if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                        let audit = crate::commands::modeling::radial::audit_mesh_radial_topology(
                            base_mesh,
                        );
                        state.set_status_message(format!(
                            "Audit: {} manifold, {} boundary, {} non-manifold, {} wire edges",
                            audit.manifold_edges,
                            audit.boundary_edges,
                            audit.non_manifold_edges,
                            audit.wire_edges
                        ));
                    }
                }
            } else {
                state.set_status_message("Select a mesh node to audit topology");
            }
        }),
    },
    PaletteItem {
        name: "Topology: Split Non-Manifold Edges to Manifold Shells",
        category: "Modeling",
        shortcut: "",
        keywords: &["split", "non-manifold", "shells", "radial", "unstitch"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd =
                    crate::commands::modeling::radial::SplitNonManifoldCommand::new(target);
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Split failed: {e}"));
                } else {
                    state.set_status_message(
                        "Split non-manifold mesh into independent manifold shells",
                    );
                }
            } else {
                state.set_status_message("Select a mesh node to split");
            }
        }),
    },
    PaletteItem {
        name: "Topology: Add Non-Manifold Radial Rib",
        category: "Modeling",
        shortcut: "",
        keywords: &["radial", "rib", "non-manifold", "fin", "junction"],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(target) = state.selected_node {
                let mut cmd = crate::commands::modeling::radial::AddRadialRibCommand::new(target);
                if let Err(e) = cmd.execute(state) {
                    state.set_status_message(format!("Add rib failed: {e}"));
                } else {
                    state.set_status_message("Added non-manifold triangular rib sharing edge");
                }
            } else {
                state.set_status_message("Select a mesh node to add rib");
            }
        }),
    },
];
