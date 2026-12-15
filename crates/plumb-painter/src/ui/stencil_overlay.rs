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
        let key = format!("{}_{}x{}", stencil.label, stencil.image.width, stencil.image.height);
        let needs_upload = session
            .extra_shelf
            .stencil_preview
            .as_ref()
            .is_none_or(|(k, _)| k != &key);
        if needs_upload && stencil.image.width > 0 && stencil.image.height > 0 {
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [stencil.image.width, stencil.image.height],
                stencil.image.as_rgba8_slice(),
            );
            let handle = ctx.load_texture(
                format!("stencil_preview_{key}"),
                img,
                egui::TextureOptions::LINEAR,
            );
            session.extra_shelf.stencil_preview = Some((key, handle));
        }
        let preview_tex_id = session.extra_shelf.stencil_preview.as_ref().map(|(_, h)| h.id());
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
                    let shift = ui.input(|i| i.modifiers.shift);
                    let r_held = ui.input(|i| i.key_down(egui::Key::R));
                    let s_held = ui.input(|i| i.key_down(egui::Key::S));
                    if shift || r_held {
                        stencil.rotation_rad += delta.x * 0.012;
                    } else if s_held {
                        stencil.scale = (stencil.scale + (delta.x - delta.y) * 0.003).clamp(0.08, 1.8);
                    } else {
                        stencil.offset_u =
                            (stencil.offset_u + delta.x / screen.width().max(1.0)).clamp(0.0, 1.0);
                        stencil.offset_v =
                            (stencil.offset_v + delta.y / screen.height().max(1.0)).clamp(0.0, 1.0);
                    }
                }
                if resp.hovered() {
                    let scroll = ui.input(|i| i.raw_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        stencil.scale = (stencil.scale + scroll * 0.0015).clamp(0.08, 1.8);
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::OpenBracket)) {
                        stencil.opacity = (stencil.opacity - 0.1).clamp(0.05, 1.0);
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::CloseBracket)) {
                        stencil.opacity = (stencil.opacity + 0.1).clamp(0.05, 1.0);
                    }
                }
                let alpha = (stencil.opacity.clamp(0.05, 1.0) * 145.0).round() as u8;
                if let Some(tex_id) = preview_tex_id {
                    let c = resp.rect.center();
                    let half = side * 0.46;
                    let (sin_r, cos_r) = stencil.rotation_rad.sin_cos();
                    let rot_pt = |dx: f32, dy: f32| {
                        egui::pos2(c.x + dx * cos_r - dy * sin_r, c.y + dx * sin_r + dy * cos_r)
                    };
                    let img_alpha = (stencil.opacity.clamp(0.05, 1.0) * 225.0).round() as u8;
                    let tint = egui::Color32::from_rgba_unmultiplied(255, 255, 255, img_alpha);
                    let mut mesh = egui::Mesh::with_texture(tex_id);
                    mesh.vertices = vec![
                        egui::epaint::Vertex { pos: rot_pt(-half, -half), uv: egui::pos2(0.0, 0.0), color: tint },
                        egui::epaint::Vertex { pos: rot_pt(half, -half), uv: egui::pos2(1.0, 0.0), color: tint },
                        egui::epaint::Vertex { pos: rot_pt(half, half), uv: egui::pos2(1.0, 1.0), color: tint },
                        egui::epaint::Vertex { pos: rot_pt(-half, half), uv: egui::pos2(0.0, 1.0), color: tint },
                    ];
                    mesh.indices = vec![0, 1, 2, 0, 2, 3];
                    painter.add(egui::Shape::mesh(mesh));
                } else {
                    painter.rect_filled(
                        resp.rect,
                        egui::Rounding::same(4.0),
                        egui::Color32::from_rgba_unmultiplied(255, 200, 120, alpha / 4),
                    );
                }
                painter.rect_stroke(
                    resp.rect,
                    egui::Rounding::same(4.0),
                    egui::Stroke::new(
                        if resp.hovered() || resp.dragged() { 2.2_f32 } else { 1.5_f32 },
                        egui::Color32::from_rgba_unmultiplied(255, 185, 90, alpha),
                    ),
                );
                let c = resp.rect.center();
                let (sin_r, cos_r) = stencil.rotation_rad.sin_cos();
                let arm = side * 0.38;
                painter.line_segment(
                    [c, egui::pos2(c.x + cos_r * arm, c.y + sin_r * arm)],
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgba_unmultiplied(255, 220, 130, alpha)),
                );
                painter.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    format!(
                        "STENCIL: {} ({:.0}° · {:.0}%)\n(Drag Move · R/Shift+Drag Rotate · S+Drag/Scroll Scale · [/] Opacity)",
                        stencil.label,
                        stencil.rotation_rad.to_degrees(),
                        stencil.opacity * 100.0
                    ),
                    egui::FontId::proportional(11.5),
                    egui::Color32::from_rgba_unmultiplied(255, 235, 195, alpha),
                );
            });
    });
}
