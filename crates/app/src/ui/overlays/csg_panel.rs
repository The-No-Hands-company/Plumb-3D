//! Live CSG Brush Tree Studio Window (Hammer / TrenchBroom Style).

use core_math::{vec3, Transform};
use geo_kernel::{CsgBrushShape, CsgOp};
use graph_engine::SceneNode;

use crate::commands::EvaluateCsgTreeCommand;
use crate::state::AppState;

/// Draws the interactive Live CSG Brush Tree floating studio panel when `state.show_csg_panel` is true.
pub fn render(state: &mut AppState) {
    if !state.show_csg_panel {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let mut open = state.show_csg_panel;
    let mut needs_eval = false;
    let mut bake_requested = false;
    let mut remove_idx: Option<usize> = None;

    egui::Window::new("Live CSG Brushes (Hammer / BSP)")
        .open(&mut open)
        .default_width(310.0)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.label(
                egui::RichText::new(
                    "Non-destructive half-space BSP brushes. Add, subtract, or intersect volumes live.",
                )
                .small()
                .weak(),
            );
            ui.separator();

            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Box").clicked() {
                    state.csg_tree.add_brush(
                        format!("Box_{}", state.csg_tree.next_id),
                        CsgOp::Union,
                        CsgBrushShape::Box {
                            half_extents: vec3(1.0, 1.0, 1.0),
                        },
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("- Cut Box").clicked() {
                    state.csg_tree.add_brush(
                        format!("CutBox_{}", state.csg_tree.next_id),
                        CsgOp::Subtract,
                        CsgBrushShape::Box {
                            half_extents: vec3(0.6, 0.8, 1.2),
                        },
                        vec3(0.0, 0.8, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("+ Wedge").clicked() {
                    state.csg_tree.add_brush(
                        format!("Wedge_{}", state.csg_tree.next_id),
                        CsgOp::Union,
                        CsgBrushShape::Wedge {
                            half_extents: vec3(1.0, 0.8, 1.2),
                        },
                        vec3(0.0, 0.8, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("- Cut Cyl").clicked() {
                    state.csg_tree.add_brush(
                        format!("CutCyl_{}", state.csg_tree.next_id),
                        CsgOp::Subtract,
                        CsgBrushShape::Cylinder {
                            radius: 0.5,
                            height: 2.4,
                            segments: 14,
                        },
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("+ Sphere").clicked() {
                    state.csg_tree.add_brush(
                        format!("Sphere_{}", state.csg_tree.next_id),
                        CsgOp::Union,
                        CsgBrushShape::Sphere { radius: 0.9 },
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
            });

            ui.separator();

            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                let brush_count = state.csg_tree.brushes.len();
                for (idx, brush) in state.csg_tree.brushes.iter_mut().enumerate() {
                    egui::CollapsingHeader::new(format!("{}  [{}]", brush.name, brush.op.label()))
                        .id_salt(("csg_brush", brush.id))
                        .default_open(idx + 1 == brush_count)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut brush.enabled, "Active").changed() {
                                    needs_eval = true;
                                }
                                if ui.selectable_label(brush.op == CsgOp::Union, "Union").clicked() {
                                    brush.op = CsgOp::Union;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(brush.op == CsgOp::Subtract, "Cut").clicked() {
                                    brush.op = CsgOp::Subtract;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(brush.op == CsgOp::Intersect, "Int").clicked() {
                                    brush.op = CsgOp::Intersect;
                                    needs_eval = true;
                                }
                                if ui.small_button("Del").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.label("Pos:");
                                needs_eval |= ui.add(egui::DragValue::new(&mut brush.center.x).speed(0.05).prefix("X ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut brush.center.y).speed(0.05).prefix("Y ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut brush.center.z).speed(0.05).prefix("Z ")).changed();
                            });

                            match &mut brush.shape {
                                CsgBrushShape::Box { half_extents }
                                | CsgBrushShape::Wedge { half_extents } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Half:");
                                        needs_eval |= ui.add(egui::DragValue::new(&mut half_extents.x).speed(0.03).range(0.05..=20.0).prefix("X ")).changed();
                                        needs_eval |= ui.add(egui::DragValue::new(&mut half_extents.y).speed(0.03).range(0.05..=20.0).prefix("Y ")).changed();
                                        needs_eval |= ui.add(egui::DragValue::new(&mut half_extents.z).speed(0.03).range(0.05..=20.0).prefix("Z ")).changed();
                                    });
                                }
                                CsgBrushShape::Cylinder { radius, height, .. } => {
                                    ui.horizontal(|ui| {
                                        needs_eval |= ui.add(egui::DragValue::new(radius).speed(0.03).range(0.05..=20.0).prefix("R ")).changed();
                                        needs_eval |= ui.add(egui::DragValue::new(height).speed(0.03).range(0.05..=20.0).prefix("H ")).changed();
                                    });
                                }
                                CsgBrushShape::Sphere { radius } => {
                                    needs_eval |= ui.add(egui::DragValue::new(radius).speed(0.03).range(0.05..=20.0).prefix("Radius ")).changed();
                                }
                            }
                        });
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Re-Evaluate").clicked() {
                    needs_eval = true;
                }
                if ui
                    .button("Bake to Static Mesh")
                    .on_hover_text("Detach CSG tree so you can edit vertices/faces freely.")
                    .clicked()
                {
                    bake_requested = true;
                }
            });
        });

    state.show_csg_panel = open;

    if let Some(idx) = remove_idx {
        if idx < state.csg_tree.brushes.len() {
            state.csg_tree.brushes.remove(idx);
            needs_eval = true;
        }
    }

    if needs_eval {
        let target_id = ensure_csg_target_node(state);
        let cmd = Box::new(EvaluateCsgTreeCommand::from_tree(target_id, &state.csg_tree));
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
        }
    }

    if bake_requested {
        state.csg_target_node = None;
        state.csg_tree = geo_kernel::CsgBrushTree::new();
        state.show_csg_panel = false;
        state.set_status_message("Baked CSG solid to editable mesh!");
    }
}

fn ensure_csg_target_node(state: &mut AppState) -> graph_engine::NodeId {
    if let Some(id) = state.csg_target_node {
        if state.scene.nodes.contains_key(id) {
            return id;
        }
    }
    let id = state.scene.add_node(SceneNode::new_mesh(
        "CSG_Brush_Solid",
        Transform::IDENTITY,
        geo_kernel::Mesh::new(),
    ));
    state.selected_node = Some(id);
    state.csg_target_node = Some(id);
    id
}
