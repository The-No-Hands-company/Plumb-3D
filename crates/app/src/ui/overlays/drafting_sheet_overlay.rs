//! 2D Viewport Overlay for Technical Engineering Drawing Sheets & Orthographic Views (HLR).
//!
//! Visualizes production drafting sheets (ISO A4/A3/A2 & ANSI A/B/C) directly over the viewport:
//! - Multi-view orthographic layout (Front, Top, Right, Isometric)
//! - Hidden Line Removal (HLR): visible contours in solid bright white, interior hidden edges in dashed slate
//! - Engineering sheet double border frame with standard Title Block (Title, Part No, Scale, Projection)
//! - Linear dimension calipers and ASME Y14.5 / ISO 1101 projection standards

use crate::state::AppState;
use core_math::Vec2;
use geo_kernel::{HlrLineStyle, ProjectionStandard};

pub fn render(state: &mut AppState) {
    if !state.show_drawing_sheet {
        return;
    }

    let sheet = match state.active_drawing_sheet.as_ref() {
        Some(s) => s,
        None => return,
    };

    let screen_w = state.surface_config.width as f32;
    let screen_h = state.surface_config.height as f32;

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cad_drafting_sheet_overlay"),
    ));

    // 1. Compute Sheet Canvas Aspect Ratio & Positioning
    let (sheet_w_mm, sheet_h_mm) = sheet.format.dimensions_mm();
    let aspect_ratio = (sheet_w_mm / sheet_h_mm.max(1.0)).max(0.5);

    let canvas_w = 380.0_f32;
    let canvas_h = canvas_w / aspect_ratio;
    let canvas_margin = 24.0_f32;

    let sheet_rect = egui::Rect::from_min_size(
        egui::pos2(
            screen_w - canvas_w - canvas_margin,
            screen_h - canvas_h - canvas_margin,
        ),
        egui::vec2(canvas_w, canvas_h),
    );

    // Dark technical blueprint background
    painter.rect_filled(
        sheet_rect,
        4.0,
        egui::Color32::from_rgba_premultiplied(15, 23, 42, 240),
    );
    // Outer border frame
    painter.rect_stroke(
        sheet_rect,
        4.0,
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(56, 189, 248)),
    );

    // Inner margin border (DIN / ISO drafting standard)
    let inner_margin = 7.0_f32;
    let inner_rect = sheet_rect.shrink(inner_margin);
    painter.rect_stroke(
        inner_rect,
        2.0,
        egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(56, 189, 248)),
    );

    // 2. Coordinate Mapping from Sheet Space (mm) to Screen Space
    let scale_x = inner_rect.width() / sheet_w_mm;
    let scale_y = inner_rect.height() / sheet_h_mm;
    let mm_to_px = scale_x.min(scale_y);

    let to_screen = |p_mm: Vec2| -> egui::Pos2 {
        egui::pos2(
            inner_rect.min.x + p_mm.x * mm_to_px,
            inner_rect.max.y - p_mm.y * mm_to_px,
        )
    };

    // 3. Title Block in Bottom-Right Corner
    let tb_w = 120.0_f32;
    let tb_h = 36.0_f32;
    let tb_rect = egui::Rect::from_min_size(
        inner_rect.max - egui::vec2(tb_w, tb_h),
        egui::vec2(tb_w, tb_h),
    );

    painter.rect_filled(
        tb_rect,
        0.0,
        egui::Color32::from_rgba_premultiplied(30, 41, 59, 230),
    );
    painter.rect_stroke(
        tb_rect,
        0.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248)),
    );

    let proj_label = match sheet.title_block.projection {
        ProjectionStandard::ThirdAngle => "THIRD ANGLE (ANSI)",
        ProjectionStandard::FirstAngle => "FIRST ANGLE (ISO)",
    };

    painter.text(
        tb_rect.min + egui::vec2(6.0, 4.0),
        egui::Align2::LEFT_TOP,
        &sheet.title_block.title,
        egui::FontId::proportional(9.0),
        egui::Color32::from_rgb(248, 250, 252),
    );

    painter.text(
        tb_rect.min + egui::vec2(6.0, 16.0),
        egui::Align2::LEFT_TOP,
        format!("{:?}: {}", sheet.format, sheet.title_block.drawing_number),
        egui::FontId::monospace(8.0),
        egui::Color32::from_rgb(148, 163, 184),
    );

    painter.text(
        tb_rect.min + egui::vec2(6.0, 26.0),
        egui::Align2::LEFT_TOP,
        proj_label,
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(56, 189, 248),
    );

    // 4. Render Projected Drawing Views & Hidden Line Removal (HLR) Segments
    for view in &sheet.views {
        let v_center_screen = to_screen(view.center);

        // View title banner
        painter.text(
            v_center_screen + egui::vec2(0.0, -inner_rect.height() * 0.16),
            egui::Align2::CENTER_CENTER,
            &view.title,
            egui::FontId::proportional(8.5),
            egui::Color32::from_rgb(125, 211, 252),
        );

        for segment in &view.segments {
            let p0_mm = view.center + segment.p0 * view.scale;
            let p1_mm = view.center + segment.p1 * view.scale;

            let s0 = to_screen(p0_mm);
            let s1 = to_screen(p1_mm);

            let (stroke_color, stroke_w) = match segment.style {
                HlrLineStyle::Visible | HlrLineStyle::Silhouette => {
                    (egui::Color32::from_rgb(248, 250, 252), 1.3_f32)
                }
                HlrLineStyle::Hidden => (
                    egui::Color32::from_rgba_premultiplied(100, 116, 139, 180),
                    0.9_f32,
                ),
                HlrLineStyle::Centerline => (egui::Color32::from_rgb(56, 189, 248), 1.0_f32),
            };

            painter.line_segment([s0, s1], egui::Stroke::new(stroke_w, stroke_color));
        }
    }

    // 5. Render Linear Dimension Annotations
    for dim in &sheet.dimensions {
        let p0 = to_screen(dim.p1);
        let p1 = to_screen(dim.p2);

        painter.line_segment(
            [p0, p1],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(251, 191, 36)),
        );

        let mid = (p0.to_vec2() + p1.to_vec2()) * 0.5_f32;
        let dim_text = format!("{:.1}{}", dim.nominal, dim.suffix);
        painter.text(
            egui::pos2(mid.x, mid.y - 6.0),
            egui::Align2::CENTER_CENTER,
            dim_text,
            egui::FontId::monospace(8.0),
            egui::Color32::from_rgb(253, 224, 71),
        );
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::{DrawingSheet, ProjectionStandard, SheetFormat};

    #[test]
    fn test_drawing_sheet_dimensions_and_projection() {
        let sheet = DrawingSheet::new(SheetFormat::IsoA3, ProjectionStandard::ThirdAngle);
        let (w, h) = sheet.format.dimensions_mm();
        assert_eq!(w, 420.0);
        assert_eq!(h, 297.0);
        assert_eq!(sheet.title_block.projection, ProjectionStandard::ThirdAngle);
        assert!(sheet.views.is_empty());
    }

    #[test]
    fn test_ansi_sheet_format_dimensions() {
        let sheet = DrawingSheet::new(SheetFormat::AnsiA, ProjectionStandard::ThirdAngle);
        let (w, h) = sheet.format.dimensions_mm();
        assert!((w - 279.4).abs() < 1e-1);
        assert!((h - 215.9).abs() < 1e-1);
    }
}
