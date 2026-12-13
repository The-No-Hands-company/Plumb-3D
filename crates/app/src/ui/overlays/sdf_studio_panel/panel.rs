//! Direct Interactive SDF Studio Window (MagicaCSG / Womp Style).

use super::state::{SdfStudioOp, SdfStudioShape};
use super::viewport::draw_sdf_viewport_overlays;

use core_math::{vec3, Transform};
use graph_engine::{NodeId, SceneNode};

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

/// Renders the Direct Interactive SDF Studio window.
pub fn render(state: &mut AppState) {
    if !state.sdf_studio.is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    draw_sdf_viewport_overlays(state, &ctx);
    let mut open = state.sdf_studio.is_open;
    let mut needs_eval = false;
    let mut bake_requested = false;
    let mut remove_idx: Option<usize> = None;
    let mut dup_idx: Option<usize> = None;
    let mut next_selected: Option<u64> = None;

    let vp = ctx.available_rect();
    egui::Window::new("Direct SDF Blobs (MagicaCSG / Womp)")
        .open(&mut open)
        .default_pos(super::super::studio_panel_default_pos(vp, state.show_left_toolbar))
        .default_width(315.0)
        .constrain_to(vp)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.label(
                egui::RichText::new(
                    "Assemble smooth-blended implicit shapes with zero topology headaches.",
                )
                .small()
                .weak(),
            );
            ui.separator();

            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Sphere").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Sphere, SdfStudioOp::SmoothUnion, vec3(0.0, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("+ Box").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Box, SdfStudioOp::SmoothUnion, vec3(0.7, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("+ Cylinder").clicked() {
                    state.sdf_studio.add_item(
                        SdfStudioShape::Cylinder,
                        SdfStudioOp::SmoothUnion,
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("+ Torus").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Torus, SdfStudioOp::SmoothUnion, vec3(0.0, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("- Smooth Cut").clicked() {
                    state.sdf_studio.add_item(
                        SdfStudioShape::Sphere,
                        SdfStudioOp::SmoothSubtract,
                        vec3(0.4, 1.1, 0.4),
                    );
                    needs_eval = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label("Mesh Resolution:");
                if ui
                    .add(egui::Slider::new(&mut state.sdf_studio.resolution, 16..=44))
                    .changed()
                {
                    needs_eval = true;
                }
            });

            ui.separator();

            let count = state.sdf_studio.items.len();
            let sel_id = state.sdf_studio.selected_id;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (idx, item) in state.sdf_studio.items.iter_mut().enumerate() {
                    let is_sel = sel_id == Some(item.id);
                    egui::CollapsingHeader::new(format!(
                        "{}{}  [{}]",
                        if is_sel { "* " } else { "" },
                        item.name,
                        item.op.label()
                    ))
                        .id_salt(("sdf_item", item.id))
                        .default_open(idx + 1 == count)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.selectable_label(is_sel, "Sel").clicked() {
                                    next_selected = Some(item.id);
                                }
                                needs_eval |= ui.checkbox(&mut item.enabled, "On").changed();
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothUnion, "Blend").clicked() {
                                    item.op = SdfStudioOp::SmoothUnion;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothSubtract, "Cut").clicked() {
                                    item.op = SdfStudioOp::SmoothSubtract;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothIntersect, "Int").clicked() {
                                    item.op = SdfStudioOp::SmoothIntersect;
                                    needs_eval = true;
                                }
                                if ui.small_button("Dup").clicked() {
                                    dup_idx = Some(idx);
                                }
                                if ui.small_button("Del").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Blend k:");
                                needs_eval |= ui
                                    .add(egui::Slider::new(&mut item.smooth_k, 0.01..=1.2))
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label("Pos:");
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.x).speed(0.05).prefix("X ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.y).speed(0.05).prefix("Y ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.z).speed(0.05).prefix("Z ")).changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label("Size:");
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.radius).speed(0.03).range(0.05..=10.0).prefix("R ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.x).speed(0.03).range(0.05..=10.0).prefix("W ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.y).speed(0.03).range(0.05..=10.0).prefix("H ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.z).speed(0.03).range(0.05..=10.0).prefix("D ")).changed();
                            });
                        });
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Update Mesh").clicked() {
                    needs_eval = true;
                }
                if ui.button("Bake to Static Mesh").clicked() {
                    bake_requested = true;
                }
            });
        });

    state.sdf_studio.is_open = open;

    if let Some(id) = next_selected {
        state.sdf_studio.selected_id = Some(id);
    }

    if let Some(idx) = dup_idx {
        if let Some(src) = state.sdf_studio.items.get(idx).cloned() {
            let new_id = state.sdf_studio.next_id;
            state.sdf_studio.next_id += 1;
            let mut copy = src;
            copy.id = new_id;
            copy.name = format!("{}_Copy", copy.name);
            copy.center.x += 0.35;
            state.sdf_studio.items.push(copy);
            state.sdf_studio.selected_id = Some(new_id);
            needs_eval = true;
        }
    }

    if let Some(idx) = remove_idx {
        if idx < state.sdf_studio.items.len() {
            state.sdf_studio.items.remove(idx);
            needs_eval = true;
        }
    }

    if needs_eval {
        let mesh = state.sdf_studio.evaluate_mesh();
        let target_id = ensure_sdf_target(state);
        let cmd = Box::new(ReplaceNodeMeshCommand {
            label: "SDF Blob Update",
            node_id: target_id,
            new_mesh: mesh,
            old_mesh: None,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
        }
    }

    if bake_requested {
        state.sdf_studio.target_node = None;
        state.sdf_studio.items.clear();
        state.sdf_studio.is_open = false;
        state.set_status_message("Baked SDF Blob solid to editable mesh!");
    }
}

pub(super) fn ensure_sdf_target(state: &mut AppState) -> NodeId {
    if let Some(id) = state.sdf_studio.target_node {
        if state.scene.nodes.contains_key(id) {
            return id;
        }
    }
    let id = state.scene.add_node(SceneNode::new_mesh(
        "SDF_Blob_Solid",
        Transform::IDENTITY,
        geo_kernel::Mesh::new(),
    ));
    state.selected_node = Some(id);
    state.sdf_studio.target_node = Some(id);
    id
}

