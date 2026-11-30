//! Weiler Non-Manifold Radial-Edge & Winged-Edge Inspector Panel

use geo_kernel::{RadialEdgeAudit, WingedEdgeMesh};
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::radial::{
    audit_mesh_radial_topology, AddRadialRibCommand, SplitNonManifoldCommand,
};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Radial-Edge inspector panel
#[derive(Debug, Clone, Default)]
pub struct RadialUiState {
    pub last_audit: Option<RadialEdgeAudit>,
    pub status_message: Option<String>,
}

/// Renders the Weiler Non-Manifold Radial-Edge & Winged-Edge inspector panel
pub fn draw_radial_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Weiler Radial-Edge & Non-Manifold Kernel");
    ui.label(
        egui::RichText::new("Kevin Weiler (1986) generalized B-Rep supporting N-face edges, wire topology & winged-edges.")
            .small()
            .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("radial_ui_state");
    let mut r_state = ui
        .data_mut(|d| d.get_temp::<RadialUiState>(state_id))
        .unwrap_or_default();

    let active_mesh = sel_id.and_then(|id| {
        state.scene.nodes.get(id).and_then(|n| match &n.data {
            NodeData::Mesh { base_mesh, .. } => Some(base_mesh.clone()),
            _ => None,
        })
    });

    let has_mesh = active_mesh.is_some();

    // 1. Live Topological Diagnostics Group
    ui.group(|ui| {
        ui.label(egui::RichText::new("Topological Classification").strong());

        if let Some(mesh) = &active_mesh {
            let audit = audit_mesh_radial_topology(mesh);
            r_state.last_audit = Some(audit.clone());

            ui.horizontal(|ui| {
                ui.label(format!("Vertices: {}", audit.vertex_count));
                ui.separator();
                ui.label(format!("Edges: {}", audit.edge_count));
                ui.separator();
                ui.label(format!("Faces: {}", audit.face_count));
            });

            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label("Manifold (2 faces):");
                ui.colored_label(
                    egui::Color32::from_rgb(100, 220, 100),
                    format!("{}", audit.manifold_edges),
                );
            });

            ui.horizontal(|ui| {
                ui.label("Boundary (1 face):");
                ui.colored_label(
                    egui::Color32::from_rgb(100, 180, 255),
                    format!("{}", audit.boundary_edges),
                );
            });

            ui.horizontal(|ui| {
                ui.label("Non-Manifold (>2 faces):");
                if audit.non_manifold_edges > 0 {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 120, 60),
                        format!("{} (Junctions)", audit.non_manifold_edges),
                    );
                } else {
                    ui.colored_label(egui::Color32::from_rgb(120, 200, 120), "0");
                }
            });

            ui.horizontal(|ui| {
                ui.label("Wire Edges (0 faces):");
                ui.colored_label(
                    egui::Color32::from_rgb(200, 200, 200),
                    format!("{}", audit.wire_edges),
                );
            });

            ui.add_space(4.0);

            if audit.is_2_manifold {
                ui.colored_label(
                    egui::Color32::from_rgb(80, 220, 80),
                    "Status: Strictly 2-Manifold Compliant",
                );
            } else {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 160, 40),
                    "Status: Non-Manifold Topology (Weiler Radial Cycles Active)",
                );
            }
        } else {
            ui.label("Select a polygon mesh to inspect radial topology.");
        }
    });

    ui.add_space(8.0);

    // 2. Topological Operators
    ui.group(|ui| {
        ui.label(egui::RichText::new("Radial & Winged Operators").strong());

        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_mesh, egui::Button::new("Split Non-Manifold Shells"))
                .clicked()
            {
                if let Some(target) = sel_id {
                    let mut cmd = SplitNonManifoldCommand::new(target);
                    if let Err(e) = cmd.execute(state) {
                        r_state.status_message = Some(format!("Split failed: {e}"));
                    } else {
                        r_state.status_message = Some(
                            "Successfully unstitched non-manifold edges into clean manifold shells"
                                .to_string(),
                        );
                    }
                }
            }

            if ui
                .add_enabled(has_mesh, egui::Button::new("Add Non-Manifold Rib"))
                .clicked()
            {
                if let Some(target) = sel_id {
                    let mut cmd = AddRadialRibCommand::new(target);
                    if let Err(e) = cmd.execute(state) {
                        r_state.status_message = Some(format!("Rib failed: {e}"));
                    } else {
                        r_state.status_message =
                            Some("Added non-manifold triangular rib sharing edge".to_string());
                    }
                }
            }
        });

        ui.add_space(4.0);

        if ui
            .add_enabled(
                has_mesh,
                egui::Button::new("Validate Baumgart Winged-Edge (1975)"),
            )
            .clicked()
        {
            if let Some(mesh) = &active_mesh {
                let winged = WingedEdgeMesh::from_mesh(mesh);
                let edge_count = winged.edges.len();
                let face_count = winged.faces.len();
                match winged.to_mesh() {
                    Ok(reconstructed) => {
                        r_state.status_message = Some(format!(
                            "Winged-Edge conversion verified: {} edges, {} faces, {} verts",
                            edge_count,
                            face_count,
                            reconstructed.vertices.len()
                        ));
                    }
                    Err(e) => {
                        r_state.status_message =
                            Some(format!("Winged-Edge validation failed: {e}"));
                    }
                }
            }
        }
    });

    if let Some(msg) = &r_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(120, 220, 120), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, r_state));
}
