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
    draw_csg_viewport_wireframes(state, &ctx);
    let mut open = state.show_csg_panel;
    let mut needs_eval = false;
    let mut bake_requested = false;
    let mut remove_idx: Option<usize> = None;
    let mut dup_idx: Option<usize> = None;

    let vp = ctx.available_rect();
    egui::Window::new("Live CSG Brushes (Hammer / BSP)")
        .open(&mut open)
        .default_pos(super::studio_panel_default_pos(vp, state.show_left_toolbar))
        .default_width(310.0)
        .constrain_to(vp)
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
                if ui.button("+ Cyl").clicked() {
                    state.csg_tree.add_brush(
                        format!("Cyl_{}", state.csg_tree.next_id),
                        CsgOp::Union,
                        CsgBrushShape::Cylinder {
                            radius: 0.7,
                            height: 2.0,
                            segments: 14,
                        },
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
            });

            ui.separator();

            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                let brush_count = state.csg_tree.brushes.len();
                for (idx, brush) in state.csg_tree.brushes.iter_mut().enumerate() {
                    let is_sel = state.csg_selected_brush == Some(brush.id);
                    egui::CollapsingHeader::new(format!(
                        "{}{}  [{}]",
                        if is_sel { "* " } else { "" },
                        brush.name,
                        brush.op.label()
                    ))
                    .id_salt(("csg_brush", brush.id))
                    .default_open(idx + 1 == brush_count)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(is_sel, "Select").clicked() {
                                state.csg_selected_brush = Some(brush.id);
                            }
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
                                if ui.small_button("Dup").clicked() {
                                    dup_idx = Some(idx);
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

    if let Some(idx) = dup_idx {
        if let Some(src) = state.csg_tree.brushes.get(idx).cloned() {
            let new_id = state.csg_tree.next_id;
            state.csg_tree.next_id += 1;
            let mut copy = src;
            copy.id = new_id;
            copy.name = format!("{}_Copy", copy.name);
            copy.center.x += 0.35;
            state.csg_tree.brushes.push(copy);
            state.csg_selected_brush = Some(new_id);
            needs_eval = true;
        }
    }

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

fn draw_csg_viewport_wireframes(state: &mut AppState, ctx: &egui::Context) {
    let rect = ctx.available_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("csg_brush_wireframes"),
    ));

    for brush in state.csg_tree.brushes.iter().filter(|b| b.enabled) {
        let is_sel = state.csg_selected_brush == Some(brush.id);
        let base_col = match brush.op {
            CsgOp::Union => egui::Color32::from_rgb(90, 220, 120),
            CsgOp::Subtract => egui::Color32::from_rgb(245, 95, 95),
            CsgOp::Intersect => egui::Color32::from_rgb(90, 200, 255),
        };
        let stroke = egui::Stroke::new(
            if is_sel { 2.0_f32 } else { 1.0_f32 },
            if is_sel { base_col } else { base_col.gamma_multiply(0.55) },
        );
        let he = match brush.shape {
            CsgBrushShape::Box { half_extents } | CsgBrushShape::Wedge { half_extents } => half_extents,
            CsgBrushShape::Cylinder { radius, height, .. } => vec3(radius, height * 0.5, radius),
            CsgBrushShape::Sphere { radius } => core_math::Vec3::splat(radius),
        };
        let c = brush.center;
        let corners = [
            c + vec3(-he.x, -he.y, -he.z),
            c + vec3(he.x, -he.y, -he.z),
            c + vec3(he.x, he.y, -he.z),
            c + vec3(-he.x, he.y, -he.z),
            c + vec3(-he.x, -he.y, he.z),
            c + vec3(he.x, -he.y, he.z),
            c + vec3(he.x, he.y, he.z),
            c + vec3(-he.x, he.y, he.z),
        ];
        let proj: Vec<Option<egui::Pos2>> = corners
            .iter()
            .map(|&p| {
                state
                    .camera
                    .world_to_screen(p, rect.width(), rect.height())
                    .map(|sp| egui::pos2(sp.x, sp.y))
            })
            .collect();
        for (a, b) in [
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ] {
            if let (Some(pa), Some(pb)) = (proj[a], proj[b]) {
                painter.line_segment([pa, pb], stroke);
            }
        }
        if let Some(cp) = state.camera.world_to_screen(c, rect.width(), rect.height()) {
            painter.circle_filled(egui::pos2(cp.x, cp.y), if is_sel { 4.5 } else { 3.0 }, base_col);
        }
        if is_sel {
            if let Some(rp) = proj[6] {
                painter.rect_filled(
                    egui::Rect::from_center_size(rp, egui::vec2(8.0, 8.0)),
                    1.5,
                    egui::Color32::from_rgb(80, 235, 255),
                );
            }
        }
    }
}

fn brush_half_extents(brush: &geo_kernel::CsgBrush) -> core_math::Vec3 {
    match brush.shape {
        CsgBrushShape::Box { half_extents } | CsgBrushShape::Wedge { half_extents } => half_extents,
        CsgBrushShape::Cylinder { radius, height, .. } => vec3(radius, height * 0.5, radius),
        CsgBrushShape::Sphere { radius } => core_math::Vec3::splat(radius),
    }
}

/// Selects a CSG brush or its resize handle if clicked in the 3D viewport.
pub fn handle_csg_viewport_click(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.show_csg_panel || state.csg_tree.brushes.is_empty() {
        return false;
    }
    let rect = state.egui_ctx.available_rect();
    let click = egui::pos2(mx as f32, my as f32);

    if let Some(sel_id) = state.csg_selected_brush {
        if let Some(brush) = state.csg_tree.brushes.iter().find(|b| b.id == sel_id && b.enabled) {
            let corner = brush.center + brush_half_extents(brush);
            if let Some(sp) = state.camera.world_to_screen(corner, rect.width(), rect.height()) {
                if egui::pos2(sp.x, sp.y).distance(click) < 14.0 {
                    state.csg_dragging_brush = Some(sel_id);
                    state.csg_resizing_brush = true;
                    state.set_status_message(format!("Resizing CSG Brush #{} (release to update)", sel_id));
                    state.window.request_redraw();
                    return true;
                }
            }
        }
    }

    let mut best: Option<(u64, f32)> = None;
    for brush in state.csg_tree.brushes.iter().filter(|b| b.enabled) {
        if let Some(sp) = state
            .camera
            .world_to_screen(brush.center, rect.width(), rect.height())
        {
            let d = egui::pos2(sp.x, sp.y).distance(click);
            if d < 16.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((brush.id, d));
            }
        }
    }
    if let Some((id, _)) = best {
        state.csg_selected_brush = Some(id);
        state.csg_dragging_brush = Some(id);
        state.csg_resizing_brush = false;
        state.set_status_message(format!("Dragging CSG Brush #{} (release to update solid)", id));
        state.window.request_redraw();
        return true;
    }
    false
}

/// Moves or resizes the actively dragged CSG brush in the 3D viewport.
pub fn handle_csg_viewport_drag(state: &mut AppState, dx: f32, dy: f32) -> bool {
    let Some(drag_id) = state.csg_dragging_brush else {
        return false;
    };
    if state.csg_resizing_brush {
        let factor = (1.0 + (dx - dy) * 0.005).clamp(0.5, 1.5);
        if let Some(brush) = state.csg_tree.brushes.iter_mut().find(|b| b.id == drag_id) {
            match &mut brush.shape {
                CsgBrushShape::Box { half_extents } | CsgBrushShape::Wedge { half_extents } => {
                    *half_extents = (*half_extents * factor).max(core_math::Vec3::splat(0.05));
                }
                CsgBrushShape::Cylinder { radius, height, .. } => {
                    *radius = (*radius * factor).max(0.05);
                    *height = (*height * factor).max(0.05);
                }
                CsgBrushShape::Sphere { radius } => {
                    *radius = (*radius * factor).max(0.05);
                }
            }
            state.window.request_redraw();
            return true;
        }
    } else {
        let scale = (state.camera.distance * 0.002).max(0.001);
        let delta = state.camera.right() * (dx * scale) + state.camera.up() * (-dy * scale);
        if let Some(brush) = state.csg_tree.brushes.iter_mut().find(|b| b.id == drag_id) {
            brush.center += delta;
            state.window.request_redraw();
            return true;
        }
    }
    state.csg_dragging_brush = None;
    state.csg_resizing_brush = false;
    false
}

/// Finalizes a 3D viewport CSG brush drag/resize and re-evaluates the live CSG solid.
pub fn handle_csg_viewport_release(state: &mut AppState) -> bool {
    let Some(drag_id) = state.csg_dragging_brush.take() else {
        return false;
    };
    state.csg_resizing_brush = false;
    let target_id = ensure_csg_target_node(state);
    let cmd = Box::new(EvaluateCsgTreeCommand::from_tree(target_id, &state.csg_tree));
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
    }
    state.set_status_message(format!("Updated CSG Brush #{} (Ctrl+Z to Undo)", drag_id));
    state.window.request_redraw();
    true
}
