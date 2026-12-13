//! Multi-Body CAD Assemblies & Kinematic Mates Inspector Panel.
//! Provides joint mate definition, degrees-of-freedom tracking, kinematic joint actuation,
//! 3D interference/clash detection, and exploded view scrubbing.

use crate::commands::AddKinematicMateCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;
use core_math::Vec3;
use geo_kernel::{
    KinematicMate,
    MateConnector, MateType,
};
use graph_engine::{Command, NodeData, NodeId};

/// Persistent UI state for the assembly panel
#[allow(dead_code)]
use super::clash_and_explode::draw_clash_and_explode_sections;
use super::state::AssemblyUiState;

pub fn draw_assembly_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("CAD Assembly & Kinematics");
    ui.label(
        egui::RichText::new(
            "Multi-body kinematic joints, degrees-of-freedom, clash detection & exploded views.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("cad_assembly_ui_state");
    let mut assem_state = ui
        .data_mut(|d| d.get_temp::<AssemblyUiState>(state_id))
        .unwrap_or_default();

    let mesh_nodes: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some((id, n.name.clone()))
            } else {
                None
            }
        })
        .collect();

    if mesh_nodes.is_empty() {
        ui.label(egui::RichText::new("No 3D solid mesh bodies in the scene.").italics());
        return;
    }

    // 1. Assembly Bodies & Grounding Status
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. Assembly Components & Grounding").strong());
        egui::Grid::new("assembly_bodies_grid")
            .striped(true)
            .min_col_width(80.0)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Component").strong());
                ui.label(egui::RichText::new("Grounded").strong());
                ui.label(egui::RichText::new("DOFs").strong());
                ui.end_row();

                for (nid, name) in &mesh_nodes {
                    let is_sel = sel_id == Some(*nid);
                    let label = if is_sel {
                        egui::RichText::new(format!("▶ {}", name))
                            .strong()
                            .color(egui::Color32::from_rgb(100, 180, 255))
                    } else {
                        egui::RichText::new(name)
                    };
                    ui.label(label);

                    // Check if first node is grounded by default
                    let is_grounded = *nid == mesh_nodes[0].0;
                    ui.label(if is_grounded {
                        "⚓ Grounded"
                    } else {
                        "Dynamic"
                    });

                    let dof_str = if is_grounded {
                        "0 DOFs (Fixed Anchor)"
                    } else {
                        "6 DOFs (Free)"
                    };
                    ui.label(egui::RichText::new(dof_str).small());
                    ui.end_row();
                }
            });
    });

    ui.add_space(6.0);

    // 2. Kinematic Joint Mate Builder
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Kinematic Mate Constraint").strong());

        let mate_types = [
            "Coincident (Planar)",
            "Concentric (Axial)",
            "Revolute (Hinge)",
            "Prismatic (Slider)",
            "Cylindrical (Turn+Slide)",
            "Fixed (Rigid Weld)",
        ];

        if mesh_nodes.len() >= 2 {
            if assem_state.parent_node.is_none()
                || !mesh_nodes
                    .iter()
                    .any(|(id, _)| Some(*id) == assem_state.parent_node)
            {
                assem_state.parent_node = Some(mesh_nodes[0].0);
            }
            if assem_state.child_node.is_none()
                || !mesh_nodes
                    .iter()
                    .any(|(id, _)| Some(*id) == assem_state.child_node)
            {
                assem_state.child_node = Some(mesh_nodes[1].0);
            }

            ui.horizontal(|ui| {
                ui.label("Parent Body:");
                let parent_name = assem_state
                    .parent_node
                    .and_then(|id| {
                        mesh_nodes
                            .iter()
                            .find(|(nid, _)| *nid == id)
                            .map(|(_, n)| n.as_str())
                    })
                    .unwrap_or("Select");
                egui::ComboBox::from_id_salt("parent_body_combo")
                    .selected_text(parent_name)
                    .show_ui(ui, |ui| {
                        for (nid, name) in &mesh_nodes {
                            ui.selectable_value(&mut assem_state.parent_node, Some(*nid), name);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("Child Body:");
                let child_name = assem_state
                    .child_node
                    .and_then(|id| {
                        mesh_nodes
                            .iter()
                            .find(|(nid, _)| *nid == id)
                            .map(|(_, n)| n.as_str())
                    })
                    .unwrap_or("Select");
                egui::ComboBox::from_id_salt("child_body_combo")
                    .selected_text(child_name)
                    .show_ui(ui, |ui| {
                        for (nid, name) in &mesh_nodes {
                            ui.selectable_value(&mut assem_state.child_node, Some(*nid), name);
                        }
                    });
            });
        }

        ui.horizontal(|ui| {
            ui.label("Joint Type:");
            egui::ComboBox::from_id_salt("mate_type_combo")
                .selected_text(mate_types[assem_state.mate_type_idx.min(mate_types.len() - 1)])
                .show_ui(ui, |ui| {
                    for (idx, name) in mate_types.iter().enumerate() {
                        ui.selectable_value(&mut assem_state.mate_type_idx, idx, *name);
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("Alignment:");
            ui.radio_value(
                &mut assem_state.is_anti_aligned,
                true,
                "Face-to-Face (Opposed)",
            );
            ui.radio_value(&mut assem_state.is_anti_aligned, false, "Flush (Aligned)");
        });

        ui.horizontal(|ui| {
            ui.label("Offset:");
            ui.add(
                egui::DragValue::new(&mut assem_state.mate_offset)
                    .speed(0.5)
                    .suffix(" mm"),
            );
        });

        ui.checkbox(
            &mut state.show_mate_connectors,
            "Display Viewport Mate Triads",
        );

        if mesh_nodes.len() >= 2 {
            if ui.button("⚡ Apply Mate Joint Constraint").clicked() {
                let parent_id = assem_state.parent_node.unwrap_or(mesh_nodes[0].0);
                let child_id = assem_state.child_node.unwrap_or(mesh_nodes[1].0);

                let conn0 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
                let conn1 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
                let mate_type = match assem_state.mate_type_idx {
                    0 => MateType::Coincident,
                    1 => MateType::Concentric { axial_lock: false },
                    2 => MateType::Revolute { limits: None },
                    3 => MateType::Prismatic { limits: None },
                    4 => MateType::Cylindrical {
                        linear_limits: None,
                        angle_limits: None,
                    },
                    _ => MateType::Fixed,
                };

                let alignment = if assem_state.is_anti_aligned {
                    geo_kernel::MateAlignment::AntiAligned
                } else {
                    geo_kernel::MateAlignment::Aligned
                };

                let mut mate = KinematicMate::new(
                    state.active_mates.len(),
                    "AssemblyMate",
                    0,
                    conn0,
                    1,
                    conn1,
                    mate_type,
                );
                mate.alignment = alignment;
                mate.offset = assem_state.mate_offset / 1000.0;

                let mut cmd = AddKinematicMateCommand::new(parent_id, child_id, mate.clone());
                if cmd.execute(&mut state.scene).is_ok() {
                    state.active_mates.push((parent_id, child_id, mate));
                }
            }
        } else {
            ui.label(
                egui::RichText::new("Add at least 2 bodies to define a mate joint.")
                    .small()
                    .weak(),
            );
        }

        if !state.active_mates.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(format!("Active Mates: {}", state.active_mates.len()));
                if ui.button("Clear Mates").clicked() {
                    state.active_mates.clear();
                }
            });
        }
    });

    ui.add_space(6.0);


    draw_clash_and_explode_sections(ui, state, &mesh_nodes, &mut assem_state);
    ui.data_mut(|d| d.insert_temp(state_id, assem_state));
}
