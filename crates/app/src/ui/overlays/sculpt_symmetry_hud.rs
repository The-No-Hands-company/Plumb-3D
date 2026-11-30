//! Sculpt Stroke Symmetry HUD (v2.8.0).
//!
//! Floating panel to toggle X/Y/Z stroke mirror axes and set radial symmetry
//! count. Settings are stored in AppState and read by the sculpt stroke
//! application to mirror brush hits in real time.

use core_math::Vec3;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_symmetry_hud_active {
        return;
    }

    let hud_pos = egui::pos2(10.0, 50.0);
    let mut close_hud = false;
    let mut mirror = state.stroke_mirror.clone();

    egui::Area::new(egui::Id::new("sculpt_symmetry_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 200, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(185.0);
                    ui.vertical(|ui| {
                        // ── Title row ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⟳ STROKE MIRROR")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 200, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("✕")
                                                .size(9.5)
                                                .color(egui::Color32::GRAY),
                                        )
                                        .frame(false),
                                    )
                                    .on_hover_text("Close")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();

                        // ── Axis mirror toggles ──
                        ui.label(egui::RichText::new("Mirror Axes").size(9.5).weak());
                        ui.horizontal(|ui| {
                            let x_color = if mirror.mirror_x {
                                egui::Color32::from_rgb(255, 100, 100)
                            } else {
                                egui::Color32::GRAY
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("X").size(11.0).color(x_color),
                                    )
                                    .min_size(egui::vec2(44.0, 24.0)),
                                )
                                .on_hover_text("Mirror strokes across the X axis")
                                .clicked()
                            {
                                mirror.mirror_x = !mirror.mirror_x;
                            }

                            let y_color = if mirror.mirror_y {
                                egui::Color32::from_rgb(100, 255, 100)
                            } else {
                                egui::Color32::GRAY
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Y").size(11.0).color(y_color),
                                    )
                                    .min_size(egui::vec2(44.0, 24.0)),
                                )
                                .on_hover_text("Mirror strokes across the Y axis")
                                .clicked()
                            {
                                mirror.mirror_y = !mirror.mirror_y;
                            }

                            let z_color = if mirror.mirror_z {
                                egui::Color32::from_rgb(100, 160, 255)
                            } else {
                                egui::Color32::GRAY
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Z").size(11.0).color(z_color),
                                    )
                                    .min_size(egui::vec2(44.0, 24.0)),
                                )
                                .on_hover_text("Mirror strokes across the Z axis")
                                .clicked()
                            {
                                mirror.mirror_z = !mirror.mirror_z;
                            }
                        });

                        ui.add_space(4.0);

                        // ── Radial symmetry ──
                        ui.label(egui::RichText::new("Radial Symmetry (around Y)").size(9.5).weak());
                        ui.horizontal(|ui| {
                            for &n in &[1u32, 2, 3, 4, 6, 8] {
                                let active = mirror.radial_count == n;
                                let color = if active {
                                    egui::Color32::from_rgb(80, 200, 255)
                                } else {
                                    egui::Color32::GRAY
                                };
                                let label = if n == 1 { "Off".to_string() } else { n.to_string() };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(label).size(9.5).color(color),
                                        )
                                        .min_size(egui::vec2(26.0, 20.0)),
                                    )
                                    .on_hover_text(if n == 1 {
                                        "Disable radial symmetry"
                                    } else {
                                        "Set radial symmetry count"
                                    })
                                    .clicked()
                                {
                                    mirror.radial_count = n;
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // ── Pivot reset ──
                        if ui
                            .button(egui::RichText::new("Reset Pivot to Origin").size(9.5))
                            .on_hover_text("Set mirror pivot to world origin")
                            .clicked()
                        {
                            mirror.pivot = Vec3::ZERO;
                        }

                        // ── Status ──
                        ui.add_space(2.0);
                        ui.separator();
                        let any_active = mirror.mirror_x
                            || mirror.mirror_y
                            || mirror.mirror_z
                            || mirror.radial_count > 1;
                        ui.label(
                            egui::RichText::new(if any_active {
                                "● Symmetry active"
                            } else {
                                "○ No symmetry"
                            })
                            .size(8.5)
                            .color(if any_active {
                                egui::Color32::from_rgb(80, 200, 255)
                            } else {
                                egui::Color32::GRAY
                            }),
                        );
                        ui.label(egui::RichText::new("Q: Mirror panel").size(8.5).weak());
                    });
                });
        });

    state.stroke_mirror = mirror;

    if close_hud {
        state.sculpt_symmetry_hud_active = false;
        state.window.request_redraw();
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::StrokeMirrorSettings;

    #[test]
    fn test_default_mirror_settings() {
        let s = StrokeMirrorSettings::default();
        assert!(!s.mirror_x);
        assert!(!s.mirror_y);
        assert!(!s.mirror_z);
        assert_eq!(s.radial_count, 1);
    }
}
