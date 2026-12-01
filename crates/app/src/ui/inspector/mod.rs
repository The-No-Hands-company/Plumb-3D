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
pub mod tabs;
mod topology_cad;
mod transform;
mod vertex_groups;
mod volumetrics;

pub use {
    assembly::draw_assembly_panel,
    bridge::draw_bridge_panel,
    cad_audit::draw_cad_audit_panel,
    cam::draw_cam_panel,
    constraints::draw_constraints_panel,
    corner_table::draw_corner_table_panel,
    design_table::draw_design_table_panel,
    differential::draw_differential_panel,
    drafting::draw_drafting_panel,
    fea::draw_fea_panel,
    fracture::draw_fracture_panel,
    gaussian::draw_gaussian_panel,
    generative::draw_generative_panel,
    materials::draw_materials_panel,
    mechanical::draw_mechanical_panel,
    mesh_info::draw_mesh_info,
    mesh_tools::draw_mesh_tools_panel,
    meshlet::draw_meshlet_panel,
    modifiers::draw_modifiers_panel,
    mold::draw_mold_panel,
    motion_panel::draw_motion_panel,
    paint::{draw_texture_paint_tools, draw_vertex_paint_tools},
    physics::{draw_physics_panel, PhysicsSubTab},
    radial::draw_radial_panel,
    scene_nodes::draw_scene_nodes_panel,
    sculpt::draw_sculpt_tools,
    sdf::draw_sdf_panel,
    sheet_metal::draw_sheet_metal_panel,
    topology_cad::draw_topology_cad_panel,
    transform::draw_transform_panel,
    vertex_groups::draw_vertex_groups_panel,
    volumetrics::draw_volumetrics_panel,
};

use crate::state::AppState;
use crate::types::{InspectorTab, InteractionMode};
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

    let sel_id = state.selected_node;
    draw_selection_header(state, ui, sel_id);

    // The tab bar is always visible, so engineering panels that do not need a
    // selection (Standard Parts, Variables, Assembly, ...) stay reachable.
    let tools_label = match state.current_workspace {
        WorkspaceTemplate::Animation => None,
        WorkspaceTemplate::UvRetopo => Some("UV Tools"),
        _ => Some("Tools"),
    };
    tabs::draw_tab_bar_with_pro(
        ui,
        &mut state.inspector_tab,
        tools_label,
        &mut state.show_pro_inspector_tabs,
    );
    ui.separator();

    let tab = state.inspector_tab;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| match sel_id {
            None if tabs::info(tab).needs_selection => draw_empty_selection_hint(ui),
            _ => draw_tab_panel(
                tab,
                ui,
                state,
                actions,
                sel_id,
                &available_mesh_ids,
                &available_curve_names,
            ),
        });
}

fn draw_selection_header(state: &mut AppState, ui: &mut egui::Ui, sel_id: Option<NodeId>) {
    let Some(node) = sel_id.and_then(|id| state.scene.nodes.get_mut(id)) else {
        return;
    };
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
    ui.separator();
}

fn draw_empty_selection_hint(ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        ui.label(egui::RichText::new("Nothing selected").strong().size(14.0));
        ui.add_space(6.0);
        ui.label(
            "Click an object in the viewport or the Scene Outliner to see its properties here.",
        );
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Tips").small().strong());
        ui.label(
            egui::RichText::new("Add > Mesh to create a cube, sphere or cylinder")
                .small()
                .weak(),
        );
        ui.label(
            egui::RichText::new("Tab switches between Object and Edit mode")
                .small()
                .weak(),
        );
        ui.label(
            egui::RichText::new("F3 or Ctrl+K searches every command")
                .small()
                .weak(),
        );
        ui.label(
            egui::RichText::new("CAD Design > Standard Parts works without a selection")
                .small()
                .weak(),
        );
    });
}

/// Routes the active tab to its panel. `sel_id` is `None` only for tabs that do
/// not require a selection (see `tabs::TabInfo::needs_selection`).
fn draw_tab_panel(
    tab: InspectorTab,
    ui: &mut egui::Ui,
    state: &mut AppState,
    actions: &mut UiActions,
    sel_id: Option<NodeId>,
    mesh_ids: &[(NodeId, String)],
    curve_names: &[String],
) {
    match (tab, sel_id) {
        (InspectorTab::Transform | InspectorTab::Constraints | InspectorTab::Physics, Some(id)) => {
            draw_transform_panel(ui, state, id);
            if tab == InspectorTab::Transform {
                draw_scene_nodes_panel(ui, state, actions, id, mesh_ids);
                if let Some(NodeData::Mesh { base_mesh, .. }) =
                    state.scene.nodes.get(id).map(|n| &n.data)
                {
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
        (InspectorTab::Modifiers, Some(id)) => {
            draw_modifiers_panel(ui, state, actions, id, mesh_ids, curve_names)
        }
        (InspectorTab::Materials, Some(id)) => draw_materials_panel(ui, state, actions, id),
        (InspectorTab::Tools, Some(id)) => {
            if state.interaction_mode == InteractionMode::Sculpt
                || state.current_workspace == WorkspaceTemplate::Sculpting
            {
                draw_sculpt_tools(
                    ui,
                    &mut state.sculpt_settings,
                    &mut state.dyntopo,
                    &mut state.sculpt_symmetry_x,
                    &mut state.sculpt_symmetry_y,
                    &mut state.sculpt_symmetry_z,
                    &mut state.sculpt_layers,
                    &mut state.face_sets,
                    &mut state.radial_symmetry,
                    &mut state.stroke_mode,
                    &mut state.sculpt_voxel_size,
                    &mut state.sculpt_retopo_quads,
                    &mut state.sculpt_decimate_ratio,
                    &mut state.viewport_shading,
                    &mut state.bake_state.show_dialog,
                    &mut state.brush_dynamics,
                    actions,
                );
                ui.separator();
            }
            if state.interaction_mode == InteractionMode::VertexPaint {
                draw_vertex_paint_tools(ui, state, actions);
                ui.separator();
            }
            if state.interaction_mode == InteractionMode::TexturePaint {
                draw_texture_paint_tools(ui, state);
                ui.separator();
            }
            if matches!(
                state.current_workspace,
                WorkspaceTemplate::UvRetopo | WorkspaceTemplate::CadPrecision
            ) {
                draw_topology_cad_panel(ui, state, actions, id);
                ui.separator();
            }
            draw_mesh_tools_panel(ui, state, actions, id);
        }
        (
            InspectorTab::Transform
            | InspectorTab::Constraints
            | InspectorTab::Physics
            | InspectorTab::Modifiers
            | InspectorTab::Materials
            | InspectorTab::Tools,
            None,
        ) => draw_empty_selection_hint(ui),
        (InspectorTab::Assembly, s) => draw_assembly_panel(ui, state, actions, s),
        (InspectorTab::Drafting, s) => draw_drafting_panel(ui, state, actions, s),
        (InspectorTab::SheetMetal, s) => draw_sheet_metal_panel(ui, state, actions, s),
        (InspectorTab::Mechanical, _) => draw_mechanical_panel(ui, state, actions),
        (InspectorTab::Fea, s) => draw_fea_panel(ui, state, actions, s),
        (InspectorTab::Cam, s) => draw_cam_panel(ui, state, actions, s),
        (InspectorTab::DesignTable, _) => draw_design_table_panel(ui, state, actions),
        (InspectorTab::Generative, s) => draw_generative_panel(ui, state, actions, s),
        (InspectorTab::CadAudit, s) => draw_cad_audit_panel(ui, state, actions, s),
        (InspectorTab::Mold, s) => draw_mold_panel(ui, state, actions, s),
        (InspectorTab::Sdf, s) => draw_sdf_panel(ui, state, actions, s),
        (InspectorTab::CornerTable, s) => draw_corner_table_panel(ui, state, actions, s),
        (InspectorTab::GaussianSplat, s) => draw_gaussian_panel(ui, state, actions, s),
        (InspectorTab::Meshlet, s) => draw_meshlet_panel(ui, state, actions, s),
        (InspectorTab::Fracture, s) => draw_fracture_panel(ui, state, actions, s),
        (InspectorTab::Radial, s) => draw_radial_panel(ui, state, actions, s),
        (InspectorTab::OpenVdb, _) => draw_volumetrics_panel(ui, state),
        (InspectorTab::Differential, s) => draw_differential_panel(ui, state, actions, s),
        (InspectorTab::Bridge, s) => draw_bridge_panel(ui, state, actions, s),
    }
}
