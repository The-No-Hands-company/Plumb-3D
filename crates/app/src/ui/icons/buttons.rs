//! Toolbar and strip icon button widgets.

use super::glyphs::{draw_icon, IconType};
use egui::{pos2, vec2, Color32, Rect, Response, Rounding, Ui};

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
