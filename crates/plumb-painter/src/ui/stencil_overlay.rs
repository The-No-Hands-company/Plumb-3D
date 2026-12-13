//! Translucent view-space Stencil / Decal overlay rendered over the 3D viewport.

use app::state::AppState;

use crate::painter_state::with_session;

/// Renders a translucent draggable stencil preview over the active 3D viewport.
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

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("plumb_painter_stencil_overlay"),
        ));
        let alpha = (stencil.opacity.clamp(0.05, 1.0) * 140.0).round() as u8;
        painter.rect_filled(
            rect,
            egui::Rounding::same(4.0),
            egui::Color32::from_rgba_unmultiplied(255, 200, 120, alpha / 4),
        );
        painter.rect_stroke(
            rect,
            egui::Rounding::same(4.0),
            egui::Stroke::new(
                1.5_f32,
                egui::Color32::from_rgba_unmultiplied(255, 185, 90, alpha),
            ),
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("STENCIL: {}", stencil.label),
            egui::FontId::proportional(13.0),
            egui::Color32::from_rgba_unmultiplied(255, 235, 195, alpha),
        );
    });
}
