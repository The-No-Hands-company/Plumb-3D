use core_math::Vec3;
use graph_engine::NodeData;
use render_viewport::GizmoAxis;

use crate::state::AppState;

pub(super) fn render(state: &mut AppState, width: f32, height: f32) -> bool {

    // 1. Knife Tool Overlay (Blender 'K' / Maya Multi-Cut)
    if state.knife_active {
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("knife_overlay"),
        ));

        for i in 0..state.knife_points.len() {
            let (_, p_curr, _) = state.knife_points[i];
            if let Some(s_curr) = state.camera.world_to_screen(p_curr, width, height) {
                let pt = egui::pos2(s_curr.x, s_curr.y);
                painter.circle_filled(pt, 5.0, egui::Color32::from_rgb(0, 255, 200));
                painter.circle_stroke(pt, 5.0, egui::Stroke::new(1.0_f32, egui::Color32::BLACK));

                if i > 0 {
                    let (_, p_prev, _) = state.knife_points[i - 1];
                    if let Some(s_prev) = state.camera.world_to_screen(p_prev, width, height) {
                        painter.line_segment(
                            [egui::pos2(s_prev.x, s_prev.y), pt],
                            egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(0, 255, 200)),
                        );
                    }
                }
            }
        }

        if let Some((_, h_pos, _)) = state.knife_hovered_hit {
            if let Some(s_hov) = state.camera.world_to_screen(h_pos, width, height) {
                let h_pt = egui::pos2(s_hov.x, s_hov.y);
                painter.circle_filled(h_pt, 6.0, egui::Color32::from_rgb(255, 100, 100));
                painter.circle_stroke(h_pt, 6.0, egui::Stroke::new(1.5_f32, egui::Color32::WHITE));

                if let Some((_, last_p, _)) = state.knife_points.last() {
                    if let Some(s_last) = state.camera.world_to_screen(*last_p, width, height) {
                        painter.line_segment(
                            [egui::pos2(s_last.x, s_last.y), h_pt],
                            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 180, 50)),
                        );
                    }
                }
            }
        }

        let banner_rect =
            egui::Rect::from_center_size(egui::pos2(width * 0.5, 45.0), egui::vec2(540.0, 28.0));
        painter.rect_filled(banner_rect, 5.0, egui::Color32::from_black_alpha(220));
        painter.rect_stroke(
            banner_rect,
            5.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0, 255, 200)),
        );
        painter.text(
            banner_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!(
                "KNIFE MULTI-CUT: {} points | Click: Add Point | Enter: Confirm | Esc: Cancel",
                state.knife_points.len()
            ),
            egui::FontId::proportional(12.5),
            egui::Color32::from_rgb(240, 255, 255),
        );
    }

    // 2. Loop Cut Preview Overlay (Blender Ctrl+R / Maya Insert Edge Loop)
    if state.loop_cut_active {
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("loop_cut_overlay"),
        ));

        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    if let Some(edge) = state.loop_cut_hovered_edge {
                        let cuts = state.loop_cut_num_cuts;
                        let factor = state.loop_cut_factor;
                        let stroke_color = if state.loop_cut_sliding {
                            egui::Color32::from_rgb(255, 120, 0)
                        } else {
                            egui::Color32::from_rgb(255, 230, 0)
                        };

                        let lines = base_mesh.get_loop_cut_multi_preview(edge, cuts, factor);
                        for (p0, p1) in lines {
                            let w0 = node.world_matrix.transform_point3(p0);
                            let w1 = node.world_matrix.transform_point3(p1);
                            if let (Some(s0), Some(s1)) = (
                                state.camera.world_to_screen(w0, width, height),
                                state.camera.world_to_screen(w1, width, height),
                            ) {
                                painter.line_segment(
                                    [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                    egui::Stroke::new(3.0_f32, stroke_color),
                                );
                            }
                        }
                    }
                }
            }
        }

        let banner_rect =
            egui::Rect::from_center_size(egui::pos2(width * 0.5, 45.0), egui::vec2(580.0, 28.0));
        painter.rect_filled(banner_rect, 5.0, egui::Color32::from_black_alpha(220));
        let border_color = if state.loop_cut_sliding {
            egui::Color32::from_rgb(255, 150, 0)
        } else {
            egui::Color32::from_rgb(255, 230, 0)
        };
        painter.rect_stroke(banner_rect, 5.0, egui::Stroke::new(1.0_f32, border_color));
        let banner_text = if !state.loop_cut_sliding {
            format!(
                "LOOP CUT: Hover edge | Scroll: Cuts ({}) | Left-Click: Slide | Esc: Cancel",
                state.loop_cut_num_cuts
            )
        } else {
            format!(
                "SLIDE LOOP: Factor: {:.1}% | Left-Click / Enter: Confirm | Esc: Cancel",
                state.loop_cut_factor * 100.0
            )
        };
        painter.text(
            banner_rect.center(),
            egui::Align2::CENTER_CENTER,
            banner_text,
            egui::FontId::proportional(12.5),
            egui::Color32::from_rgb(255, 255, 240),
        );
    }

    // 3. Extrude Modal Preview Overlay (Blender 'E' / Maya Extrude)
    if state.extrude_modal_active {
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("extrude_modal_overlay"),
        ));

        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    for &fk in &state.extrude_modal_faces {
                        if let Some(face) = base_mesh.faces.get(fk) {
                            let c = node
                                .world_matrix
                                .transform_point3(base_mesh.face_centroid(fk));
                            let dir = match state.extrude_modal_axis_constraint {
                                Some(GizmoAxis::X) => Vec3::X,
                                Some(GizmoAxis::Y) => Vec3::Y,
                                Some(GizmoAxis::Z) => Vec3::Z,
                                Some(GizmoAxis::XY) => (Vec3::X + Vec3::Y).normalize(),
                                Some(GizmoAxis::XZ) => (Vec3::X + Vec3::Z).normalize(),
                                Some(GizmoAxis::YZ) => (Vec3::Y + Vec3::Z).normalize(),
                                Some(GizmoAxis::Screen) => state.camera.right(),
                                None => node
                                    .world_matrix
                                    .transform_vector3(face.normal)
                                    .normalize_or_zero(),
                            };
                            let target_p = c + dir * state.extrude_modal_distance;
                            if let (Some(s_c), Some(s_t)) = (
                                state.camera.world_to_screen(c, width, height),
                                state.camera.world_to_screen(target_p, width, height),
                            ) {
                                painter.line_segment(
                                    [egui::pos2(s_c.x, s_c.y), egui::pos2(s_t.x, s_t.y)],
                                    egui::Stroke::new(
                                        2.5_f32,
                                        egui::Color32::from_rgb(255, 215, 0),
                                    ),
                                );
                                painter.circle_filled(
                                    egui::pos2(s_t.x, s_t.y),
                                    4.5_f32,
                                    egui::Color32::from_rgb(255, 255, 120),
                                );
                            }
                        }
                    }
                }
            }
        }

        let mut commit_extrude = false;
        let mut cancel_extrude = false;
        let ctx = state.egui_ctx.clone();
        egui::Area::new(egui::Id::new("interactive_extrude_hud"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 48.0))
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                egui::Frame::window(ui.style())
                    .fill(egui::Color32::from_rgba_premultiplied(20, 24, 30, 240))
                    .stroke(egui::Stroke::new(
                        1.5_f32,
                        egui::Color32::from_rgb(255, 215, 0),
                    ))
                    .rounding(egui::Rounding::same(6.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 7.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("EXTRUDE")
                                    .strong()
                                    .color(egui::Color32::from_rgb(255, 215, 0)),
                            );
                            ui.separator();
                            ui.label("Distance:");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut state.extrude_modal_distance)
                                        .speed(0.02)
                                        .suffix(" m"),
                                )
                                .changed()
                            {
                                state.modal_numeric_buffer.clear();
                            }
                            ui.separator();
                            ui.label("Axis:");
                            if ui
                                .selectable_label(
                                    state.extrude_modal_axis_constraint.is_none(),
                                    "Normal (C)",
                                )
                                .clicked()
                            {
                                state.extrude_modal_axis_constraint = None;
                            }
                            if ui
                                .selectable_label(
                                    state.extrude_modal_axis_constraint == Some(GizmoAxis::X),
                                    "X",
                                )
                                .clicked()
                            {
                                state.extrude_modal_axis_constraint = Some(GizmoAxis::X);
                            }
                            if ui
                                .selectable_label(
                                    state.extrude_modal_axis_constraint == Some(GizmoAxis::Y),
                                    "Y",
                                )
                                .clicked()
                            {
                                state.extrude_modal_axis_constraint = Some(GizmoAxis::Y);
                            }
                            if ui
                                .selectable_label(
                                    state.extrude_modal_axis_constraint == Some(GizmoAxis::Z),
                                    "Z",
                                )
                                .clicked()
                            {
                                state.extrude_modal_axis_constraint = Some(GizmoAxis::Z);
                            }
                            if !state.modal_numeric_buffer.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Input: [{}]",
                                        state.modal_numeric_buffer
                                    ))
                                    .monospace()
                                    .strong()
                                    .color(egui::Color32::YELLOW),
                                );
                            }
                            ui.separator();
                            if ui.button("Confirm (Enter)").clicked() {
                                commit_extrude = true;
                            }
                            if ui.button("Cancel (Esc)").clicked() {
                                cancel_extrude = true;
                            }
                        });
                    });
            });

        if commit_extrude {
            crate::modals::extrude::commit(state);
            return true;
        }
        if cancel_extrude {
            crate::modals::extrude::cancel(state);
            return true;
        }
    }

    // 4. Bevel Modal Preview Overlay (Blender Ctrl+B / Maya Bevel)
    if state.bevel_modal_active {
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("bevel_modal_overlay"),
        ));

        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    for &ek in &state.bevel_modal_edges {
                        if let Some(edge) = base_mesh.edges.get(ek) {
                            let h = &base_mesh.half_edges[edge.half_edge];
                            let p0 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[h.origin].position);
                            let p1 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[h.target].position);
                            if let (Some(s0), Some(s1)) = (
                                state.camera.world_to_screen(p0, width, height),
                                state.camera.world_to_screen(p1, width, height),
                            ) {
                                painter.line_segment(
                                    [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                    egui::Stroke::new(
                                        3.5_f32,
                                        egui::Color32::from_rgb(0, 230, 255),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }

        let mut commit_bevel = false;
        let mut cancel_bevel = false;
        let ctx = state.egui_ctx.clone();
        egui::Area::new(egui::Id::new("interactive_bevel_hud"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 48.0))
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                egui::Frame::window(ui.style())
                    .fill(egui::Color32::from_rgba_premultiplied(20, 24, 30, 240))
                    .stroke(egui::Stroke::new(
                        1.5_f32,
                        egui::Color32::from_rgb(0, 230, 255),
                    ))
                    .rounding(egui::Rounding::same(6.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 7.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("BEVEL")
                                    .strong()
                                    .color(egui::Color32::from_rgb(0, 230, 255)),
                            );
                            ui.separator();
                            ui.label("Width:");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut state.bevel_modal_width)
                                        .speed(0.005)
                                        .suffix(" m")
                                        .range(0.001..=5.0),
                                )
                                .changed()
                            {
                                state.modal_numeric_buffer.clear();
                            }
                            ui.label("Segments:");
                            ui.add(
                                egui::DragValue::new(&mut state.bevel_modal_segments).range(1..=16),
                            );
                            if !state.modal_numeric_buffer.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Input: [{}]",
                                        state.modal_numeric_buffer
                                    ))
                                    .monospace()
                                    .strong()
                                    .color(egui::Color32::YELLOW),
                                );
                            }
                            ui.separator();
                            if ui.button("Confirm (Enter)").clicked() {
                                commit_bevel = true;
                            }
                            if ui.button("Cancel (Esc)").clicked() {
                                cancel_bevel = true;
                            }
                        });
                    });
            });

        if commit_bevel {
            crate::modals::bevel::commit(state);
            return true;
        }
        if cancel_bevel {
            crate::modals::bevel::cancel(state);
            return true;
        }
    }

    false
}
