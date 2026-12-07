//! Symmetry and surface-detail sculpt HUD toggles.

use app::state::AppState;

pub(super) fn draw_symmetry_and_detail_toggles(ui: &mut egui::Ui, state: &mut AppState) {
                            // Symmetry Mirror HUD Toggle
                            let sym_active = state.sculpt_symmetry_hud_active;
                            let any_mirror = state.stroke_mirror.mirror_x
                                || state.stroke_mirror.mirror_y
                                || state.stroke_mirror.mirror_z
                                || state.stroke_mirror.radial_count > 1;
                            let sym_btn = egui::Button::new(
                                egui::RichText::new(if any_mirror {
                                    "⟳ Mirror: ON"
                                } else {
                                    "⟳ Mirror: OFF"
                                })
                                .size(10.0)
                                .color(if any_mirror {
                                    egui::Color32::from_rgb(80, 200, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(sym_btn)
                                .on_hover_text("Toggle Stroke Mirror HUD (Q)")
                                .clicked()
                            {
                                state.sculpt_symmetry_hud_active = !sym_active;
                                state.window.request_redraw();
                            }

                            // Analytics & Geodesic HUD Toggle
                            let analytics_active = state.sculpt_analytics_hud_active;
                            let analytics_btn = egui::Button::new(
                                egui::RichText::new(if analytics_active {
                                    "📊 Stats: ON"
                                } else {
                                    "📊 Stats: OFF"
                                })
                                .size(10.0)
                                .color(if analytics_active {
                                    egui::Color32::from_rgb(100, 160, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(analytics_btn)
                                .on_hover_text("Toggle Analytics & Geodesic HUD")
                                .clicked()
                            {
                                state.sculpt_analytics_hud_active = !analytics_active;
                                state.window.request_redraw();
                            }

                            // Topology HUD Toggle
                            let topo_active = state.sculpt_topology_hud_active;
                            let topo_btn = egui::Button::new(
                                egui::RichText::new(if topo_active {
                                    "🔀 Topo: ON"
                                } else {
                                    "🔀 Topo: OFF"
                                })
                                .size(10.0)
                                .color(if topo_active {
                                    egui::Color32::from_rgb(200, 100, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(topo_btn)
                                .on_hover_text("Toggle Topology HUD (T)")
                                .clicked()
                            {
                                state.sculpt_topology_hud_active = !topo_active;
                                state.window.request_redraw();
                            }

                            // Layers HUD Toggle
                            let layers_active = state.sculpt_layers_hud_active;
                            let layers_btn = egui::Button::new(
                                egui::RichText::new(if layers_active {
                                    "🗂 Layers: ON"
                                } else {
                                    "🗂 Layers: OFF"
                                })
                                .size(10.0)
                                .color(if layers_active {
                                    egui::Color32::from_rgb(80, 160, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(layers_btn)
                                .on_hover_text("Toggle Sculpt Layers HUD")
                                .clicked()
                            {
                                state.sculpt_layers_hud_active = !layers_active;
                                state.window.request_redraw();
                            }

                            // Presets HUD Toggle
                            let presets_active = state.sculpt_presets_hud_active;
                            let presets_btn = egui::Button::new(
                                egui::RichText::new(if presets_active {
                                    "🖌 Presets: ON"
                                } else {
                                    "🖌 Presets: OFF"
                                })
                                .size(10.0)
                                .color(if presets_active {
                                    egui::Color32::from_rgb(255, 180, 60)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(presets_btn)
                                .on_hover_text("Toggle Brush Presets HUD")
                                .clicked()
                            {
                                state.sculpt_presets_hud_active = !presets_active;
                                state.window.request_redraw();
                            }

                            // Polish HUD Toggle
                            let polish_active = state.sculpt_polish_hud_active;
                            let polish_btn = egui::Button::new(
                                egui::RichText::new(if polish_active {
                                    "✨ Polish: ON"
                                } else {
                                    "✨ Polish: OFF"
                                })
                                .size(10.0)
                                .color(if polish_active {
                                    egui::Color32::from_rgb(80, 220, 160)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(polish_btn)
                                .on_hover_text("Toggle Polish HUD (P)")
                                .clicked()
                            {
                                state.sculpt_polish_hud_active = !polish_active;
                                state.window.request_redraw();
                            }

                            // Bake / Clip / Project HUD Toggle
                            let bake_active = state.sculpt_bake_hud_active;
                            let bake_btn = egui::Button::new(
                                egui::RichText::new(if bake_active {
                                    "✂ Bake: ON"
                                } else {
                                    "✂ Bake: OFF"
                                })
                                .size(10.0)
                                .color(if bake_active {
                                    egui::Color32::from_rgb(180, 80, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(bake_btn)
                                .on_hover_text("Toggle Clip / AO Bake / Projection HUD")
                                .clicked()
                            {
                                state.sculpt_bake_hud_active = !bake_active;
                                state.window.request_redraw();
                            }

                            // Extract / Noise / Insert Mesh HUD Toggle
                            let extract_active = state.sculpt_extract_hud_active;
                            let extract_btn = egui::Button::new(
                                egui::RichText::new(if extract_active {
                                    "⚗ Extract: ON"
                                } else {
                                    "⚗ Extract: OFF"
                                })
                                .size(10.0)
                                .color(if extract_active {
                                    egui::Color32::from_rgb(80, 200, 160)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(extract_btn)
                                .on_hover_text("Toggle Mask Extract / Noise Maker / Insert Mesh HUD")
                                .clicked()
                            {
                                state.sculpt_extract_hud_active = !extract_active;
                                state.window.request_redraw();
                            }

                            // Retopo / Topology HUD Toggle
                            let retopo_active = state.sculpt_retopo_hud_active;
                            let retopo_btn = egui::Button::new(
                                egui::RichText::new(if retopo_active {
                                    "⬡ Retopo: ON"
                                } else {
                                    "⬡ Retopo: OFF"
                                })
                                .size(10.0)
                                .color(if retopo_active {
                                    egui::Color32::from_rgb(100, 220, 80)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(retopo_btn)
                                .on_hover_text("Toggle Retopo / Topology HUD (Loose Parts, Tris→Quads)")
                                .clicked()
                            {
                                state.sculpt_retopo_hud_active = !retopo_active;
                                state.window.request_redraw();
                            }

                            // Stroke Path + Gradient Mask + Pivot HUD Toggle
                            let stroke_active = state.sculpt_stroke_hud_active;
                            let stroke_btn = egui::Button::new(
                                egui::RichText::new(if stroke_active {
                                    "〜 Stroke: ON"
                                } else {
                                    "〜 Stroke: OFF"
                                })
                                .size(10.0)
                                .color(if stroke_active {
                                    egui::Color32::from_rgb(200, 100, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(stroke_btn)
                                .on_hover_text("Toggle Stroke Path / Gradient Mask / Pivot HUD")
                                .clicked()
                            {
                                state.sculpt_stroke_hud_active = !stroke_active;
                                state.window.request_redraw();
                            }

                            // Fiber Mesh + Volume Displace + ZRemesh Guides HUD Toggle
                            let fiber_active = state.sculpt_fiber_hud_active;
                            let fiber_btn = egui::Button::new(
                                egui::RichText::new(if fiber_active {
                                    "❧ Fiber: ON"
                                } else {
                                    "❧ Fiber: OFF"
                                })
                                .size(10.0)
                                .color(if fiber_active {
                                    egui::Color32::from_rgb(255, 160, 50)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui.add(fiber_btn)
                                .on_hover_text("Fiber Mesh / Volume Displace / ZRemesh Guides")
                                .clicked()
                            {
                                state.sculpt_fiber_hud_active = !fiber_active;
                            }

                            // Bisect + Smoothing Groups + Proximity Weld HUD Toggle
                            let bisect_active = state.sculpt_bisect_hud_active;
                            let bisect_btn = egui::Button::new(
                                egui::RichText::new(if bisect_active {
                                    "⬡ Bisect: ON"
                                } else {
                                    "⬡ Bisect: OFF"
                                })
                                .size(10.0)
                                .color(if bisect_active {
                                    egui::Color32::from_rgb(190, 80, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui.add(bisect_btn)
                                .on_hover_text("Mesh Bisect / Smoothing Groups / Proximity Weld")
                                .clicked()
                            {
                                state.sculpt_bisect_hud_active = !bisect_active;
                            }

}
