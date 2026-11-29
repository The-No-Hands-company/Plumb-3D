mod assembly;
mod bridge;
mod cad_audit;
mod cam;
mod constraints;
mod corner_table;
mod design_table;
mod differential;
mod drafting;
mod fea;
mod fracture;
mod gaussian;
mod generative;
mod groom_panel;
mod materials;
mod mechanical;
mod mesh_info;
mod mesh_tools;
mod meshlet;
mod modifiers;
mod mold;
mod motion_panel;
pub mod paint;
mod physics;
mod radial;
mod scene_nodes;
pub mod sculpt;
mod sdf;
mod sheet_metal;
mod topology_cad;
mod transform;
mod vertex_groups;
mod volumetrics;

pub use {
    assembly::draw_assembly_panel, bridge::draw_bridge_panel, cad_audit::draw_cad_audit_panel, cam::draw_cam_panel,
    constraints::draw_constraints_panel, corner_table::draw_corner_table_panel, design_table::draw_design_table_panel,
    differential::draw_differential_panel, drafting::draw_drafting_panel, fea::draw_fea_panel, fracture::draw_fracture_panel,
    gaussian::draw_gaussian_panel, generative::draw_generative_panel, groom_panel::draw_groom_panel,
    materials::draw_materials_panel, mechanical::draw_mechanical_panel, mesh_info::draw_mesh_info,
    mesh_tools::draw_mesh_tools_panel, meshlet::draw_meshlet_panel, modifiers::draw_modifiers_panel,
    mold::draw_mold_panel, motion_panel::draw_motion_panel, paint::{draw_texture_paint_tools, draw_vertex_paint_tools},
    physics::{draw_physics_panel, PhysicsSubTab}, radial::draw_radial_panel, scene_nodes::draw_scene_nodes_panel,
    sculpt::draw_sculpt_tools, sdf::draw_sdf_panel, sheet_metal::draw_sheet_metal_panel,
    topology_cad::draw_topology_cad_panel, transform::draw_transform_panel, vertex_groups::draw_vertex_groups_panel,
    volumetrics::draw_volumetrics_panel,
};

use crate::state::AppState;
use crate::ui::actions::UiActions;
use crate::ui::workspaces::WorkspaceTemplate;
use graph_engine::{NodeData, NodeId};

pub fn draw_inspector(state: &mut AppState, actions: &mut UiActions) {
    if !state.show_inspector {
        return;
    }

    let egui_ctx = state.egui_ctx.clone();

    egui::SidePanel::right("inspector_panel")
        .resizable(true)
        .default_width(280.0)
        .show(&egui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Inspector");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(">")
                        .on_hover_text("Collapse Inspector")
                        .clicked()
                    {
                        state.show_inspector = false;
                    }
                });
            });
            ui.separator();
            draw_inspector_inner(state, actions, ui);
        });
}

pub fn draw_inspector_inner(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    let available_mesh_ids: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter_map(|(nid, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some((nid, n.name.clone()))
            } else {
                None
            }
        })
        .collect();

    let available_curve_names: Vec<String> = state
        .scene
        .nodes
        .values()
        .filter_map(|n| {
            if matches!(n.data, NodeData::Curve { .. }) {
                Some(n.name.clone())
            } else {
                None
            }
        })
        .collect();

    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get_mut(sel_id) {
            let type_badge = match &node.data {
                NodeData::Mesh { .. } => "Mesh",
                NodeData::Light { .. } => "Light",
                NodeData::Camera { .. } => "Camera",
                NodeData::Joint { .. } => "Bone",
                NodeData::Curve { .. } => "Spline",
                NodeData::Sketch { .. } => "CAD Sketch",
                NodeData::Transform => "Group",
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&node.name).strong().size(14.0));
                ui.label(
                    egui::RichText::new(type_badge)
                        .small()
                        .color(egui::Color32::from_rgb(140, 150, 175)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut node.visible, "Visible");
                });
            });
        }
        ui.separator();

        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Transform,
                    "Node",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Transform;
            }
            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Modifiers,
                    "Modifiers",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Modifiers;
            }
            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Materials,
                    "Shading",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Materials;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Assembly,
                    "Assembly",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Assembly;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Drafting,
                    "Drafting",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Drafting;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::SheetMetal,
                    "Sheet Metal",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::SheetMetal;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Mechanical,
                    "Mechanical",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Mechanical;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Fea,
                    "FEA",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Fea;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Cam,
                    "CAM",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Cam;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::DesignTable,
                    "Variables",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::DesignTable;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Generative,
                    "Generative",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Generative;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::CadAudit,
                    "Audit",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::CadAudit;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Mold,
                    "Mold",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Mold;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Sdf,
                    "SDF",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Sdf;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::CornerTable,
                    "Clay",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::CornerTable;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::GaussianSplat,
                    "Splat",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::GaussianSplat;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Meshlet,
                    "Meshlet",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Meshlet;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Differential,
                    "DDG",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Differential;
            }

            if ui
                .selectable_label(
                    state.inspector_tab == crate::types::InspectorTab::Bridge,
                    "Bridge",
                )
                .clicked()
            {
                state.inspector_tab = crate::types::InspectorTab::Bridge;
            }

            if state.current_workspace != WorkspaceTemplate::Animation {
                let tool_label = match state.current_workspace {
                    WorkspaceTemplate::Sculpting => "Brushes",
                    WorkspaceTemplate::UvRetopo => "UV Tools",
                    _ => "Tools",
                };
                if ui
                    .selectable_label(
                        state.inspector_tab == crate::types::InspectorTab::Tools,
                        tool_label,
                    )
                    .clicked()
                {
                    state.inspector_tab = crate::types::InspectorTab::Tools;
                }
            }

            if state.current_workspace == WorkspaceTemplate::Animation {
                if ui
                    .selectable_label(
                        state.inspector_tab == crate::types::InspectorTab::Constraints,
                        "Rigging",
                    )
                    .clicked()
                {
                    state.inspector_tab = crate::types::InspectorTab::Constraints;
                }
                if ui
                    .selectable_label(
                        state.inspector_tab == crate::types::InspectorTab::Physics,
                        "Physics",
                    )
                    .clicked()
                {
                    state.inspector_tab = crate::types::InspectorTab::Physics;
                }
            }
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| match state.inspector_tab {
                crate::types::InspectorTab::Transform => {
                    draw_transform_panel(ui, state, sel_id);
                    draw_scene_nodes_panel(ui, state, actions, sel_id, &available_mesh_ids);
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            draw_mesh_info(
                                ui,
                                state.interaction_mode,
                                &state.selected_vertices,
                                &state.selected_edges,
                                &state.selected_faces,
                                base_mesh,
                            );
                        }
                    }
                }
                crate::types::InspectorTab::Modifiers => {
                    draw_modifiers_panel(
                        ui,
                        state,
                        actions,
                        sel_id,
                        &available_mesh_ids,
                        &available_curve_names,
                    );
                }
                crate::types::InspectorTab::Materials => {
                    draw_materials_panel(ui, state, actions, sel_id);
                }
                crate::types::InspectorTab::Tools => {
                    if state.interaction_mode == crate::types::InteractionMode::Sculpt {
                        draw_sculpt_tools(
                            ui,
                            &mut state.sculpt_settings,
                            &mut state.dyntopo,
                            &mut state.sculpt_symmetry_x,
                            &mut state.sculpt_symmetry_y,
                            &mut state.sculpt_symmetry_z,
                            actions,
                        );
                        ui.separator();
                    }
                    if state.interaction_mode == crate::types::InteractionMode::VertexPaint {
                        draw_vertex_paint_tools(ui, state, actions);
                        ui.separator();
                    }
                    if state.interaction_mode == crate::types::InteractionMode::TexturePaint {
                        draw_texture_paint_tools(ui, state);
                        ui.separator();
                    }
                    if state.current_workspace == WorkspaceTemplate::Sculpting {
                        draw_groom_panel(ui, state, sel_id);
                        ui.separator();
                        draw_volumetrics_panel(ui, state);
                        ui.separator();
                    }
                    if state.current_workspace == WorkspaceTemplate::UvRetopo
                        || state.current_workspace == WorkspaceTemplate::CadPrecision
                    {
                        draw_topology_cad_panel(ui, state, actions, sel_id);
                        ui.separator();
                    }
                    draw_mesh_tools_panel(ui, state, actions, sel_id);
                }
                crate::types::InspectorTab::Constraints => {
                    draw_vertex_groups_panel(ui, state, actions, sel_id);
                    draw_constraints_panel(ui, state, actions, sel_id);
                }
                crate::types::InspectorTab::Physics => {
                    draw_physics_panel(ui, state, sel_id);
                    ui.separator();
                    draw_motion_panel(ui, state);
                }
                crate::types::InspectorTab::Assembly => {
                    draw_assembly_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Drafting => {
                    draw_drafting_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::SheetMetal => {
                    draw_sheet_metal_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Mechanical => {
                    draw_mechanical_panel(ui, state, actions);
                }
                crate::types::InspectorTab::Fea => {
                    draw_fea_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Cam => {
                    draw_cam_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::DesignTable => {
                    draw_design_table_panel(ui, state, actions);
                }
                crate::types::InspectorTab::Generative => {
                    draw_generative_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::CadAudit => {
                    draw_cad_audit_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Mold => {
                    draw_mold_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Sdf => {
                    draw_sdf_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::CornerTable => {
                    draw_corner_table_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::GaussianSplat => {
                    draw_gaussian_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Meshlet => {
                    draw_meshlet_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Fracture => {
                    draw_fracture_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Radial => {
                    draw_radial_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::OpenVdb => {
                    draw_volumetrics_panel(ui, state);
                }
                crate::types::InspectorTab::Differential => {
                    draw_differential_panel(ui, state, actions, Some(sel_id));
                }
                crate::types::InspectorTab::Bridge => {
                    draw_bridge_panel(ui, state, actions, Some(sel_id));
                }
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Assembly {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_assembly_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Drafting {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_drafting_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::SheetMetal {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_sheet_metal_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Mechanical {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_mechanical_panel(ui, state, actions);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Fea {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_fea_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Cam {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_cam_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::DesignTable {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_design_table_panel(ui, state, actions);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Generative {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_generative_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::CadAudit {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_cad_audit_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Mold {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_mold_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Sdf {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_sdf_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::CornerTable {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_corner_table_panel(ui, state, actions, None);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::GaussianSplat {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_gaussian_panel(ui, state, actions, sel);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Meshlet {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_meshlet_panel(ui, state, actions, sel);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Fracture {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_fracture_panel(ui, state, actions, sel);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Radial {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_radial_panel(ui, state, actions, sel);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::OpenVdb {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_volumetrics_panel(ui, state);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Differential {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_differential_panel(ui, state, actions, sel);
            });
    } else if state.inspector_tab == crate::types::InspectorTab::Bridge {
        let sel = state.selected_node;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_bridge_panel(ui, state, actions, sel);
            });
    } else {
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            ui.label(
                egui::RichText::new("No Selection")
                    .italics()
                    .color(egui::Color32::GRAY),
            );
            ui.label("Click an object in the viewport or outliner to inspect properties.");
        });
    }
}
