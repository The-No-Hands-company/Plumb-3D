//! 3D Viewport Overlay for CNC Machining Toolpaths.
//!
//! Renders 3-axis CAM cutter trajectories directly over the 3D workpiece:
//! - Rapid positioning moves (G00) in bright yellow
//! - Linear cutting feed moves (G01) in vibrant cyan
//! - Z-axis plunge feed moves in crimson red
//! - Retract moves to clearance plane in safety orange
//! - Start / End coordinate markers and real-time machining telemetry HUD badge

use crate::state::AppState;
use geo_kernel::CncMotionType;

pub fn render(state: &mut AppState) {
    if !state.show_cam_toolpath {
        return;
    }

    let tp = match state.cam_toolpath.as_ref() {
        Some(t) if !t.points.is_empty() => t,
        _ => return,
    };

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;

    // Determine workpiece coordinate transform matrix
    let workpiece_tf = if let Some(sel_id) = state.selected_node {
        state
            .scene
            .nodes
            .get(sel_id)
            .map(|n| n.world_matrix)
            .unwrap_or(core_math::Mat4::IDENTITY)
    } else {
        core_math::Mat4::IDENTITY
    };

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cam_toolpath_overlay"),
    ));

    // 1. Draw 3D Toolpath Motion Segments
    for i in 1..tp.points.len() {
        let p_prev = &tp.points[i - 1];
        let p_curr = &tp.points[i];

        let w0 = workpiece_tf.transform_point3(p_prev.position);
        let w1 = workpiece_tf.transform_point3(p_curr.position);

        if let (Some(s0), Some(s1)) = (
            state.camera.world_to_screen(w0, width, height),
            state.camera.world_to_screen(w1, width, height),
        ) {
            let (stroke_color, stroke_w) = match p_curr.motion {
                CncMotionType::Rapid => (egui::Color32::from_rgb(250, 204, 21), 1.2_f32),
                CncMotionType::Retract => (egui::Color32::from_rgb(251, 146, 60), 1.5_f32),
                CncMotionType::Plunge => (egui::Color32::from_rgb(244, 63, 94), 2.4_f32),
                CncMotionType::Linear | CncMotionType::ArcCw | CncMotionType::ArcCcw => {
                    (egui::Color32::from_rgb(34, 211, 238), 2.0_f32)
                }
                _ => (egui::Color32::from_rgb(156, 163, 175), 1.0_f32),
            };

            painter.line_segment(
                [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                egui::Stroke::new(stroke_w, stroke_color),
            );
        }
    }

    // 2. Start & End Coordinate Markers
    if let Some(first) = tp.points.first() {
        let w_start = workpiece_tf.transform_point3(first.position);
        if let Some(s_start) = state.camera.world_to_screen(w_start, width, height) {
            let pos = egui::pos2(s_start.x, s_start.y);
            painter.circle_filled(pos, 5.0, egui::Color32::from_rgb(34, 197, 94));
            painter.circle_stroke(
                pos,
                6.5,
                egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
            );
            painter.text(
                pos + egui::vec2(8.0, -4.0),
                egui::Align2::LEFT_CENTER,
                "START (WCS G54)",
                egui::FontId::monospace(10.0),
                egui::Color32::from_rgb(134, 239, 172),
            );
        }
    }

    if let Some(last) = tp.points.last() {
        let w_end = workpiece_tf.transform_point3(last.position);
        if let Some(s_end) = state.camera.world_to_screen(w_end, width, height) {
            let pos = egui::pos2(s_end.x, s_end.y);
            painter.circle_filled(pos, 4.5, egui::Color32::from_rgb(239, 68, 68));
            painter.circle_stroke(
                pos,
                6.0,
                egui::Stroke::new(1.2_f32, egui::Color32::WHITE),
            );
            painter.text(
                pos + egui::vec2(8.0, -4.0),
                egui::Align2::LEFT_CENTER,
                "END (M30)",
                egui::FontId::monospace(10.0),
                egui::Color32::from_rgb(252, 165, 165),
            );
        }
    }

    // 3. Floating CAM Machining Telemetry HUD Badge
    let hud_rect = egui::Rect::from_min_size(
        egui::pos2(72.0, 48.0),
        egui::vec2(340.0, 52.0),
    );

    painter.rect_filled(
        hud_rect,
        6.0,
        egui::Color32::from_rgba_premultiplied(17, 24, 39, 220),
    );
    painter.rect_stroke(
        hud_rect,
        6.0,
        egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(6, 182, 212)),
    );

    let op_label = match tp.op_type {
        geo_kernel::CamOperationType::Facing => "Facing Pass",
        geo_kernel::CamOperationType::AdaptiveRoughing => "Adaptive Roughing",
        geo_kernel::CamOperationType::Parallel3DSurfacing => "3D Parallel Surfacing",
        geo_kernel::CamOperationType::PeckDrilling => "Peck Drilling",
    };

    painter.text(
        hud_rect.min + egui::vec2(10.0, 8.0),
        egui::Align2::LEFT_TOP,
        format!(
            "CNC CAM | {} | Tool: {} (Ø{:.1}mm)",
            op_label, tp.tool.name, tp.tool.diameter
        ),
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(103, 232, 249),
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 28.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Points: {} | Cut: {:.1}m | Rapid: {:.1}m | Time: {:.1}m",
            tp.points.len(),
            tp.total_cutting_distance_mm / 1000.0,
            tp.total_rapid_distance_mm / 1000.0,
            tp.total_time_secs() / 60.0
        ),
        egui::FontId::monospace(10.5),
        egui::Color32::from_rgb(209, 213, 219),
    );
}
