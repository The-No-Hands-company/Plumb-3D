//! Viewport overlay rendering for multi-element selection tools (Box, Lasso, Circle/Paint).

use crate::state::AppState;
use crate::types::{CurveHandleSelection, InteractionMode, SelectionToolMode};
use graph_engine::NodeData;

pub fn render_selection_overlay(state: &AppState) {
    render_curve_handles_overlay(state);
    if let (Some(start), Some(curr)) = (state.box_select_start, state.box_select_current) {
        let min_x = start.0.min(curr.0);
        let max_x = start.0.max(curr.0);
        let min_y = start.1.min(curr.1);
        let max_y = start.1.max(curr.1);
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("marquee_overlay"),
        ));
        painter.rect(
            egui::Rect::from_min_max(egui::pos2(min_x, min_y), egui::pos2(max_x, max_y)),
            0.0,
            egui::Color32::from_rgba_premultiplied(40, 130, 255, 30),
            egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(80, 170, 255)),
        );
    } else if state.is_box_selecting
        && state.selection_tool_mode == SelectionToolMode::Lasso
        && state.lasso_points.len() >= 2
    {
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("lasso_overlay"),
        ));
        let pts: Vec<egui::Pos2> = state
            .lasso_points
            .iter()
            .map(|&(x, y)| egui::pos2(x, y))
            .collect();
        for i in 0..pts.len() - 1 {
            painter.line_segment(
                [pts[i], pts[i + 1]],
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(80, 170, 255)),
            );
        }
        if pts.len() >= 3 {
            if let (Some(&last), Some(&first)) = (pts.last(), pts.first()) {
                painter.line_segment(
                    [last, first],
                    egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_rgba_premultiplied(80, 170, 255, 120),
                    ),
                );
            }
        }
    } else if state.is_box_selecting && state.selection_tool_mode == SelectionToolMode::CirclePaint
    {
        if let Some((x, y)) = state.last_mouse_pos {
            let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("circle_select_overlay"),
            ));
            painter.circle(
                egui::pos2(x as f32, y as f32),
                state.circle_select_radius,
                egui::Color32::from_rgba_premultiplied(40, 130, 255, 35),
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(80, 170, 255)),
            );
        }
    }
}

fn render_curve_handles_overlay(state: &AppState) {
    if state.interaction_mode != InteractionMode::CurveEdit {
        return;
    }
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return;
    };
    let NodeData::Curve { spline, .. } = &node.data else {
        return;
    };
    let rect = state.egui_ctx.available_rect();
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("curve_handles_overlay"),
    ));
    let proj = |local: core_math::Vec3| -> Option<egui::Pos2> {
        let wp = node.world_matrix.transform_point3(local);
        state
            .camera
            .world_to_screen(wp, rect.width(), rect.height())
            .map(|sp| egui::pos2(sp.x, sp.y))
    };
    let arm_stroke = egui::Stroke::new(1.3_f32, egui::Color32::from_rgb(240, 165, 70));
    for (idx, pt) in spline.points.iter().enumerate() {
        let is_knot_sel = state.selected_curve_knot == Some(idx);
        let Some(kp) = proj(pt.position) else {
            continue;
        };
        if pt.handle_in.length_squared() > 1e-6 {
            if let Some(hp) = proj(pt.position + pt.handle_in) {
                painter.line_segment([kp, hp], arm_stroke);
                let active = is_knot_sel
                    && state.selected_curve_handle == Some(CurveHandleSelection::HandleIn);
                painter.circle_filled(
                    hp,
                    if active { 4.5 } else { 3.0 },
                    if active {
                        egui::Color32::from_rgb(80, 235, 255)
                    } else {
                        egui::Color32::from_rgb(240, 165, 70)
                    },
                );
            }
        }
        if pt.handle_out.length_squared() > 1e-6 {
            if let Some(hp) = proj(pt.position + pt.handle_out) {
                painter.line_segment([kp, hp], arm_stroke);
                let active = is_knot_sel
                    && state.selected_curve_handle == Some(CurveHandleSelection::HandleOut);
                painter.circle_filled(
                    hp,
                    if active { 4.5 } else { 3.0 },
                    if active {
                        egui::Color32::from_rgb(80, 235, 255)
                    } else {
                        egui::Color32::from_rgb(240, 165, 70)
                    },
                );
            }
        }
        let knot_active = is_knot_sel
            && matches!(
                state.selected_curve_handle,
                None | Some(CurveHandleSelection::Knot)
            );
        painter.circle_filled(
            kp,
            if knot_active { 5.5 } else { 3.8 },
            if knot_active {
                egui::Color32::from_rgb(255, 230, 80)
            } else {
                egui::Color32::WHITE
            },
        );
    }
}
