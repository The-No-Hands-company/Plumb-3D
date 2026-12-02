//! Screen-Space Stencil Projection HUD & Viewport Overlay
//!
//! Provides a real-time 2D stencil projection mask (ZBrush Stencil / Mudbox Stencil)
//! allowing fine surface details (pores, scales, leather, knurling) to be stamped
//! or stroked directly through screen-space into 3D digital clay geometry.

use geo_kernel::BrushAlphaTexture;

use crate::state::AppState;

/// Evaluates the stencil intensity multiplier in $[0.0, 1.0]$ at screen position $(sx, sy)$.
/// Returns $1.0$ if stencil projection is inactive.
pub fn evaluate_stencil(state: &AppState, screen_x: f32, screen_y: f32) -> f32 {
    if !state.sculpt_stencil_enabled {
        return 1.0;
    }

    let (cx, cy) = state.sculpt_stencil_pos;
    let dx = screen_x - cx;
    let dy = screen_y - cy;

    // Inverse rotate by stencil angle
    let angle = -state.sculpt_stencil_angle;
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let rx = dx * cos_a - dy * sin_a;
    let ry = dx * sin_a + dy * cos_a;

    let scale = state.sculpt_stencil_scale.max(10.0);
    let u = rx / scale;
    let v = ry / scale;

    if u.abs() > 1.0 || v.abs() > 1.0 {
        return 0.0;
    }

    state.sculpt_stencil_alpha.evaluate(u, v)
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_stencil_enabled {
        return;
    }

    let screen_w = state.surface_config.width as f32;
    let screen_h = state.surface_config.height as f32;

    // 1. Render Screen-Space Translucent Stencil Overlay on Viewport Canvas
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("sculpt_stencil_canvas_preview"),
    ));

    let (cx, cy) = state.sculpt_stencil_pos;
    let scale = state.sculpt_stencil_scale.max(10.0);
    let alpha_val = (state.sculpt_stencil_opacity * 255.0).clamp(10.0, 240.0) as u8;

    // Stencil Boundary Frame
    let rect_min = egui::pos2(cx - scale, cy - scale);
    let rect_max = egui::pos2(cx + scale, cy + scale);
    let stencil_rect = egui::Rect::from_min_max(rect_min, rect_max);

    painter.rect_stroke(
        stencil_rect,
        egui::Rounding::same(6.0),
        egui::Stroke::new(
            1.5_f32,
            egui::Color32::from_rgba_premultiplied(226, 115, 60, alpha_val),
        ),
    );

    // Stencil Grid / Center Crosshair
    painter.line_segment(
        [egui::pos2(cx - 12.0, cy), egui::pos2(cx + 12.0, cy)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(alpha_val)),
    );
    painter.line_segment(
        [egui::pos2(cx, cy - 12.0), egui::pos2(cx, cy + 12.0)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(alpha_val)),
    );

    // 2. Floating Compass & Calibration Controller
    let vp = state.egui_ctx.available_rect();
    let hud_pos = egui::pos2((vp.min.x + 92.0).min((vp.max.x - 235.0).max(vp.min.x + 8.0)), vp.min.y + 48.0);
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::Area::new(egui::Id::new("sculpt_stencil_controller_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Foreground)
        .show(&state.egui_ctx, |ui| {
            tokens
                .accent_frame(&state.egui_ctx, egui::Margin::symmetric(10.0, 8.0), 1.0_f32)
                .show(ui, |ui| {
                    ui.set_width(225.0);
                    ui.vertical(|ui| {
                        // Title header
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🎯 STENCIL PROJECTION")
                                    .size(11.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(226, 115, 60)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("✕")
                                                .size(10.0)
                                                .color(egui::Color32::GRAY),
                                        )
                                        .frame(false),
                                    )
                                    .on_hover_text("Disable Stencil (Shift+S)")
                                    .clicked()
                                {
                                    state.sculpt_stencil_enabled = false;
                                }
                            });
                        });

                        ui.add_space(4.0);

                        // Texture Picker
                        ui.label(egui::RichText::new("STENCIL PATTERN").size(9.0).weak());
                        ui.horizontal_wrapped(|ui| {
                            let patterns = [
                                (BrushAlphaTexture::Leather, "Leather"),
                                (BrushAlphaTexture::ChippedStone, "Stone"),
                                (BrushAlphaTexture::Knurl, "Knurl"),
                                (BrushAlphaTexture::Pores, "Pores"),
                                (BrushAlphaTexture::Noise, "Noise"),
                                (BrushAlphaTexture::Scales, "Scales"),
                                (BrushAlphaTexture::Bark, "Bark"),
                                (BrushAlphaTexture::HexGrid, "HexGrid"),
                            ];
                            for (pat, name) in patterns {
                                let is_active = state.sculpt_stencil_alpha == pat;
                                let btn = egui::Button::new(
                                    egui::RichText::new(name)
                                        .size(9.5)
                                        .color(if is_active {
                                            egui::Color32::WHITE
                                        } else {
                                            egui::Color32::from_rgb(180, 185, 200)
                                        }),
                                )
                                .fill(if is_active {
                                    egui::Color32::from_rgb(226, 115, 60)
                                } else {
                                    egui::Color32::from_rgba_premultiplied(35, 38, 48, 180)
                                })
                                .rounding(egui::Rounding::same(3.0))
                                .min_size(egui::vec2(32.0, 18.0));

                                if ui.add(btn).clicked() {
                                    state.sculpt_stencil_alpha = pat;
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // Calibration Sliders
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Scale").size(10.0));
                            ui.add(
                                egui::Slider::new(&mut state.sculpt_stencil_scale, 50.0..=600.0)
                                    .step_by(5.0)
                                    .show_value(false),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Angle").size(10.0));
                            ui.add(
                                egui::Slider::new(
                                    &mut state.sculpt_stencil_angle,
                                    -std::f32::consts::PI..=std::f32::consts::PI,
                                )
                                .step_by(0.05)
                                .show_value(false),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Opacity").size(10.0));
                            ui.add(
                                egui::Slider::new(&mut state.sculpt_stencil_opacity, 0.1..=0.8)
                                    .step_by(0.05)
                                    .show_value(false),
                            );
                        });

                        ui.add_space(4.0);

                        // Actions
                        ui.horizontal(|ui| {
                            if ui
                                .button(egui::RichText::new("Center").size(10.0))
                                .on_hover_text("Center stencil in viewport")
                                .clicked()
                            {
                                state.sculpt_stencil_pos = (screen_w * 0.5, screen_h * 0.5);
                            }
                            if ui
                                .button(egui::RichText::new("Reset Angle").size(10.0))
                                .on_hover_text("Reset rotation to 0")
                                .clicked()
                            {
                                state.sculpt_stencil_angle = 0.0;
                            }
                        });
                    });
                });
        });
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_stencil_math_transform() {
        let (cx, cy) = (200.0_f32, 200.0_f32);
        let scale = 100.0_f32;
        let _angle = 0.0_f32;

        let dx = 200.0 - cx;
        let dy = 200.0 - cy;
        let u = dx / scale;
        let v = dy / scale;
        assert_eq!(u, 0.0);
        assert_eq!(v, 0.0);

        // Outside scale
        let dx_out = 350.0 - cx;
        let u_out = dx_out / scale;
        assert!(u_out > 1.0);
    }
}
