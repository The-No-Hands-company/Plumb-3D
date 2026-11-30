//! 2D Viewport HUD & Engineering Projection Overlay for Sheet Metal CNC Flat Patterns.
//!
//! Visualizes 2D unfolded manufacturing blanks directly over the 3D viewport:
//! - Outer laser/punch cutting perimeter contours in high-contrast cyan
//! - Press-brake bend centerlines color-coded by direction (Bend UP = Magenta, Bend DOWN = Amber)
//! - Press-brake operator callout tags with bend angle, radius, and bend allowance (BA)
//! - Bounding blank dimension calipers (Width x Length mm) and sheet thickness metadata

use crate::state::AppState;
use geo_kernel::BendDirection;

pub fn render(state: &mut AppState) {
    if !state.show_flat_pattern {
        return;
    }

    let pattern = match state.flat_pattern.as_ref() {
        Some(p) => p,
        None => return,
    };

    let screen_w = state.surface_config.width as f32;
    let screen_h = state.surface_config.height as f32;

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("sheet_metal_flat_pattern_overlay"),
    ));

    // 1. Dedicated 2D Sheet Metal Drawing Canvas in Lower-Right Viewport
    let canvas_w = 340.0_f32;
    let canvas_h = 260.0_f32;
    let canvas_margin = 24.0_f32;

    let canvas_rect = egui::Rect::from_min_size(
        egui::pos2(
            screen_w - canvas_w - canvas_margin,
            screen_h - canvas_h - canvas_margin,
        ),
        egui::vec2(canvas_w, canvas_h),
    );

    // Dark engineering blueprint background
    painter.rect_filled(
        canvas_rect,
        6.0,
        egui::Color32::from_rgba_premultiplied(15, 23, 42, 235),
    );
    painter.rect_stroke(
        canvas_rect,
        6.0,
        egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(56, 189, 248)),
    );

    // Title Block Header
    painter.text(
        canvas_rect.min + egui::vec2(12.0, 8.0),
        egui::Align2::LEFT_TOP,
        "CNC SHEET METAL FLAT PATTERN",
        egui::FontId::proportional(11.5),
        egui::Color32::from_rgb(56, 189, 248),
    );

    let (blank_w, blank_l) = pattern.blank_size();
    painter.text(
        canvas_rect.min + egui::vec2(12.0, 24.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Blank: {:.1} x {:.1} mm | T: {:.2}mm | Bends: {}",
            blank_w,
            blank_l,
            pattern.thickness,
            pattern.bend_lines.len()
        ),
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(203, 213, 225),
    );

    // 2. Compute 2D Drawing Projection Scale and Offsets
    let plot_padding = 40.0_f32;
    let plot_rect = egui::Rect::from_min_max(
        canvas_rect.min + egui::vec2(plot_padding, 48.0 + plot_padding * 0.4),
        canvas_rect.max - egui::vec2(plot_padding * 0.6, plot_padding * 0.6),
    );

    let pw = pattern.total_width.max(1.0);
    let pl = pattern.total_length.max(1.0);

    let scale_x = plot_rect.width() / pw;
    let scale_y = plot_rect.height() / pl;
    let scale = scale_x.min(scale_y);

    let drawn_w = pw * scale;
    let drawn_h = pl * scale;
    let origin_x = plot_rect.min.x + (plot_rect.width() - drawn_w) * 0.5_f32;
    let origin_y = plot_rect.min.y + (plot_rect.height() - drawn_h) * 0.5_f32;

    let to_canvas_pos = |v: core_math::Vec2| -> egui::Pos2 {
        egui::pos2(origin_x + v.x * scale, origin_y + (pl - v.y) * scale)
    };

    // 3. Draw Outer Cutting Perimeter Contour
    if pattern.outer_boundary.len() >= 2 {
        let mut contour_points = Vec::with_capacity(pattern.outer_boundary.len());
        for &pt in &pattern.outer_boundary {
            contour_points.push(to_canvas_pos(pt));
        }

        // Draw filled blank silhouette
        for i in 0..contour_points.len() {
            let p0 = contour_points[i];
            let p1 = contour_points[(i + 1) % contour_points.len()];
            painter.line_segment(
                [p0, p1],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(34, 211, 238)),
            );
        }
    }

    // 4. Draw Press-Brake Bend Lines & Operator Callout Badges
    for (b_idx, bend) in pattern.bend_lines.iter().enumerate() {
        let p_start = to_canvas_pos(bend.start);
        let p_end = to_canvas_pos(bend.end);

        let (bend_color, dir_label) = match bend.direction {
            BendDirection::Up => (egui::Color32::from_rgb(216, 180, 254), "UP"),
            BendDirection::Down => (egui::Color32::from_rgb(251, 191, 36), "DOWN"),
        };

        // Dashed bend centerline
        painter.line_segment([p_start, p_end], egui::Stroke::new(1.5_f32, bend_color));

        // Centerline end ticks
        painter.circle_filled(p_start, 2.5, bend_color);
        painter.circle_filled(p_end, 2.5, bend_color);

        // Operator Callout Tag
        let mid = (p_start.to_vec2() + p_end.to_vec2()) * 0.5_f32;
        let callout_text = format!(
            "BEND {} #{}: {:.0}° (BA={:.1})",
            dir_label,
            b_idx + 1,
            bend.angle_deg,
            bend.bend_allowance
        );

        let tag_font = egui::FontId::monospace(8.5);
        let galley = painter.layout_no_wrap(callout_text, tag_font, bend_color);

        let tag_pos = egui::pos2(mid.x, mid.y - 10.0);
        let badge_rect =
            egui::Rect::from_center_size(tag_pos, galley.size() + egui::vec2(6.0, 3.0));

        painter.rect_filled(
            badge_rect,
            2.0,
            egui::Color32::from_rgba_premultiplied(15, 23, 42, 220),
        );
        painter.rect_stroke(badge_rect, 2.0, egui::Stroke::new(0.8_f32, bend_color));
        painter.galley(
            badge_rect.min + egui::vec2(3.0, 1.5),
            galley,
            egui::Color32::WHITE,
        );
    }

    // 5. Outer Caliper Dimension Lines
    let dim_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(148, 163, 184));
    let bottom_y = origin_y + drawn_h + 14.0_f32;

    // Width Caliper Line (bottom)
    let p_w0 = egui::pos2(origin_x, bottom_y);
    let p_w1 = egui::pos2(origin_x + drawn_w, bottom_y);
    painter.line_segment([p_w0, p_w1], dim_stroke);
    painter.line_segment(
        [
            egui::pos2(origin_x, bottom_y - 3.0),
            egui::pos2(origin_x, bottom_y + 3.0),
        ],
        dim_stroke,
    );
    painter.line_segment(
        [
            egui::pos2(origin_x + drawn_w, bottom_y - 3.0),
            egui::pos2(origin_x + drawn_w, bottom_y + 3.0),
        ],
        dim_stroke,
    );

    let w_text = format!("{:.1} mm", pw);
    painter.text(
        egui::pos2(origin_x + drawn_w * 0.5, bottom_y + 8.0),
        egui::Align2::CENTER_CENTER,
        w_text,
        egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(226, 232, 240),
    );

    // Height Caliper Line (left)
    let left_x = origin_x - 14.0_f32;
    let p_h0 = egui::pos2(left_x, origin_y);
    let p_h1 = egui::pos2(left_x, origin_y + drawn_h);
    painter.line_segment([p_h0, p_h1], dim_stroke);
    painter.line_segment(
        [
            egui::pos2(left_x - 3.0, origin_y),
            egui::pos2(left_x + 3.0, origin_y),
        ],
        dim_stroke,
    );
    painter.line_segment(
        [
            egui::pos2(left_x - 3.0, origin_y + drawn_h),
            egui::pos2(left_x + 3.0, origin_y + drawn_h),
        ],
        dim_stroke,
    );

    let h_text = format!("{:.1} mm", pl);
    painter.text(
        egui::pos2(left_x - 8.0, origin_y + drawn_h * 0.5),
        egui::Align2::RIGHT_CENTER,
        h_text,
        egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(226, 232, 240),
    );
}

#[cfg(test)]
mod tests {
    use core_math::Vec2;
    use geo_kernel::{BendDirection, FlatBendLine, FlatPattern};

    #[test]
    fn test_flat_pattern_blank_size_and_bend_lines() {
        let pattern = FlatPattern {
            outer_boundary: vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(100.0, 0.0),
                Vec2::new(100.0, 80.0),
                Vec2::new(0.0, 80.0),
            ],
            bend_lines: vec![FlatBendLine {
                start: Vec2::new(25.0, 0.0),
                end: Vec2::new(25.0, 80.0),
                direction: BendDirection::Up,
                angle_deg: 90.0,
                radius: 2.0,
                bend_allowance: 3.61,
            }],
            total_width: 100.0,
            total_length: 80.0,
            thickness: 1.5,
        };

        let (w, l) = pattern.blank_size();
        assert_eq!(w, 100.0);
        assert_eq!(l, 80.0);
        assert_eq!(pattern.bend_lines.len(), 1);
        assert_eq!(pattern.bend_lines[0].direction, BendDirection::Up);
    }

    #[test]
    fn test_bend_line_callout_formatting() {
        let bend = FlatBendLine {
            start: Vec2::ZERO,
            end: Vec2::new(50.0, 0.0),
            direction: BendDirection::Down,
            angle_deg: 90.0,
            radius: 1.5,
            bend_allowance: 2.85,
        };

        let callout = bend.formatted_callout();
        assert!(callout.contains("BEND Down 90.0°"));
        assert!(callout.contains("BA=2.85"));
    }
}
