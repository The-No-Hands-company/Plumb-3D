//! Spacebar / Right-Click Quick Radial HUD for Digital Sculpting
//!
//! Provides an instantaneous floating radial control palette directly under the artist's stylus,
//! allowing rapid switching of Brushes, Radius, Strength, Alpha Stencils, Symmetry, and LazyMouse
//! without leaving the 3D clay canvas.

use geo_kernel::{BrushAlphaTexture, SculptBrush};

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_radial_hud_active {
        return;
    }

    let screen_w = state.surface_config.width as f32;
    let screen_h = state.surface_config.height as f32;

    let center_x = (state.sculpt_radial_hud_pos.0 as f32).clamp(160.0, screen_w - 160.0);
    let center_y = (state.sculpt_radial_hud_pos.1 as f32).clamp(180.0, screen_h - 180.0);
    let hud_pos = egui::pos2(center_x - 150.0, center_y - 140.0);

    let mut close_hud = false;

    egui::Area::new(egui::Id::new("sculpt_quick_radial_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(16, 18, 24, 245))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(226, 115, 60, 220),
                ))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.vertical(|ui| {
                        // 1. Header with title and close button
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⚡ SCULPT QUICK HUD")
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
                                    .on_hover_text("Close HUD (Space / Esc)")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(4.0);

                        // 2. Primary Brushes Grid (2 rows of 6)
                        ui.label(egui::RichText::new("BRUSH PALETTE").size(9.0).weak());
                        let brushes_row1 = [
                            (SculptBrush::Draw, "Draw", "D"),
                            (SculptBrush::Clay, "Clay", "C"),
                            (SculptBrush::ClayBuildup, "Buildup", "B"),
                            (SculptBrush::Smooth, "Smooth", "Shift"),
                            (SculptBrush::Inflate, "Inflate", "I"),
                            (SculptBrush::Flatten, "Flatten", "F"),
                        ];
                        let brushes_row2 = [
                            (SculptBrush::Scrape, "Scrape", "S"),
                            (SculptBrush::Polish, "Polish", "P"),
                            (SculptBrush::Grab, "Grab", "G"),
                            (SculptBrush::Pinch, "Pinch", ""),
                            (SculptBrush::SnakeHook, "Snake", "K"),
                            (SculptBrush::Mask, "Mask", "M"),
                        ];

                        ui.horizontal_wrapped(|ui| {
                            for (b, name, key) in brushes_row1 {
                                let is_active = state.sculpt_settings.brush == b;
                                let btn = egui::Button::new(
                                    egui::RichText::new(name)
                                        .size(10.0)
                                        .color(if is_active {
                                            egui::Color32::WHITE
                                        } else {
                                            egui::Color32::from_rgb(190, 195, 205)
                                        }),
                                )
                                .fill(if is_active {
                                    egui::Color32::from_rgb(226, 115, 60)
                                } else {
                                    egui::Color32::from_rgba_premultiplied(35, 38, 48, 200)
                                })
                                .rounding(egui::Rounding::same(4.0))
                                .min_size(egui::vec2(44.0, 20.0));

                                let tooltip = if key.is_empty() {
                                    name.to_string()
                                } else {
                                    format!("{} [{}]", name, key)
                                };
                                if ui.add(btn).on_hover_text(tooltip).clicked() {
                                    state.sculpt_settings.brush = b;
                                    state.window.request_redraw();
                                }
                            }
                        });

                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            for (b, name, key) in brushes_row2 {
                                let is_active = state.sculpt_settings.brush == b;
                                let btn = egui::Button::new(
                                    egui::RichText::new(name)
                                        .size(10.0)
                                        .color(if is_active {
                                            egui::Color32::WHITE
                                        } else {
                                            egui::Color32::from_rgb(190, 195, 205)
                                        }),
                                )
                                .fill(if is_active {
                                    egui::Color32::from_rgb(226, 115, 60)
                                } else {
                                    egui::Color32::from_rgba_premultiplied(35, 38, 48, 200)
                                })
                                .rounding(egui::Rounding::same(4.0))
                                .min_size(egui::vec2(44.0, 20.0));

                                let tooltip = if key.is_empty() {
                                    name.to_string()
                                } else {
                                    format!("{} [{}]", name, key)
                                };
                                if ui.add(btn).on_hover_text(tooltip).clicked() {
                                    state.sculpt_settings.brush = b;
                                    state.window.request_redraw();
                                }
                            }
                        });

                        ui.add_space(6.0);

                        // 3. Tactile Radius and Strength Sliders
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Radius").size(10.0));
                            ui.add(
                                egui::Slider::new(&mut state.sculpt_settings.radius, 0.05..=2.0)
                                    .step_by(0.01)
                                    .show_value(true),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strength").size(10.0));
                            ui.add(
                                egui::Slider::new(&mut state.sculpt_settings.strength, 0.01..=1.0)
                                    .step_by(0.01)
                                    .show_value(true),
                            );
                        });

                        ui.add_space(6.0);

                        // 4. Alpha Stencil Picker
                        ui.label(egui::RichText::new("ALPHA STENCIL").size(9.0).weak());
                        ui.horizontal_wrapped(|ui| {
                            let alphas = [
                                (BrushAlphaTexture::None, "None"),
                                (BrushAlphaTexture::Leather, "Leather"),
                                (BrushAlphaTexture::ChippedStone, "Stone"),
                                (BrushAlphaTexture::Knurl, "Knurl"),
                                (BrushAlphaTexture::Pores, "Pores"),
                                (BrushAlphaTexture::Noise, "Noise"),
                                (BrushAlphaTexture::Scales, "Scales"),
                            ];
                            for (alpha, label) in alphas {
                                let is_active = state.sculpt_settings.alpha == alpha;
                                let btn = egui::Button::new(
                                    egui::RichText::new(label)
                                        .size(9.5)
                                        .color(if is_active {
                                            egui::Color32::WHITE
                                        } else {
                                            egui::Color32::from_rgb(175, 180, 195)
                                        }),
                                )
                                .fill(if is_active {
                                    egui::Color32::from_rgb(190, 80, 45)
                                } else {
                                    egui::Color32::from_rgba_premultiplied(30, 33, 42, 180)
                                })
                                .rounding(egui::Rounding::same(3.0))
                                .min_size(egui::vec2(36.0, 18.0));

                                if ui.add(btn).clicked() {
                                    state.sculpt_settings.alpha = alpha;
                                    state.window.request_redraw();
                                }
                            }
                        });

                        ui.add_space(6.0);

                        // 5. Toggles Row (Invert, Symmetry X, LazyMouse)
                        ui.horizontal(|ui| {
                            // Invert Toggle
                            let inv_btn = egui::Button::new(
                                egui::RichText::new(if state.sculpt_settings.invert {
                                    "[-] Invert [ON]"
                                } else {
                                    "[+] Add"
                                })
                                .size(10.0)
                                .color(if state.sculpt_settings.invert {
                                    egui::Color32::from_rgb(255, 110, 90)
                                } else {
                                    egui::Color32::from_rgb(120, 215, 150)
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(75.0, 20.0));
                            if ui
                                .add(inv_btn)
                                .on_hover_text("Invert sculpt stroke direction (Ctrl)")
                                .clicked()
                            {
                                state.sculpt_settings.invert = !state.sculpt_settings.invert;
                                state.window.request_redraw();
                            }

                            // Symmetry X Toggle
                            let sym_btn = egui::Button::new(
                                egui::RichText::new(if state.sculpt_symmetry_x {
                                    "Sym X [ON]"
                                } else {
                                    "Sym X [OFF]"
                                })
                                .size(10.0)
                                .color(if state.sculpt_symmetry_x {
                                    egui::Color32::from_rgb(90, 200, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(75.0, 20.0));
                            if ui
                                .add(sym_btn)
                                .on_hover_text("Toggle bilateral X mirror symmetry (X)")
                                .clicked()
                            {
                                state.sculpt_symmetry_x = !state.sculpt_symmetry_x;
                                state.window.request_redraw();
                            }

                            // LazyMouse Toggle
                            let lazy_btn = egui::Button::new(
                                egui::RichText::new(if state.sculpt_lazy_mouse.enabled {
                                    "Lazy: ON"
                                } else {
                                    "Lazy: OFF"
                                })
                                .size(10.0)
                                .color(if state.sculpt_lazy_mouse.enabled {
                                    egui::Color32::from_rgb(255, 160, 60)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(75.0, 20.0));
                            if ui
                                .add(lazy_btn)
                                .on_hover_text("Toggle LazyMouse stroke stabilization leash (Shift+L)")
                                .clicked()
                            {
                                state.sculpt_lazy_mouse.enabled = !state.sculpt_lazy_mouse.enabled;
                                state.window.request_redraw();
                            }
                        });

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            // Morph Target HUD Toggle
                            let morph_active = state.sculpt_morph_hud_active;
                            let morph_btn = egui::Button::new(
                                egui::RichText::new(if morph_active {
                                    "⟲ Morph: ON"
                                } else {
                                    "⟲ Morph: OFF"
                                })
                                .size(10.0)
                                .color(if morph_active {
                                    egui::Color32::from_rgb(100, 215, 130)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(morph_btn)
                                .on_hover_text("Toggle Morph Target HUD (T)")
                                .clicked()
                            {
                                state.sculpt_morph_hud_active = !morph_active;
                                state.window.request_redraw();
                            }

                            // Pose Brush Toggle
                            let pose_active = state.sculpt_pose_active;
                            let pose_btn = egui::Button::new(
                                egui::RichText::new(if pose_active {
                                    "🦴 Pose: ON"
                                } else {
                                    "🦴 Pose: OFF"
                                })
                                .size(10.0)
                                .color(if pose_active {
                                    egui::Color32::from_rgb(255, 220, 90)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(pose_btn)
                                .on_hover_text("Toggle Pose Brush for bone-free character posing (Z)")
                                .clicked()
                            {
                                state.sculpt_pose_active = !pose_active;
                                state.window.request_redraw();
                            }
                        });

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            // Polypaint Toggle
                            let pp_active = state.polypaint_active;
                            let pp_btn = egui::Button::new(
                                egui::RichText::new(if pp_active {
                                    "🎨 Paint: ON"
                                } else {
                                    "🎨 Paint: OFF"
                                })
                                .size(10.0)
                                .color(if pp_active {
                                    egui::Color32::from_rgb(255, 160, 80)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(pp_btn)
                                .on_hover_text("Toggle Polypaint vertex colour HUD (C)")
                                .clicked()
                            {
                                state.polypaint_active = !pp_active;
                                state.window.request_redraw();
                            }

                            // Mask Ops Toggle
                            let mo_active = state.sculpt_mask_ops_hud_active;
                            let mo_btn = egui::Button::new(
                                egui::RichText::new(if mo_active {
                                    "◼ Mask Ops: ON"
                                } else {
                                    "◼ Mask Ops: OFF"
                                })
                                .size(10.0)
                                .color(if mo_active {
                                    egui::Color32::from_rgb(100, 180, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(mo_btn)
                                .on_hover_text("Toggle Mask Operations HUD (M)")
                                .clicked()
                            {
                                state.sculpt_mask_ops_hud_active = !mo_active;
                                state.window.request_redraw();
                            }
                        });

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            // Stencil Projection Toggle
                            let sten_btn = egui::Button::new(
                                egui::RichText::new(if state.sculpt_stencil_enabled {
                                    "🎯 Stencil: ON"
                                } else {
                                    "🎯 Stencil: OFF"
                                })
                                .size(10.0)
                                .color(if state.sculpt_stencil_enabled {
                                    egui::Color32::from_rgb(255, 140, 70)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(115.0, 20.0));
                            if ui
                                .add(sten_btn)
                                .on_hover_text("Toggle Viewport Stencil Projection HUD (Shift+S)")
                                .clicked()
                            {
                                state.sculpt_stencil_enabled = !state.sculpt_stencil_enabled;
                                state.window.request_redraw();
                            }

                            // FaceSets (Polygroups) Toggle
                            let fs_btn = egui::Button::new(
                                egui::RichText::new(if state.sculpt_show_facesets {
                                    "🎨 FaceSets: ON"
                                } else {
                                    "🎨 FaceSets: OFF"
                                })
                                .size(10.0)
                                .color(if state.sculpt_show_facesets {
                                    egui::Color32::from_rgb(140, 225, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(115.0, 20.0));
                            if ui
                                .add(fs_btn)
                                .on_hover_text("Toggle Face Sets (Polygroups) Visualizer (Shift+F)")
                                .clicked()
                            {
                                state.sculpt_show_facesets = !state.sculpt_show_facesets;
                                state.window.request_redraw();
                            }
                        });

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            // Deform Ops HUD Toggle
                            let deform_active = state.sculpt_deform_hud_active;
                            let deform_btn = egui::Button::new(
                                egui::RichText::new(if deform_active {
                                    "⬡ Deform: ON"
                                } else {
                                    "⬡ Deform: OFF"
                                })
                                .size(10.0)
                                .color(if deform_active {
                                    egui::Color32::from_rgb(200, 100, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(deform_btn)
                                .on_hover_text("Toggle Deform Ops HUD (N)")
                                .clicked()
                            {
                                state.sculpt_deform_hud_active = !deform_active;
                                state.window.request_redraw();
                            }

                            // Alpha Stamp HUD Toggle
                            let alpha_active = state.sculpt_alpha_hud_active;
                            let alpha_btn = egui::Button::new(
                                egui::RichText::new(if alpha_active {
                                    "◉ Alpha: ON"
                                } else {
                                    "◉ Alpha: OFF"
                                })
                                .size(10.0)
                                .color(if alpha_active {
                                    egui::Color32::from_rgb(255, 180, 60)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(alpha_btn)
                                .on_hover_text("Toggle Alpha Stamp HUD (A)")
                                .clicked()
                            {
                                state.sculpt_alpha_hud_active = !alpha_active;
                                state.window.request_redraw();
                            }

                            // Cloth & Cavity HUD Toggle
                            let cloth_active = state.sculpt_cloth_hud_active;
                            let cloth_btn = egui::Button::new(
                                egui::RichText::new(if cloth_active {
                                    "🧵 Cloth: ON"
                                } else {
                                    "🧵 Cloth: OFF"
                                })
                                .size(10.0)
                                .color(if cloth_active {
                                    egui::Color32::from_rgb(80, 255, 160)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(cloth_btn)
                                .on_hover_text("Toggle Cloth & Cavity HUD (C)")
                                .clicked()
                            {
                                state.sculpt_cloth_hud_active = !cloth_active;
                                state.window.request_redraw();
                            }
                        });

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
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

                            // Cage Deform + Mesh Decal + Edge Flow HUD Toggle
                            let cage_active = state.sculpt_cage_hud_active;
                            let cage_btn = egui::Button::new(
                                egui::RichText::new(if cage_active {
                                    "◈ Cage: ON"
                                } else {
                                    "◈ Cage: OFF"
                                })
                                .size(10.0)
                                .color(if cage_active {
                                    egui::Color32::from_rgb(80, 220, 100)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui.add(cage_btn)
                                .on_hover_text("Cage Deform / Mesh Decal / Edge Flow")
                                .clicked()
                            {
                                state.sculpt_cage_hud_active = !cage_active;
                            }

                            // Mesh Warp + UV Atlas + PSD HUD Toggle
                            let warp_active = state.sculpt_warp_hud_active;
                            let warp_btn = egui::Button::new(
                                egui::RichText::new(if warp_active {
                                    "⌁ Warp: ON"
                                } else {
                                    "⌁ Warp: OFF"
                                })
                                .size(10.0)
                                .color(if warp_active {
                                    egui::Color32::from_rgb(50, 190, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui.add(warp_btn)
                                .on_hover_text("Mesh Warp / UV Atlas / Pose Space Deform")
                                .clicked()
                            {
                                state.sculpt_warp_hud_active = !warp_active;
                            }

                            // Turntable + Path Deform + IMM Library HUD Toggle
                            let imm_active = state.sculpt_imm_hud_active;
                            let imm_btn = egui::Button::new(
                                egui::RichText::new(if imm_active {
                                    "◎ IMM: ON"
                                } else {
                                    "◎ IMM: OFF"
                                })
                                .size(10.0)
                                .color(if imm_active {
                                    egui::Color32::from_rgb(80, 255, 140)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(imm_btn)
                                .on_hover_text("Toggle Turntable / Path Deform / IMM Library HUD")
                                .clicked()
                            {
                                state.sculpt_imm_hud_active = !imm_active;
                                state.window.request_redraw();
                            }

                            // Stencil Mask + UV Seam + Polypaint Projection HUD Toggle
                            let stencil_active = state.sculpt_stencil_hud_active;
                            let stencil_btn = egui::Button::new(
                                egui::RichText::new(if stencil_active {
                                    "◧ Stencil: ON"
                                } else {
                                    "◧ Stencil: OFF"
                                })
                                .size(10.0)
                                .color(if stencil_active {
                                    egui::Color32::from_rgb(50, 200, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(stencil_btn)
                                .on_hover_text("Toggle Stencil Mask / UV Seam / Polypaint Projection HUD")
                                .clicked()
                            {
                                state.sculpt_stencil_hud_active = !stencil_active;
                                state.window.request_redraw();
                            }

                            // Perf & LOD HUD Toggle
                            let perf_active = state.sculpt_perf_hud_active;
                            let perf_btn = egui::Button::new(
                                egui::RichText::new(if perf_active {
                                    "⚡ Perf: ON"
                                } else {
                                    "⚡ Perf: OFF"
                                })
                                .size(10.0)
                                .color(if perf_active {
                                    egui::Color32::from_rgb(80, 160, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(perf_btn)
                                .on_hover_text("Toggle Perf & LOD HUD")
                                .clicked()
                            {
                                state.sculpt_perf_hud_active = !perf_active;
                                state.window.request_redraw();
                            }

                            // Repair & Dynamics HUD Toggle
                            let repair_active = state.sculpt_repair_hud_active;
                            let repair_btn = egui::Button::new(
                                egui::RichText::new(if repair_active {
                                    "🔧 Repair: ON"
                                } else {
                                    "🔧 Repair: OFF"
                                })
                                .size(10.0)
                                .color(if repair_active {
                                    egui::Color32::from_rgb(80, 220, 120)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(110.0, 20.0));
                            if ui
                                .add(repair_btn)
                                .on_hover_text("Toggle Repair & Dynamics HUD")
                                .clicked()
                            {
                                state.sculpt_repair_hud_active = !repair_active;
                                state.window.request_redraw();
                            }

                            // Slice / ArrayMesh / Ridge Sharpen HUD Toggle (v2.29.0)
                            let slice_active = state.sculpt_slice_array_hud_active;
                            let slice_btn = egui::Button::new(
                                egui::RichText::new(if slice_active {
                                    "⬡ Slice/Array: ON"
                                } else {
                                    "⬡ Slice/Array: OFF"
                                })
                                .size(10.0)
                                .color(if slice_active {
                                    egui::Color32::from_rgb(70, 200, 220)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(125.0, 20.0));
                            if ui
                                .add(slice_btn)
                                .on_hover_text("Toggle Slice / ArrayMesh / Ridge Sharpen HUD")
                                .clicked()
                            {
                                state.sculpt_slice_array_hud_active = !slice_active;
                                state.window.request_redraw();
                            }

                            // Solidify / Deform / Shrinkwrap HUD Toggle (v2.30.0)
                            let sol_active = state.sculpt_solidify_deform_hud_active;
                            let sol_btn = egui::Button::new(
                                egui::RichText::new(if sol_active {
                                    "⬡ Solidify/Deform: ON"
                                } else {
                                    "⬡ Solidify/Deform: OFF"
                                })
                                .size(10.0)
                                .color(if sol_active {
                                    egui::Color32::from_rgb(240, 150, 70)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(135.0, 20.0));
                            if ui
                                .add(sol_btn)
                                .on_hover_text("Toggle Solidify Shell / Non-Linear Deform / Shrinkwrap HUD")
                                .clicked()
                            {
                                state.sculpt_solidify_deform_hud_active = !sol_active;
                                state.window.request_redraw();
                            }

                            // Panel Loops / Curvature Paint / Mirror & Weld HUD Toggle (v2.31.0)
                            let pp_active = state.sculpt_panel_paint_hud_active;
                            let pp_btn = egui::Button::new(
                                egui::RichText::new(if pp_active {
                                    "⬡ Panels/Paint: ON"
                                } else {
                                    "⬡ Panels/Paint: OFF"
                                })
                                .size(10.0)
                                .color(if pp_active {
                                    egui::Color32::from_rgb(100, 220, 160)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(pp_btn)
                                .on_hover_text("Toggle Panel Loops / Curvature Polypaint / Mirror & Weld HUD")
                                .clicked()
                            {
                                state.sculpt_panel_paint_hud_active = !pp_active;
                                state.window.request_redraw();
                            }

                            // Poke / Mask Filter / Wall Thickness HUD Toggle (v2.32.0)
                            let pm_active = state.sculpt_poke_mask_hud_active;
                            let pm_btn = egui::Button::new(
                                egui::RichText::new(if pm_active {
                                    "⬡ Poke/Mask: ON"
                                } else {
                                    "⬡ Poke/Mask: OFF"
                                })
                                .size(10.0)
                                .color(if pm_active {
                                    egui::Color32::from_rgb(235, 115, 165)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(125.0, 20.0));
                            if ui
                                .add(pm_btn)
                                .on_hover_text("Toggle Poke Faces / Mask Filter / Wall Thickness HUD")
                                .clicked()
                            {
                                state.sculpt_poke_mask_hud_active = !pm_active;
                                state.window.request_redraw();
                            }

                            // UV Relax / Attribute Transfer / Flat Subdiv HUD Toggle (v2.33.0)
                            let uv_active = state.sculpt_uv_transfer_hud_active;
                            let uv_btn = egui::Button::new(
                                egui::RichText::new(if uv_active {
                                    "⬡ UV/Transfer: ON"
                                } else {
                                    "⬡ UV/Transfer: OFF"
                                })
                                .size(10.0)
                                .color(if uv_active {
                                    egui::Color32::from_rgb(120, 175, 255)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(uv_btn)
                                .on_hover_text("Toggle UV Relax / Attribute Transfer / Flat Subdivide HUD")
                                .clicked()
                            {
                                state.sculpt_uv_transfer_hud_active = !uv_active;
                                state.window.request_redraw();
                            }

                            // Auto-Polygroups / Vertex AO / Align HUD Toggle (v2.34.0)
                            let pao_active = state.sculpt_polygroups_ao_hud_active;
                            let pao_btn = egui::Button::new(
                                egui::RichText::new(if pao_active {
                                    "⬡ Groups/AO: ON"
                                } else {
                                    "⬡ Groups/AO: OFF"
                                })
                                .size(10.0)
                                .color(if pao_active {
                                    egui::Color32::from_rgb(240, 195, 65)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(pao_btn)
                                .on_hover_text("Toggle Auto-Polygroups / Vertex AO / Align HUD")
                                .clicked()
                            {
                                state.sculpt_polygroups_ao_hud_active = !pao_active;
                                state.window.request_redraw();
                            }

                            // Face Inset / Surface Jitter / Group Filter HUD Toggle (v2.35.0)
                            let ij_active = state.sculpt_inset_jitter_hud_active;
                            let ij_btn = egui::Button::new(
                                egui::RichText::new(if ij_active {
                                    "⬡ Inset/Jitter: ON"
                                } else {
                                    "⬡ Inset/Jitter: OFF"
                                })
                                .size(10.0)
                                .color(if ij_active {
                                    egui::Color32::from_rgb(80, 225, 195)
                                } else {
                                    egui::Color32::GRAY
                                }),
                            )
                            .rounding(egui::Rounding::same(4.0))
                            .min_size(egui::vec2(130.0, 20.0));
                            if ui
                                .add(ij_btn)
                                .on_hover_text("Toggle Face Inset / Surface Jitter / Group Filter HUD")
                                .clicked()
                            {
                                state.sculpt_inset_jitter_hud_active = !ij_active;
                                state.window.request_redraw();
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_radial_hud_active = false;
        state.window.request_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::SculptSettings;

    #[test]
    fn test_radial_hud_brush_and_alpha_defaults() {
        let mut settings = SculptSettings::default();
        assert_eq!(settings.brush, SculptBrush::Draw);
        assert_eq!(settings.alpha, BrushAlphaTexture::None);

        settings.brush = SculptBrush::ClayBuildup;
        settings.alpha = BrushAlphaTexture::ChippedStone;
        assert_eq!(settings.brush, SculptBrush::ClayBuildup);
        assert_eq!(settings.alpha, BrushAlphaTexture::ChippedStone);
    }

    #[test]
    fn test_radial_hud_bounds_clamping() {
        let (screen_w, screen_h) = (1920.0_f32, 1080.0_f32);
        let raw_pos = (50.0_f64, 50.0_f64);
        let center_x = (raw_pos.0 as f32).clamp(160.0, screen_w - 160.0);
        let center_y = (raw_pos.1 as f32).clamp(180.0, screen_h - 180.0);
        assert_eq!(center_x, 160.0);
        assert_eq!(center_y, 180.0);
    }
}
