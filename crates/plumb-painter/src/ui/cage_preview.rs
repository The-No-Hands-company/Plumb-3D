//! Interactive translucent baking cage preview overlay for high→low normal baking.

use app::state::AppState;

use crate::painter_state::with_session;

/// Draws a live translucent cage wireframe hint showing the active `cage_distance` envelope.
pub(super) fn draw_cage_preview_overlay(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let screen = ctx.screen_rect();

    with_session(|session| {
        if !session.show_cage_preview {
            return;
        }
        let cage = session.cage_distance.clamp(0.01, 2.0);
        let pad = (cage * 160.0).clamp(16.0, 200.0);
        let center = screen.center();
        let half = (screen.height().min(screen.width()) * 0.22 + pad * 0.35).max(48.0);
        let rect = egui::Rect::from_center_size(center, egui::vec2(half * 2.0, half * 2.0));

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("plumb_painter_cage_preview"),
        ));
        let stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(90, 220, 255, 165));
        painter.rect_stroke(rect, egui::Rounding::same(3.0), stroke);
        // Inner reference box illustrating base low-poly surface
        let inner = rect.shrink(pad * 0.25);
        painter.rect_stroke(
            inner,
            egui::Rounding::same(2.0),
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 190, 80, 120)),
        );
        painter.text(
            rect.center_top() + egui::vec2(0.0, -14.0),
            egui::Align2::CENTER_CENTER,
            format!("BAKE CAGE +{cage:.2}m"),
            egui::FontId::proportional(11.5),
            egui::Color32::from_rgba_unmultiplied(120, 230, 255, 220),
        );
    });
}
