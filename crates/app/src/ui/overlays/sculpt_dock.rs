//! Bottom Shelf Horizontal Sculpt Brush Dock
//!
//! Inspired by the quick brush shelf of SculptForge, ZBrush, and Nomad Sculpt.

use geo_kernel::SculptBrush;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let vp = ctx.available_rect();
    let center_x = vp.center().x;
    let bottom_y = vp.max.y - 52.0;

    egui::Area::new(egui::Id::new("sculpt_bottom_brush_dock_area"))
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(egui::pos2(center_x, bottom_y))
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 20, 26, 235))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgb(52, 58, 72),
                ))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);

                        let brushes = [
                            (
                                SculptBrush::Draw,
                                "Draw",
                                "D",
                                "Draw (D): Displaces along hit normal",
                            ),
                            (
                                SculptBrush::Clay,
                                "Clay",
                                "C",
                                "Clay (C): Builds physical clay volume",
                            ),
                            (
                                SculptBrush::ClayBuildup,
                                "Buildup",
                                "B",
                                "Clay Buildup (B): Chisel layered strips",
                            ),
                            (
                                SculptBrush::Smooth,
                                "Smooth",
                                "Shift",
                                "Smooth (Shift+LMB): Laplacian relaxation",
                            ),
                            (
                                SculptBrush::Inflate,
                                "Inflate",
                                "I",
                                "Inflate (I): Volumetric balloon expansion",
                            ),
                            (
                                SculptBrush::Flatten,
                                "Flatten",
                                "F",
                                "Flatten (F): Planar cutting bevels",
                            ),
                            (
                                SculptBrush::Scrape,
                                "Scrape",
                                "S",
                                "Scrape (S): High-angle peak shaving",
                            ),
                            (
                                SculptBrush::Polish,
                                "Polish",
                                "P",
                                "Polish (P): Bilateral boundary polish",
                            ),
                            (
                                SculptBrush::Grab,
                                "Grab",
                                "G",
                                "Grab (G): Direct silhouette translation",
                            ),
                            (
                                SculptBrush::Pinch,
                                "Pinch",
                                "",
                                "Pinch: Pulls geometry radially inward",
                            ),
                            (
                                SculptBrush::Crease,
                                "Crease",
                                "",
                                "Crease: Carves deep sharp seams",
                            ),
                            (
                                SculptBrush::SnakeHook,
                                "Snake",
                                "K",
                                "Snake (K): Dynamic organic extrusion",
                            ),
                            (
                                SculptBrush::Cloth,
                                "Cloth",
                                "",
                                "Cloth: Real-time physical wrinkles",
                            ),
                            (
                                SculptBrush::Mask,
                                "Mask",
                                "M",
                                "Mask (M): Pinning freeze weights",
                            ),
                        ];

                        let active = state.sculpt_settings.brush;

                        for (b, label, shortcut, tip) in brushes {
                            let is_active = active == b;
                            let btn_text = if shortcut.is_empty() {
                                label.to_string()
                            } else {
                                format!("{} ({})", label, shortcut)
                            };

                            let (bg_color, text_color, stroke_color) = if is_active {
                                (
                                    egui::Color32::from_rgb(226, 179, 87),
                                    egui::Color32::from_rgb(18, 20, 26),
                                    egui::Color32::from_rgb(255, 215, 120),
                                )
                            } else {
                                (
                                    egui::Color32::from_rgb(28, 32, 42),
                                    egui::Color32::from_rgb(205, 215, 230),
                                    egui::Color32::from_rgb(45, 50, 65),
                                )
                            };

                            let btn = egui::Button::new(
                                egui::RichText::new(btn_text)
                                    .size(11.0)
                                    .strong()
                                    .color(text_color),
                            )
                            .fill(bg_color)
                            .stroke(egui::Stroke::new(1.0_f32, stroke_color))
                            .rounding(egui::Rounding::same(5.0));

                            if ui.add(btn).on_hover_text(tip).clicked() {
                                state.sculpt_settings.brush = b;
                            }
                        }
                    });
                });
        });
}
