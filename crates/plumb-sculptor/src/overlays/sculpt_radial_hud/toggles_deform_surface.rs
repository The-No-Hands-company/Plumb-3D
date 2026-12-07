//! Deform, decal, and surface-flow sculpt HUD toggles.

use app::state::AppState;

pub(super) fn draw_deform_and_surface_toggles(ui: &mut egui::Ui, state: &mut AppState) {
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
}
