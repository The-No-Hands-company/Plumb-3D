//! Primary sculpt toggles (Invert, Symmetry, LazyMouse, Morph, Pose, Polypaint, Mask, Stencil, FaceSets, Deform, Alpha, Cloth).

use app::state::AppState;

pub(super) fn draw_primary_toggles(ui: &mut egui::Ui, state: &mut AppState) {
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

}
