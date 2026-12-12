mod actions_panel;
mod assembly;
mod bone_dynamics_panel;
mod bridge;
mod grease_pencil_panel;
mod light_groups_panel;
mod ocean_panel;
mod pose_library_panel;
mod shape_keys;
mod cad_audit;
mod cam;
mod constraints;
mod constraints_tab;
mod drivers;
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
pub mod mesh_diagnostics_ui;
mod mesh_info;
mod mesh_tools;
mod meshlet;
mod modifiers;
mod mold;
mod motion_panel;
pub mod paint;
mod particles_tab;
mod physics;
mod radial;
pub mod reference_images;
mod scene_nodes;
pub mod sculpt;
mod sdf;
mod shared_geometry;
mod sheet_metal;
pub mod tabs;
mod topology_cad;
mod transform;
mod vertex_groups;
mod volumetrics;

pub use {
    actions_panel::draw_actions_panel,
    assembly::draw_assembly_panel,
    bone_dynamics_panel::draw_bone_dynamics_panel,
    grease_pencil_panel::draw_grease_pencil_panel,
    light_groups_panel::draw_light_groups_panel,
    ocean_panel::draw_ocean_panel,
    pose_library_panel::draw_pose_library_panel,
    shape_keys::draw_shape_keys_panel,
    bridge::draw_bridge_panel,
    cad_audit::draw_cad_audit_panel,
    cam::draw_cam_panel,
    constraints::draw_constraints_panel,
    drivers::draw_drivers_panel,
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
    let side = match state.inspector_side {
        crate::types::PanelSide::Left => egui::panel::Side::Left,
        crate::types::PanelSide::Right => egui::panel::Side::Right,
    };

    egui::SidePanel::new(side, "inspector_panel")
        .resizable(true)
        .default_width(280.0)
        .min_width(240.0)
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
    tabs::draw_tab_bar_filtered(
        ui,
        &mut state.inspector_tab,
        tools_label,
        &mut state.show_pro_inspector_tabs,
        matches!(
            state.app_profile,
            crate::types::AppProfile::Cad | crate::types::AppProfile::CompleteSuite
        ),
    );
    ui.separator();

    let tab = state.inspector_tab;
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| match sel_id {
            None if tabs::info(tab).needs_selection => draw_empty_selection_hint(ui, &tokens),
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
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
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
    tokens
        .card_frame(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&node.name)
                        .strong()
                        .size(13.5)
                        .color(tokens.text_primary),
                );
                ui.label(
                    egui::RichText::new(format!("[{}]", type_badge))
                        .small()
                        .color(tokens.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut node.visible, "Visible");
                });
            });
        });
    ui.add_space(4.0);
}

fn draw_empty_selection_hint(
    ui: &mut egui::Ui,
    tokens: &crate::ui::theme::ThemeTokens,
) {
    ui.add_space(16.0);
    tokens.card_frame(egui::Margin::same(12.0)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Nothing Selected")
                    .strong()
                    .size(14.0)
                    .color(tokens.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Click an object in the viewport or Scene Outliner to inspect its properties.",
                )
                .small()
                .color(tokens.text_muted),
            );
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Quick Tips")
                .small()
                .strong()
                .color(tokens.accent),
        );
        ui.add_space(2.0);
        for tip in [
            "Add > Mesh creates a Cube, Sphere, or Cylinder",
            "Tab switches between Object and Edit Mode",
            "F3 or Ctrl+K opens the Command Palette",
            "CAD Design > Standard Parts works with no selection",
        ] {
            ui.label(egui::RichText::new(format!("• {}", tip)).small().color(tokens.text_muted));
        }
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
                shared_geometry::draw_shared_geometry_panel(ui, state, id);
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
                reference_images::draw_reference_images_section(state, ui);
            }
            if tab == InspectorTab::Constraints || tab == InspectorTab::Transform {
                draw_constraints_panel(ui, state, actions, id);
                draw_drivers_panel(ui, state, id);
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
            if let Some(mesh_clone) = state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.clone()),
                _ => None,
            }) {
                mesh_diagnostics_ui::draw_mesh_diagnostics_and_deformers(ui, state, id, &mesh_clone);
            }
        }
        (InspectorTab::ShapeKeys, Some(_)) => draw_shape_keys_panel(ui, state, actions),
        (
            InspectorTab::Transform
            | InspectorTab::Constraints
            | InspectorTab::Physics
            | InspectorTab::Modifiers
            | InspectorTab::Materials
            | InspectorTab::Tools
            | InspectorTab::ShapeKeys
            | InspectorTab::Animation
            | InspectorTab::BoneDynamics
            | InspectorTab::LightGroups
            | InspectorTab::Ocean
            | InspectorTab::GreasePencil
            | InspectorTab::PoseLibrary,
            None,
        ) => {
            let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
            draw_empty_selection_hint(ui, &tokens);
            if tab == InspectorTab::Transform {
                reference_images::draw_reference_images_section(state, ui);
            }
        }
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
        (InspectorTab::Animation, _) => draw_actions_panel(ui, state, actions),
        (InspectorTab::BoneDynamics, _) => draw_bone_dynamics_panel(ui, state, actions),
        (InspectorTab::LightGroups, _) => draw_light_groups_panel(ui, state, actions),
        (InspectorTab::Ocean, _) => draw_ocean_panel(ui, state),
        (InspectorTab::GreasePencil, _) => draw_grease_pencil_panel(ui, state),
        (InspectorTab::PoseLibrary, _) => draw_pose_library_panel(ui, state),
    }
}
