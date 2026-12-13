//! Right docked layer stack, smart masks, preview thumbnail, and PBR export panel.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::layer_stack::PainterBlendMode;
use crate::painter_state::{
    bake_active_mesh_maps, sync_active_channel_to_viewport, sync_full_pbr_to_viewport,
    with_session,
};
use crate::smart_masks::{generate_smart_mask, SmartMaskGenerator};
use crate::ui::export_panel::draw_export_controls;

pub(super) fn draw_layer_and_export_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let active_channel = state.texture_paint_brush.channel;
    let mut needs_sync = false;
    let mut pending_bake = false;
    let mut pending_smart_mask: Option<SmartMaskGenerator> = None;

    egui::SidePanel::right("plumb_painter_layer_panel")
        .default_width(284.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Layers, Masks & Export");
                ui.separator();

                with_session(|session| {
                    if let Some(tex) = &session.preview_texture {
                        let mode_lbl = if session.editing_mask {
                            "Mask".to_string()
                        } else {
                            format!("{active_channel:?}")
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "UV Preview ({mode_lbl} — {}x{})",
                                session.stack.width, session.stack.height
                            ))
                            .small()
                            .color(tokens.text_muted),
                        );
                        let size = ui.available_width().min(184.0);
                        ui.image((tex.id(), egui::vec2(size, size)));
                        ui.separator();
                    }

                    ui.horizontal(|ui| {
                        if ui.button("+ Layer").clicked() {
                            session.history.record(&session.stack);
                            let idx = session.stack.layers.len() + 1;
                            session.stack.add_layer(format!("Layer {idx}"));
                            needs_sync = true;
                        }
                        if ui.button("Dup").clicked() {
                            session.history.record(&session.stack);
                            session.stack.duplicate_active_layer();
                            needs_sync = true;
                        }
                        if ui.button("Up").clicked() && session.stack.move_active_up() {
                            needs_sync = true;
                        }
                        if ui.button("Down").clicked() && session.stack.move_active_down() {
                            needs_sync = true;
                        }
                        if ui.button("Del").clicked() {
                            session.history.record(&session.stack);
                            if session.stack.remove_active_layer() {
                                needs_sync = true;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    let active_idx = session.stack.active_index;
                    let layer_count = session.stack.layers.len();
                    for rev_i in (0..layer_count).rev() {
                        let is_selected = rev_i == active_idx;
                        let layer = &mut session.stack.layers[rev_i];
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut layer.visible, "").changed() {
                                needs_sync = true;
                            }
                            let mask_tag = if layer.mask.is_some() { " [M]" } else { "" };
                            if ui
                                .selectable_label(is_selected, format!("{}{mask_tag}", layer.name))
                                .clicked()
                            {
                                session.stack.active_index = rev_i;
                                session.preview_revision = 0;
                            }
                        });
                    }

                    if let Some(active) = session.stack.active_layer_mut() {
                        ui.separator();
                        ui.label(egui::RichText::new(format!("Active: {}", active.name)).strong());
                        ui.text_edit_singleline(&mut active.name);

                        let mut blend_changed = false;
                        egui::ComboBox::from_label("Blend")
                            .selected_text(active.blend_mode.label())
                            .show_ui(ui, |ui| {
                                for mode in PainterBlendMode::ALL {
                                    if ui
                                        .selectable_value(
                                            &mut active.blend_mode,
                                            mode,
                                            mode.label(),
                                        )
                                        .changed()
                                    {
                                        blend_changed = true;
                                    }
                                }
                            });
                        if blend_changed {
                            needs_sync = true;
                        }

                        if ui
                            .add(egui::Slider::new(&mut active.opacity, 0.0..=1.0).text("Opacity"))
                            .changed()
                        {
                            needs_sync = true;
                        }

                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Layer Mask").strong());
                        ui.horizontal_wrapped(|ui| {
                            if active.mask.is_none() {
                                if ui.small_button("+ Reveal All").clicked() {
                                    active.enable_mask(255);
                                    needs_sync = true;
                                }
                                if ui.small_button("+ Hide All").clicked() {
                                    active.enable_mask(0);
                                    needs_sync = true;
                                }
                            } else {
                                if ui.checkbox(&mut active.mask_enabled, "Enabled").changed() {
                                    needs_sync = true;
                                }
                                if ui.small_button("Invert").clicked() {
                                    active.invert_mask();
                                    needs_sync = true;
                                }
                                if ui.small_button("Remove").clicked() {
                                    active.remove_mask();
                                    session.editing_mask = false;
                                    needs_sync = true;
                                }
                            }
                        });
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Smart Masks (Baked Geometry)").strong());
                    if ui.button("Bake Mesh Maps (AO/Curv/Nrm)").clicked() {
                        pending_bake = true;
                    }
                    ui.add(
                        egui::Slider::new(&mut session.mask_strength, 0.1..=2.0)
                            .text("Mask Strength"),
                    );
                    ui.add(
                        egui::Slider::new(&mut session.mask_contrast, 0.3..=4.0)
                            .text("Mask Contrast"),
                    );
                    for gen in SmartMaskGenerator::ALL {
                        if ui
                            .add_sized([ui.available_width(), 22.0], egui::Button::new(gen.label()))
                            .clicked()
                        {
                            pending_smart_mask = Some(gen);
                        }
                    }

                    if needs_sync {
                        session.stack.mark_dirty();
                    }

                    ui.separator();
                    ui.add(
                        egui::Slider::new(&mut session.normal_strength, 0.25..=8.0)
                            .text("Normal Depth"),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Export Name:");
                        ui.text_edit_singleline(&mut session.export_stem);
                    });
                });

                if pending_bake {
                    bake_active_mesh_maps(state);
                }
                if let Some(gen) = pending_smart_mask {
                    let applied = with_session(|session| {
                        let Some(ref baked) = session.baked_maps else {
                            return false;
                        };
                        session.history.record(&session.stack);
                        let mask = generate_smart_mask(
                            baked,
                            gen,
                            session.stack.width,
                            session.stack.height,
                            session.mask_strength,
                            session.mask_contrast,
                        );
                        if let Some(layer) = session.stack.active_layer_mut() {
                            layer.mask = Some(mask);
                            layer.mask_enabled = true;
                        }
                        session.stack.mark_dirty();
                        sync_active_channel_to_viewport(state, session, active_channel);
                        sync_full_pbr_to_viewport(state, session);
                        true
                    });
                    if applied {
                        state.set_status_message(format!("Applied smart mask: {}", gen.label()));
                    } else {
                        state.set_status_message("Bake Mesh Maps first to apply smart masks");
                    }
                } else if needs_sync {
                    with_session(|session| {
                        sync_active_channel_to_viewport(state, session, active_channel);
                        sync_full_pbr_to_viewport(state, session);
                    });
                }

                ui.add_space(6.0);
                draw_export_controls(ui, state);
            });
        });
}
