//! Bottom-docked Visual Asset Shelf displaying rendered lit PBR sphere thumbnails.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::material_brush::MaterialBrushPreset;
use crate::material_preview::render_material_sphere_thumbnail;
use crate::painter_state::with_session;

pub(super) fn draw_asset_shelf(state: &mut AppState) {
    let show = with_session(|s| s.show_asset_shelf);
    if !show {
        return;
    }
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();

    egui::TopBottomPanel::bottom("plumb_painter_asset_shelf")
        .exact_height(74.0)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(10.0, 6.0)),
        )
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Material Shelf").small().strong());
                ui.separator();
                with_session(|session| {
                    for mat in MaterialBrushPreset::ALL {
                        let (albedo, rough, metal, _) = mat.channels();
                        let pixels = render_material_sphere_thumbnail(albedo, rough, metal, 36);
                        let img = egui::ColorImage::from_rgba_unmultiplied([36, 36], &pixels);
                        let tex = ctx.load_texture(
                            format!("shelf_{}", mat.label()),
                            img,
                            egui::TextureOptions::LINEAR,
                        );
                        let active = session.active_material_brush == Some(mat);
                        ui.vertical(|ui| {
                            let btn = egui::ImageButton::new((tex.id(), egui::vec2(34.0, 34.0)))
                                .selected(active);
                            if ui.add(btn).on_hover_text(mat.label()).clicked() {
                                session.active_material_brush = Some(mat);
                                state.texture_paint_brush.color = [
                                    albedo[0] as f32 / 255.0,
                                    albedo[1] as f32 / 255.0,
                                    albedo[2] as f32 / 255.0,
                                    1.0,
                                ];
                            }
                            ui.label(egui::RichText::new(mat.label()).size(10.0));
                        });
                    }
                });
            });
        });
}
