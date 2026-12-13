//! Object-Mode Everyday Actions & Sketch/Curve Tool Strips for the Left Tool Strip.

use core_math::vec3;
use geo_kernel::{BooleanModifier, BooleanOp, MirrorAxis, MirrorModifier};
use graph_engine::NodeData;

use crate::commands::DuplicateNodeCommand;
use crate::state::AppState;
use crate::ui::icons::{icon_only_button, IconType};


/// Shifts a mesh node along Y so its world-space bounding box bottom rests on `Y = 0` (undoable).
/// Renders Object-Mode quick actions (Duplicate, Delete, Ground Y=0, Mirror, Boolean).
pub fn render_object_actions(state: &mut AppState, ui: &mut egui::Ui, btn_w: f32) {
    let Some(sel_id) = state.selected_node else {
        return;
    };

    ui.label(
        egui::RichText::new("OBJECT")
            .size(10.0)
            .strong()
            .color(egui::Color32::from_rgb(150, 165, 185)),
    );

    // Row 1: Duplicate + Drop to Ground + Mirror X
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        if icon_only_button(ui, IconType::Duplicate, false,
            "Duplicate (Shift+D)\nCreate an editable copy next to the selected object.").clicked() {
            let cmd = Box::new(DuplicateNodeCommand::new(sel_id, vec3(0.5, 0.0, 0.0)));
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.set_status_message("Duplicated selected object!");
            }
        }
        if icon_only_button(ui, IconType::DropGround, false,
            "Drop to Ground\nMove selected object so its bottom sits cleanly on Y = 0.").clicked() {
            drop_selected_to_ground(state, sel_id);
        }
        if icon_only_button(ui, IconType::Symmetrize, false,
            "Mirror X\nAdd a live symmetric Mirror modifier on the X axis.").clicked() {
            let cmd = Box::new(crate::commands::AddModifierCommand::new(
                sel_id,
                "Add Mirror X",
                Box::new(MirrorModifier::new(MirrorAxis::X)),
            ));
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.set_status_message("Added Mirror X modifier! (Ctrl+Z to Undo)");
            }
        }
    });

    // Text-only controls: Set Origin / Radial / Boolean / Apply Mods
    ui.menu_button("Set Origin", |ui| {
        for (label, mode) in [
            ("BBox Center", geo_kernel::PivotMode::BBoxCenter),
            ("BBox Bottom", geo_kernel::PivotMode::BBoxBottom),
            ("BBox Top", geo_kernel::PivotMode::BBoxTop),
            ("Centroid", geo_kernel::PivotMode::VertexCentroid),
        ] {
            if ui.button(label).clicked() {
                let cmd = Box::new(crate::commands::SetOriginCommand::new(sel_id, mode));
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message(format!("Origin set to {} (Ctrl+Z to Undo)", label));
                }
                ui.close_menu();
            }
        }
    })
    .response
    .on_hover_text("Relocate object pivot/origin while keeping geometry stationary in world space.");

    if ui
        .add_sized([btn_w, 20.0], egui::Button::new("Radial 6x"))
        .on_hover_text("Add a 6-copy 360° Radial Array modifier around Y (Ctrl+Z to Undo)")
        .clicked()
    {
        let cmd = Box::new(crate::commands::AddModifierCommand::new(
            sel_id,
            "Add Radial Array 6x",
            Box::new(geo_kernel::ArrayModifier::new_radial(6, 360.0)),
        ));
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
            state.set_status_message("Added 6x Radial Array modifier! (Ctrl+Z to Undo)");
        }
    }

    let can_bool = state.previous_selected_node.is_some()
        && state.previous_selected_node != Some(sel_id);
    ui.menu_button("Boolean", |ui| {
        ui.set_min_width(145.0);
        ui.label(
            egui::RichText::new(if can_bool { "Combine with Previous" } else { "Select 2 objects first" })
                .small()
                .color(egui::Color32::from_rgb(160, 175, 195)),
        );
        ui.separator();
        if ui.add_enabled(can_bool, egui::Button::new("Union (Merge)"))
            .on_hover_text("Merge previous selected object into active object.").clicked() {
            apply_boolean_between_selected(state, BooleanOp::Union);
            ui.close_menu();
        }
        if ui.add_enabled(can_bool, egui::Button::new("Subtract (Cut)"))
            .on_hover_text("Carve previous selected object out of active object.").clicked() {
            apply_boolean_between_selected(state, BooleanOp::Difference);
            ui.close_menu();
        }
        if ui.add_enabled(can_bool, egui::Button::new("Intersect"))
            .on_hover_text("Keep only the overlapping volume.").clicked() {
            apply_boolean_between_selected(state, BooleanOp::Intersection);
            ui.close_menu();
        }
    })
    .response
    .on_hover_text("Boolean Combine / Cut\nSelect object A, Shift+Click object B, then pick Union / Subtract / Intersect.");

    let has_mods = state
        .scene
        .nodes
        .get(sel_id)
        .map(|n| matches!(&n.data, NodeData::Mesh { modifier_stack, .. } if !modifier_stack.modifiers().is_empty()))
        .unwrap_or(false);
    if has_mods
        && ui
            .add_sized([btn_w, 20.0], egui::Button::new("Apply Mods"))
            .on_hover_text("Bake live Mirror / Boolean modifiers into editable geometry (Ctrl+Z to Undo)")
            .clicked()
    {
        if let Some(NodeData::Mesh { base_mesh, .. }) = state.scene.nodes.get(sel_id).map(|n| &n.data) {
            let cmd = Box::new(crate::commands::CollapseStackCommand {
                node_id: sel_id,
                old_base_mesh: base_mesh.clone(),
            });
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.set_status_message("Applied all modifiers to base mesh! (Ctrl+Z to Undo)");
            }
        }
    }

    // Row 2: Studio mode toggles + Delete (icon-only grid)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        if icon_only_button(ui, IconType::Shell, state.show_csg_panel,
            "CSG Brushes\nLive CSG Brush Tree — add, subtract, and intersect live primitive brushes.").clicked() {
            state.show_csg_panel = !state.show_csg_panel;
        }
        if icon_only_button(ui, IconType::Merge, state.sdf_studio.is_open,
            "SDF Blobs\nDirect Interactive SDF Modeling — smoothly blend spheres, boxes, tori & cuts.").clicked() {
            state.sdf_studio.is_open = !state.sdf_studio.is_open;
        }
        if icon_only_button(ui, IconType::Grid, state.voxel_studio.is_open,
            "Voxels\nDiscrete Voxel Block Studio — place, erase, mirror & extrude voxel blocks.").clicked() {
            state.voxel_studio.is_open = !state.voxel_studio.is_open;
        }
        if icon_only_button(ui, IconType::Knife, state.sketch_photo.is_open,
            "Teddy / Photo\nSketch-Based 3D Inflation (Teddy) & Photo-Match Camera Solver (fSpy).").clicked() {
            state.sketch_photo.is_open = !state.sketch_photo.is_open;
        }
        if icon_only_button(ui, IconType::Trash, false,
            "Delete (X / Del)\nRemove the selected object from the scene.").clicked() {
            let cmd = Box::new(crate::commands::DeleteNodeCommand::new(sel_id));
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.selected_node = None;
                state.previous_selected_node = None;
                state.sync_gpu_meshes();
                state.set_status_message("Deleted object. (Ctrl+Z to Undo)");
            }
        }
    });
}

/// Renders dedicated tools when in 2D Sketcher or Curve Edit mode.
pub fn drop_selected_to_ground(state: &mut AppState, sel_id: graph_engine::NodeId) {
    let (min_y, old_transform) = {
        let Some(node) = state.scene.nodes.get(sel_id) else {
            return;
        };
        let NodeData::Mesh { base_mesh, .. } = &node.data else {
            return;
        };
        let mat = node.local_transform.to_matrix();
        let min_y = base_mesh
            .vertices
            .values()
            .map(|v| mat.transform_point3(v.position).y)
            .fold(f32::INFINITY, f32::min);
        (min_y, node.local_transform)
    };
    if min_y.is_finite() {
        let mut new_transform = old_transform;
        new_transform.translation.y -= min_y;
        let cmd = Box::new(crate::commands::TransformCommand {
            node_id: sel_id,
            old_transform,
            new_transform,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
            state.set_status_message("Dropped object onto ground plane (Y = 0). (Ctrl+Z to Undo)");
        }
    }
}

fn apply_boolean_between_selected(state: &mut AppState, op: BooleanOp) {
    let (Some(target_id), Some(cutter_id)) = (state.selected_node, state.previous_selected_node)
    else {
        return;
    };
    let Some(cutter_node) = state.scene.nodes.get(cutter_id) else {
        return;
    };
    let NodeData::Mesh { base_mesh, .. } = &cutter_node.data else {
        return;
    };
    let Some(target_node) = state.scene.nodes.get(target_id) else {
        return;
    };
    let inv_target = target_node.local_transform.to_matrix().inverse();
    let cutter_world = cutter_node.local_transform.to_matrix();
    let rel_mat = inv_target * cutter_world;

    let mut local_cutter = base_mesh.clone();
    for v in local_cutter.vertices.values_mut() {
        v.position = rel_mat.transform_point3(v.position);
    }

    let cmd = Box::new(crate::commands::AddModifierCommand::new(
        target_id,
        "Add Boolean Modifier",
        Box::new(BooleanModifier::new(local_cutter, op)),
    ));
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
        state.set_status_message("Applied Boolean modifier! (Ctrl+Z to Undo)");
    }
}
