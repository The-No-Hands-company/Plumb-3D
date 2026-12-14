//! Live 3D polyline & anchor-point preview overlay for Curve / Path Brush strokes.

use app::state::AppState;
use core_math::Vec4;

use crate::painter_state::with_session;

/// Projects `session.curve_points` through `state.camera` as a glowing 3D polyline overlay.
pub(super) fn draw_curve_preview_overlay(state: &mut AppState) {
    let (curve_mode, pts) = with_session(|s| (s.curve_mode, s.curve_points.clone()));
    if !curve_mode || pts.is_empty() {
        return;
    }
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return;
    };

    let ctx = state.egui_ctx.clone();
    let screen = ctx.screen_rect();
    let vp = state.camera.view_projection_matrix() * node.world_matrix;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("plumb_painter_curve_overlay"),
    ));

    let project = |p: core_math::Vec3| -> Option<egui::Pos2> {
        let clip = vp * Vec4::new(p.x, p.y, p.z, 1.0);
        if clip.w <= 1e-4 {
            return None;
        }
        Some(egui::pos2(
            screen.left() + (clip.x / clip.w * 0.5 + 0.5) * screen.width(),
            screen.top() + (0.5 - clip.y / clip.w * 0.5) * screen.height(),
        ))
    };

    let projected: Vec<Option<egui::Pos2>> = pts.iter().copied().map(project).collect();
    let line_stroke = egui::Stroke::new(2.2_f32, egui::Color32::from_rgb(255, 195, 75));
    for win in projected.windows(2) {
        if let (Some(a), Some(b)) = (win[0], win[1]) {
            painter.line_segment([a, b], line_stroke);
        }
    }
    for pos in projected.into_iter().flatten() {
        painter.circle_filled(pos, 4.5, egui::Color32::from_rgb(255, 235, 130));
        painter.circle_stroke(
            pos,
            4.5,
            egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(40, 28, 12)),
        );
    }
}
