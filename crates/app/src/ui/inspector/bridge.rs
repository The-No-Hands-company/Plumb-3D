//! Universal Multi-Kernel Geometry Bridge Inspector Panel

use geo_kernel::{BridgeAuditReport, BridgeOptions, KernelRepresentation};
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::bridge::ConvertRepresentationCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Universal Geometry Bridge inspector panel
#[derive(Debug, Clone)]
pub struct BridgeUiState {
    pub target_rep: KernelRepresentation,
    pub voxel_size: f32,
    pub nurbs_subdivisions: usize,
    pub unzip_non_manifold: bool,
    pub last_audit: Option<BridgeAuditReport>,
    pub status_message: Option<String>,
}

impl Default for BridgeUiState {
    fn default() -> Self {
        Self {
            target_rep: KernelRepresentation::CornerTable,
            voxel_size: 0.08,
            nurbs_subdivisions: 6,
            unzip_non_manifold: true,
            last_audit: None,
            status_message: None,
        }
    }
}

/// Renders the Universal Multi-Kernel Geometry Bridge inspector panel
pub fn draw_bridge_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Universal Multi-Kernel Geometry Bridge");
    ui.label(
        egui::RichText::new(
            "Seamless 1-click cross-conversion across all 7 geometric modeling paradigms.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("bridge_ui_state");
    let mut b_state = ui
        .data_mut(|d| d.get_temp::<BridgeUiState>(state_id))
        .unwrap_or_default();

    let active_node = sel_id.and_then(|id| state.scene.nodes.get(id));
    let has_mesh = active_node
        .map(|n| matches!(&n.data, NodeData::Mesh { .. }))
        .unwrap_or(false);

    if !has_mesh {
        ui.label(
            egui::RichText::new(
                "Select a polygonal mesh node to convert across geometric kernels.",
            )
            .italics(),
        );
        return;
    }

    let Some(node_id) = sel_id else {
        return;
    };

    // 1. Conversion Selector Group
    ui.group(|ui| {
        ui.label(egui::RichText::new("Target Geometric Kernel").strong());
        ui.add_space(4.0);

        egui::ComboBox::from_label("Target Representation")
            .selected_text(b_state.target_rep.name())
            .show_ui(ui, |ui| {
                let all_reps = [
                    KernelRepresentation::BMeshHalfEdge,
                    KernelRepresentation::CornerTable,
                    KernelRepresentation::WeilerRadialEdge,
                    KernelRepresentation::BaumgartWingedEdge,
                    KernelRepresentation::HalfFacePolyhedral,
                    KernelRepresentation::OpenVdbLevelSet,
                    KernelRepresentation::NanoVdbBuffer,
                    KernelRepresentation::MeshletDag,
                    KernelRepresentation::TrimmedNurbs,
                ];
                for rep in all_reps {
                    ui.selectable_value(&mut b_state.target_rep, rep, rep.name());
                }
            });

        ui.label(
            egui::RichText::new(b_state.target_rep.description())
                .small()
                .italics()
                .weak(),
        );
        ui.add_space(4.0);

        if matches!(
            b_state.target_rep,
            KernelRepresentation::OpenVdbLevelSet | KernelRepresentation::NanoVdbBuffer
        ) {
            ui.horizontal(|ui| {
                ui.label("Voxel Size:");
                ui.add(egui::Slider::new(&mut b_state.voxel_size, 0.02..=0.3).text("units"));
            });
        }

        if b_state.target_rep == KernelRepresentation::TrimmedNurbs {
            ui.horizontal(|ui| {
                ui.label("NURBS Subdivisions:");
                ui.add(egui::Slider::new(&mut b_state.nurbs_subdivisions, 2..=16));
            });
        }

        if b_state.target_rep == KernelRepresentation::WeilerRadialEdge {
            ui.checkbox(
                &mut b_state.unzip_non_manifold,
                "Unzip Non-Manifold Shells on Return",
            );
        }

        ui.add_space(4.0);
        if ui
            .button(format!("Convert to {}", b_state.target_rep.name()))
            .clicked()
        {
            let options = BridgeOptions {
                voxel_size: b_state.voxel_size,
                nurbs_tessellation_subdivisions: b_state.nurbs_subdivisions,
                unzip_non_manifold: b_state.unzip_non_manifold,
                ..Default::default()
            };

            let mut cmd = ConvertRepresentationCommand::new(node_id, b_state.target_rep, options);
            match cmd.execute(state) {
                Ok(_) => {
                    b_state.last_audit = cmd.audit_report().cloned();
                    b_state.status_message = Some(format!(
                        "Successfully converted node to {}!",
                        b_state.target_rep.name()
                    ));
                }
                Err(err) => {
                    b_state.status_message = Some(format!("Conversion failed: {}", err));
                }
            }
        }
    });

    ui.add_space(6.0);

    // 2. Cross-Kernel Verification Audit Report
    if let Some(audit) = &b_state.last_audit {
        ui.group(|ui| {
            ui.label(egui::RichText::new("Cross-Kernel Verification Audit").strong());
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label(format!(
                    "Vertices: {} -> {}",
                    audit.source_vertex_count, audit.target_vertex_count
                ));
                ui.separator();
                ui.label(format!(
                    "Faces: {} -> {}",
                    audit.source_face_count, audit.target_face_count
                ));
            });

            ui.horizontal(|ui| {
                ui.label(format!("Euler Char χ: {}", audit.euler_characteristic));
                ui.separator();
                let badge = if audit.is_manifold {
                    "2-Manifold Certified"
                } else {
                    "Non-Manifold"
                };
                let color = if audit.is_manifold {
                    egui::Color32::from_rgb(100, 220, 140)
                } else {
                    egui::Color32::from_rgb(230, 160, 60)
                };
                ui.label(egui::RichText::new(badge).color(color));
            });

            ui.horizontal(|ui| {
                ui.label(format!(
                    "Fidelity: {:.1}%",
                    audit.topological_fidelity * 100.0
                ));
                ui.separator();
                ui.label(format!(
                    "Memory Delta: {:+.1}%",
                    audit.memory_reduction_percent
                ));
            });
        });
        ui.add_space(6.0);
    }

    // 3. Multi-Kernel Memory & Footprint Matrix
    ui.group(|ui| {
        ui.label(egui::RichText::new("Universal Kernel Memory Footprint").strong());
        ui.add_space(2.0);

        egui::Grid::new("kernel_mem_grid")
            .striped(true)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Kernel Paradigm").strong());
                ui.label(egui::RichText::new("Memory / Tri").strong());
                ui.label(egui::RichText::new("Core Role").strong());
                ui.end_row();

                ui.label("BMesh (Half-Edge)");
                ui.label("96 B/tri");
                ui.label("Edit Mode & Modifiers");
                ui.end_row();

                ui.label("Corner-Table (DynTopo)");
                ui.label(
                    egui::RichText::new("24 B/tri (-75%)")
                        .color(egui::Color32::from_rgb(100, 220, 140)),
                );
                ui.label("10M+ Poly Clay Sculpting");
                ui.end_row();

                ui.label("Weiler Radial-Edge");
                ui.label("120 B/tri");
                ui.label("Non-Manifold & Wires");
                ui.end_row();

                ui.label("NanoVDB GPU Buffer");
                ui.label(
                    egui::RichText::new("8 B/vox").color(egui::Color32::from_rgb(100, 220, 140)),
                );
                ui.label("Direct Compute & CSG");
                ui.end_row();

                ui.label("Meshlet DAG (Nanite)");
                ui.label("32 B/tri");
                ui.label("Continuous Virtualized LOD");
                ui.end_row();
            });
    });

    if let Some(msg) = &b_state.status_message {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(msg).color(egui::Color32::from_rgb(100, 220, 140)));
    }

    ui.data_mut(|d| d.insert_temp(state_id, b_state));
}
