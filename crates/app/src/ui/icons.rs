//! Pure Vector GUI Icons for Plumb 3D Viewport & Toolbars.
//!
//! Renders crisp, DPI-independent vector graphics directly onto egui's painter.
//! Bypasses font glyph fallbacks entirely, ensuring zero missing-character tofu boxes
//! on any platform or display configuration.

use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Response, Rounding, Stroke, Ui};

/// Recognizable vector icon types for 3D modeling and CAD navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconType {
    Translate,
    Rotate,
    Scale,
    Vertex,
    Edge,
    Face,
    Wireframe,
    Combs,
    Grid,
    Workplane,
    Symmetrize,
    Snap,
    SurfaceSnap,
    SelectBox,
    Duplicate,
    DropGround,
    Trash,
    Extrude,
    Inset,
    Bevel,
    LoopCut,
    Knife,
    Bridge,
    Merge,
    Dissolve,
    Flip,
    Separate,
    Shell,
    PushPull,
}

/// Draws an icon of `IconType` centered at point `c` with the specified `color`.
pub fn draw_icon(painter: &Painter, c: Pos2, icon: IconType, color: Color32) {
    let stroke = Stroke::new(1.4_f32, color);
    let faint_stroke = Stroke::new(1.0_f32, color.gamma_multiply(0.4));

    match icon {
        IconType::Translate => {
            // 4-way translation cross with arrowheads
            painter.line_segment([pos2(c.x - 5.5, c.y), pos2(c.x + 5.5, c.y)], stroke);
            painter.line_segment([pos2(c.x, c.y - 5.5), pos2(c.x, c.y + 5.5)], stroke);
            // Arrowheads
            painter.line_segment([pos2(c.x - 3.5, c.y - 2.0), pos2(c.x - 5.5, c.y)], stroke);
            painter.line_segment([pos2(c.x - 3.5, c.y + 2.0), pos2(c.x - 5.5, c.y)], stroke);
            painter.line_segment([pos2(c.x + 3.5, c.y - 2.0), pos2(c.x + 5.5, c.y)], stroke);
            painter.line_segment([pos2(c.x + 3.5, c.y + 2.0), pos2(c.x + 5.5, c.y)], stroke);
            painter.line_segment([pos2(c.x - 2.0, c.y - 3.5), pos2(c.x, c.y - 5.5)], stroke);
            painter.line_segment([pos2(c.x + 2.0, c.y - 3.5), pos2(c.x, c.y - 5.5)], stroke);
            painter.line_segment([pos2(c.x - 2.0, c.y + 3.5), pos2(c.x, c.y + 5.5)], stroke);
            painter.line_segment([pos2(c.x + 2.0, c.y + 3.5), pos2(c.x, c.y + 5.5)], stroke);
        }
        IconType::Rotate => {
            // Clockwise rotation arc (~270 degrees)
            let r = 4.5_f32;
            let steps = 7;
            let start_ang = -std::f32::consts::FRAC_PI_3;
            let end_ang = start_ang + std::f32::consts::PI * 1.55;
            for i in 0..steps {
                let a0 = start_ang + (end_ang - start_ang) * (i as f32 / steps as f32);
                let a1 = start_ang + (end_ang - start_ang) * ((i + 1) as f32 / steps as f32);
                let p0 = pos2(c.x + r * a0.cos(), c.y + r * a0.sin());
                let p1 = pos2(c.x + r * a1.cos(), c.y + r * a1.sin());
                painter.line_segment([p0, p1], stroke);
            }
            // Arrowhead at start
            let tip = pos2(c.x + r * start_ang.cos(), c.y + r * start_ang.sin());
            painter.line_segment([pos2(tip.x - 3.0, tip.y), tip], stroke);
            painter.line_segment([pos2(tip.x + 0.5, tip.y + 3.0), tip], stroke);
        }
        IconType::Scale => {
            // Inner small anchor box, diagonal guide, outer expansion box
            let min_box =
                Rect::from_min_max(pos2(c.x - 5.5, c.y + 1.5), pos2(c.x - 2.0, c.y + 5.0));
            painter.rect_filled(min_box, Rounding::ZERO, color.gamma_multiply(0.6));
            painter.rect_stroke(min_box, Rounding::ZERO, stroke);

            let max_box =
                Rect::from_min_max(pos2(c.x + 1.0, c.y - 5.0), pos2(c.x + 5.5, c.y - 0.5));
            painter.rect_filled(max_box, Rounding::ZERO, color.gamma_multiply(0.2));
            painter.rect_stroke(max_box, Rounding::ZERO, stroke);

            painter.line_segment(
                [pos2(c.x - 2.0, c.y + 1.5), pos2(c.x + 1.0, c.y - 0.5)],
                faint_stroke,
            );
        }
        IconType::Vertex => {
            // Connected wireframe edges with bright highlighted central vertex
            painter.line_segment([pos2(c.x - 5.0, c.y + 4.0), c], faint_stroke);
            painter.line_segment([c, pos2(c.x + 5.0, c.y + 4.0)], faint_stroke);
            painter.line_segment([c, pos2(c.x, c.y - 5.0)], faint_stroke);
            painter.circle_filled(c, 2.8, color);
        }
        IconType::Edge => {
            // Highlighted polygon boundary edge with two vertices
            let p0 = pos2(c.x - 5.0, c.y + 4.0);
            let p1 = pos2(c.x + 5.0, c.y - 4.0);
            painter.line_segment([p0, p1], Stroke::new(2.2_f32, color));
            painter.circle_filled(p0, 1.8, color);
            painter.circle_filled(p1, 1.8, color);
        }
        IconType::Face => {
            // Isometric face polygon
            let p0 = pos2(c.x - 5.0, c.y + 3.5);
            let p1 = pos2(c.x + 2.5, c.y + 3.5);
            let p2 = pos2(c.x + 5.0, c.y - 3.5);
            let p3 = pos2(c.x - 2.5, c.y - 3.5);
            painter.line_segment([p0, p1], stroke);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p0], stroke);
            // Shaded interior
            let mid = Rect::from_center_size(c, vec2(5.0, 4.0));
            painter.rect_filled(mid, Rounding::ZERO, color.gamma_multiply(0.4));
        }
        IconType::Wireframe => {
            // Isometric wireframe box
            let top_c = pos2(c.x, c.y - 1.5);
            let t0 = pos2(top_c.x, top_c.y - 4.0);
            let t1 = pos2(top_c.x + 4.5, top_c.y - 1.5);
            let t2 = pos2(top_c.x, top_c.y + 1.0);
            let t3 = pos2(top_c.x - 4.5, top_c.y - 1.5);

            painter.line_segment([t0, t1], stroke);
            painter.line_segment([t1, t2], stroke);
            painter.line_segment([t2, t3], stroke);
            painter.line_segment([t3, t0], stroke);

            let dy = 4.5_f32;
            let b1 = pos2(t1.x, t1.y + dy);
            let b2 = pos2(t2.x, t2.y + dy);
            let b3 = pos2(t3.x, t3.y + dy);

            painter.line_segment([t1, b1], stroke);
            painter.line_segment([t2, b2], stroke);
            painter.line_segment([t3, b3], stroke);
            painter.line_segment([b3, b2], stroke);
            painter.line_segment([b2, b1], stroke);
        }
        IconType::Combs => {
            // Curvature comb arc with porcupine needles
            let arc_p0 = pos2(c.x - 5.5, c.y + 3.0);
            let arc_p1 = pos2(c.x, c.y + 1.5);
            let arc_p2 = pos2(c.x + 5.5, c.y + 3.0);
            painter.line_segment([arc_p0, arc_p1], stroke);
            painter.line_segment([arc_p1, arc_p2], stroke);

            // Needles
            painter.line_segment(
                [pos2(c.x - 4.0, c.y + 2.2), pos2(c.x - 5.0, c.y - 2.0)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - 1.5, c.y + 1.6), pos2(c.x - 2.0, c.y - 4.5)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + 1.5, c.y + 1.6), pos2(c.x + 2.0, c.y - 4.5)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + 4.0, c.y + 2.2), pos2(c.x + 5.0, c.y - 2.0)],
                stroke,
            );
        }
        IconType::Grid => {
            // 2x2 grid cross
            painter.line_segment(
                [pos2(c.x - 2.2, c.y - 5.0), pos2(c.x - 2.2, c.y + 5.0)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + 2.2, c.y - 5.0), pos2(c.x + 2.2, c.y + 5.0)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - 5.0, c.y - 2.2), pos2(c.x + 5.0, c.y - 2.2)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - 5.0, c.y + 2.2), pos2(c.x + 5.0, c.y + 2.2)],
                stroke,
            );
        }
        IconType::Workplane => {
            // Perspective CAD workplane sheet with normal pin
            let p0 = pos2(c.x - 5.0, c.y + 3.0);
            let p1 = pos2(c.x + 2.0, c.y + 3.0);
            let p2 = pos2(c.x + 5.0, c.y - 2.5);
            let p3 = pos2(c.x - 2.0, c.y - 2.5);
            painter.line_segment([p0, p1], stroke);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p0], stroke);
            // Normal arrow
            painter.line_segment([c, pos2(c.x, c.y - 5.5)], stroke);
            painter.line_segment([pos2(c.x - 1.5, c.y - 4.0), pos2(c.x, c.y - 5.5)], stroke);
            painter.line_segment([pos2(c.x + 1.5, c.y - 4.0), pos2(c.x, c.y - 5.5)], stroke);
        }
        IconType::Symmetrize => {
            // Mirror centerline and two opposing triangles
            painter.line_segment([pos2(c.x, c.y - 5.5), pos2(c.x, c.y + 5.5)], faint_stroke);
            // Left triangle
            painter.line_segment([pos2(c.x - 4.5, c.y), pos2(c.x - 1.5, c.y - 3.5)], stroke);
            painter.line_segment(
                [pos2(c.x - 1.5, c.y - 3.5), pos2(c.x - 1.5, c.y + 3.5)],
                stroke,
            );
            painter.line_segment([pos2(c.x - 1.5, c.y + 3.5), pos2(c.x - 4.5, c.y)], stroke);
            // Right triangle
            painter.line_segment([pos2(c.x + 4.5, c.y), pos2(c.x + 1.5, c.y - 3.5)], stroke);
            painter.line_segment(
                [pos2(c.x + 1.5, c.y - 3.5), pos2(c.x + 1.5, c.y + 3.5)],
                stroke,
            );
            painter.line_segment([pos2(c.x + 1.5, c.y + 3.5), pos2(c.x + 4.5, c.y)], stroke);
        }
        IconType::Snap => {
            // Horseshoe magnet
            let left_x = c.x - 3.5;
            let right_x = c.x + 3.5;
            let top_y = c.y - 4.5;
            let bot_y = c.y + 1.0;
            painter.line_segment([pos2(left_x, top_y), pos2(left_x, bot_y)], stroke);
            painter.line_segment([pos2(right_x, top_y), pos2(right_x, bot_y)], stroke);
            painter.line_segment([pos2(left_x, bot_y), pos2(c.x, bot_y + 3.5)], stroke);
            painter.line_segment([pos2(c.x, bot_y + 3.5), pos2(right_x, bot_y)], stroke);
            // Magnet pole caps
            painter.line_segment(
                [
                    pos2(left_x - 1.0, top_y + 2.0),
                    pos2(left_x + 1.0, top_y + 2.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(right_x - 1.0, top_y + 2.0),
                    pos2(right_x + 1.0, top_y + 2.0),
                ],
                stroke,
            );
        }
        IconType::SurfaceSnap => {
            // Curved surface hull with snap indicator
            let arc_p0 = pos2(c.x - 5.5, c.y + 4.0);
            let arc_p1 = pos2(c.x + 5.5, c.y + 2.0);
            painter.line_segment([arc_p0, arc_p1], stroke);
            // Floating point with drop line to surface
            let pt = pos2(c.x, c.y - 2.5);
            painter.circle_filled(pt, 2.0, color);
            painter.line_segment([pt, pos2(c.x, c.y + 3.0)], faint_stroke);
        }
        IconType::SelectBox => {
            let r = Rect::from_center_size(c, vec2(9.0, 9.0));
            painter.rect_stroke(r, Rounding::same(1.0), faint_stroke);
            painter.circle_filled(r.min, 1.5, color);
            painter.circle_filled(r.max, 1.5, color);
        }
        IconType::Duplicate => {
            let r1 = Rect::from_min_size(pos2(c.x - 5.0, c.y - 2.0), vec2(6.5, 6.5));
            let r2 = Rect::from_min_size(pos2(c.x - 1.5, c.y - 5.0), vec2(6.5, 6.5));
            painter.rect_stroke(r1, Rounding::ZERO, faint_stroke);
            painter.rect_stroke(r2, Rounding::ZERO, stroke);
        }
        IconType::DropGround => {
            painter.line_segment([pos2(c.x - 5.5, c.y + 4.5), pos2(c.x + 5.5, c.y + 4.5)], stroke);
            painter.line_segment([pos2(c.x, c.y - 5.0), pos2(c.x, c.y + 2.5)], stroke);
            painter.line_segment([pos2(c.x - 2.5, c.y), pos2(c.x, c.y + 2.5)], stroke);
            painter.line_segment([pos2(c.x + 2.5, c.y), pos2(c.x, c.y + 2.5)], stroke);
        }
        IconType::Trash => {
            painter.line_segment([pos2(c.x - 4.5, c.y - 3.5), pos2(c.x + 4.5, c.y - 3.5)], stroke);
            painter.rect_stroke(
                Rect::from_min_max(pos2(c.x - 3.5, c.y - 3.5), pos2(c.x + 3.5, c.y + 5.0)),
                Rounding::same(1.0),
                stroke,
            );
        }
        IconType::Extrude => {
            let base = Rect::from_min_max(pos2(c.x - 4.5, c.y + 1.0), pos2(c.x + 4.5, c.y + 5.0));
            painter.rect_stroke(base, Rounding::ZERO, faint_stroke);
            painter.line_segment([pos2(c.x, c.y + 1.0), pos2(c.x, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x - 2.5, c.y - 2.5), pos2(c.x, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x + 2.5, c.y - 2.5), pos2(c.x, c.y - 5.0)], stroke);
        }
        IconType::Inset => {
            let outer = Rect::from_center_size(c, vec2(10.0, 10.0));
            let inner = Rect::from_center_size(c, vec2(4.5, 4.5));
            painter.rect_stroke(outer, Rounding::ZERO, faint_stroke);
            painter.rect_stroke(inner, Rounding::ZERO, stroke);
        }
        IconType::Bevel => {
            painter.line_segment([pos2(c.x - 5.0, c.y + 4.5), pos2(c.x - 5.0, c.y - 1.5)], stroke);
            painter.line_segment([pos2(c.x - 5.0, c.y - 1.5), pos2(c.x + 1.5, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x + 1.5, c.y - 5.0), pos2(c.x + 5.0, c.y - 5.0)], stroke);
        }
        IconType::LoopCut => {
            let r = Rect::from_center_size(c, vec2(9.0, 9.0));
            painter.rect_stroke(r, Rounding::ZERO, faint_stroke);
            painter.line_segment([pos2(c.x, c.y - 5.5), pos2(c.x, c.y + 5.5)], stroke);
        }
        IconType::Knife => {
            painter.line_segment([pos2(c.x - 4.5, c.y + 4.5), pos2(c.x + 4.5, c.y - 4.5)], stroke);
            painter.circle_filled(pos2(c.x - 4.5, c.y + 4.5), 1.5, color);
        }
        IconType::Bridge => {
            painter.line_segment([pos2(c.x - 5.0, c.y - 4.0), pos2(c.x - 5.0, c.y + 4.0)], stroke);
            painter.line_segment([pos2(c.x + 5.0, c.y - 4.0), pos2(c.x + 5.0, c.y + 4.0)], stroke);
            painter.line_segment([pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)], stroke);
        }
        IconType::Merge => {
            painter.line_segment([pos2(c.x - 5.0, c.y - 4.0), pos2(c.x, c.y)], stroke);
            painter.line_segment([pos2(c.x + 5.0, c.y + 4.0), pos2(c.x, c.y)], stroke);
            painter.circle_filled(c, 2.0, color);
        }
        IconType::Dissolve => {
            painter.line_segment([pos2(c.x - 4.0, c.y - 4.0), pos2(c.x + 4.0, c.y + 4.0)], stroke);
            painter.line_segment([pos2(c.x + 4.0, c.y - 4.0), pos2(c.x - 4.0, c.y + 4.0)], stroke);
        }
        IconType::Flip => {
            painter.line_segment([pos2(c.x - 4.5, c.y), pos2(c.x + 4.5, c.y)], faint_stroke);
            painter.line_segment([pos2(c.x, c.y - 5.0), pos2(c.x, c.y + 5.0)], stroke);
            painter.line_segment([pos2(c.x - 2.0, c.y - 3.0), pos2(c.x, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x + 2.0, c.y - 3.0), pos2(c.x, c.y - 5.0)], stroke);
        }
        IconType::Separate => {
            let l = Rect::from_min_size(pos2(c.x - 5.5, c.y - 3.0), vec2(4.0, 6.0));
            let r = Rect::from_min_size(pos2(c.x + 1.5, c.y - 3.0), vec2(4.0, 6.0));
            painter.rect_stroke(l, Rounding::ZERO, stroke);
            painter.rect_stroke(r, Rounding::ZERO, stroke);
        }
        IconType::Shell => {
            let outer = Rect::from_center_size(c, vec2(10.0, 10.0));
            let inner = Rect::from_center_size(c, vec2(6.0, 6.0));
            painter.rect_stroke(outer, Rounding::ZERO, stroke);
            painter.rect_stroke(inner, Rounding::ZERO, stroke);
        }
        IconType::PushPull => {
            let f = Rect::from_center_size(pos2(c.x, c.y + 2.0), vec2(8.0, 4.0));
            painter.rect_filled(f, Rounding::ZERO, color.gamma_multiply(0.35));
            painter.rect_stroke(f, Rounding::ZERO, stroke);
            painter.line_segment([pos2(c.x, c.y + 1.0), pos2(c.x, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x - 2.0, c.y - 3.0), pos2(c.x, c.y - 5.0)], stroke);
            painter.line_segment([pos2(c.x + 2.0, c.y - 3.0), pos2(c.x, c.y - 5.0)], stroke);
        }
    }
}

fn button_fg_color(ui: &Ui, response: &Response, selected: bool) -> Color32 {
    if selected {
        ui.visuals().strong_text_color()
    } else if response.hovered() {
        ui.visuals().text_color()
    } else {
        ui.visuals().widgets.inactive.fg_stroke.color
    }
}

/// Renders a dedicated square icon toggle button.
pub fn icon_button(ui: &mut Ui, icon: IconType, selected: bool, tooltip: &str) -> Response {
    let size = vec2(22.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.rounding,
            visuals.bg_fill,
            visuals.bg_stroke,
        );
        let fg_color = button_fg_color(ui, &response, selected);
        draw_icon(ui.painter(), rect.center(), icon, fg_color);
    }
    response.on_hover_text(tooltip)
}

/// Renders a compact horizontal button combining a vector icon and a short text label.
pub fn icon_text_button(
    ui: &mut Ui,
    icon: IconType,
    label: &str,
    selected: bool,
    tooltip: &str,
) -> Response {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id, Color32::WHITE);
    let text_w = galley.size().x;
    let width = 16.0 + 4.0 + text_w + 10.0;
    let size = vec2(width, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.rounding,
            visuals.bg_fill,
            visuals.bg_stroke,
        );

        let fg_color = button_fg_color(ui, &response, selected);

        // Draw icon on the left
        let icon_c = pos2(rect.min.x + 10.0, rect.center().y);
        draw_icon(ui.painter(), icon_c, icon, fg_color);

        // Draw label text
        let text_pos = pos2(rect.min.x + 18.0, rect.center().y - galley.size().y * 0.5);
        ui.painter().text(
            text_pos,
            egui::Align2::LEFT_TOP,
            label,
            egui::TextStyle::Button.resolve(ui.style()),
            fg_color,
        );
    }
    response.on_hover_text(tooltip)
}

/// Renders a full-width left-tool-strip button with a crisp vector icon + label.
pub fn icon_strip_button(
    ui: &mut Ui,
    width: f32,
    icon: IconType,
    label: &str,
    selected: bool,
    tooltip: &str,
) -> Response {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id.clone(), Color32::WHITE);
    let size = vec2(width.max(78.0), 21.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.rounding,
            visuals.bg_fill,
            visuals.bg_stroke,
        );
        if selected {
            let bar = Rect::from_min_max(
                pos2(rect.min.x + 1.5, rect.min.y + 3.0),
                pos2(rect.min.x + 4.0, rect.max.y - 3.0),
            );
            ui.painter().rect_filled(
                bar,
                Rounding::same(1.0),
                ui.visuals().selection.stroke.color,
            );
        }
        let fg_color = button_fg_color(ui, &response, selected);
        let icon_c = pos2(rect.min.x + 12.0, rect.center().y);
        draw_icon(ui.painter(), icon_c, icon, fg_color);
        let text_pos = pos2(rect.min.x + 22.0, rect.center().y - galley.size().y * 0.5);
        ui.painter().text(
            text_pos,
            egui::Align2::LEFT_TOP,
            label,
            font_id,
            fg_color,
        );
    }
    response.on_hover_text(tooltip)
}

/// Compact 28×28 icon-only button with tooltip. Use instead of `icon_strip_button`
/// when vertical space is at a premium — lay out 3 per row with `ui.horizontal_wrapped`.
pub fn icon_only_button(
    ui: &mut Ui,
    icon: IconType,
    selected: bool,
    tooltip: &str,
) -> Response {
    let size = vec2(28.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(rect, visuals.rounding, visuals.bg_fill, visuals.bg_stroke);
        if selected {
            let bar = Rect::from_min_max(
                pos2(rect.min.x + 1.5, rect.min.y + 3.0),
                pos2(rect.min.x + 4.0, rect.max.y - 3.0),
            );
            ui.painter()
                .rect_filled(bar, Rounding::same(1.0), ui.visuals().selection.stroke.color);
        }
        let fg = button_fg_color(ui, &response, selected);
        draw_icon(ui.painter(), rect.center(), icon, fg);
    }
    response.on_hover_text(tooltip)
}
