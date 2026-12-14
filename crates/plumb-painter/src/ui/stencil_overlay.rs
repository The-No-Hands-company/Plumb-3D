//! Interactive draggable & scalable view-space Stencil / Decal overlay over the 3D viewport.

use app::state::AppState;

use crate::painter_state::with_session;

/// Renders a translucent viewport-space stencil preview that can be dragged and scaled directly.
pub(super) fn draw_stencil_overlay(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let screen = ctx.screen_rect();

    with_session(|session| {
        let Some(ref mut stencil) = session.stencil else {
            return;
        };
        if !session.show_stencil_overlay {
            return;
        }
        let side = (screen.height().min(screen.width()) * 0.42 * stencil.scale.clamp(0.15, 2.0))
            .max(64.0);
        let center = egui::pos2(
            screen.left() + stencil.offset_u * screen.width(),
            screen.top() + stencil.offset_v * screen.height(),
        );
        let rect = egui::Rect::from_center_size(center, egui::vec2(side, side));

        egui::Area::new(egui::Id::new("plumb_painter_stencil_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(&ctx, |ui| {
                let (resp, painter) =
                    ui.allocate_painter(rect.size(), egui::Sense::click_and_drag());
                if resp.dragged() {
                    let delta = resp.drag_delta();
                    stencil.offset_u =
                        (stencil.offset_u + delta.x / screen.width().max(1.0)).clamp(0.0, 1.0);
                    stencil.offset_v =
                        (stencil.offset_v + delta.y / screen.height().max(1.0)).clamp(0.0, 1.0);
                }
                if resp.hovered() {
                    let scroll = ui.input(|i| i.raw_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        stencil.scale = (stencil.scale + scroll * 0.0015).clamp(0.08, 1.5);
                    }
                }
                let alpha = (stencil.opacity.clamp(0.05, 1.0) * 145.0).round() as u8;
                painter.rect_filled(
                    resp.rect,
                    egui::Rounding::same(4.0),
                    egui::Color32::from_rgba_unmultiplied(255, 200, 120, alpha / 4),
                );
                painter.rect_stroke(
                    resp.rect,
                    egui::Rounding::same(4.0),
                    egui::Stroke::new(
                        if resp.hovered() || resp.dragged() { 2.2_f32 } else { 1.5_f32 },
                        egui::Color32::from_rgba_unmultiplied(255, 185, 90, alpha),
                    ),
                );
                painter.text(
                    resp.rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("STENCIL: {}\n(Drag Move · Scroll Scale)", stencil.label),
                    egui::FontId::proportional(12.0),
                    egui::Color32::from_rgba_unmultiplied(255, 235, 195, alpha),
                );
            });
    });
}
