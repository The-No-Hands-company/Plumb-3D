//! Right docked layer stack, preview thumbnail, and PBR export panel.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::layer_stack::PainterBlendMode;
use crate::painter_state::{sync_active_channel_to_viewport, with_session};
use crate::ui::export_panel::draw_export_controls;

pub(super) fn draw_layer_and_export_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let active_channel = state.texture_paint_brush.channel;
    let mut needs_sync = false;

    egui::SidePanel::right("plumb_painter_layer_panel")
        .default_width(276.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            ui.heading("Layers & Export");
            ui.separator();

            with_session(|session| {
                // Live 2D UV preview thumbnail
                if let Some(tex) = &session.preview_texture {
                    ui.label(
                        egui::RichText::new(format!(
                            "Channel Preview ({:?} — {}x{})",
                            active_channel, session.stack.width, session.stack.height
                        ))
                        .small()
                        .color(tokens.text_muted),
                    );
                    let size = ui.available_width().min(192.0);
                    ui.image((tex.id(), egui::vec2(size, size)));
                    ui.separator();
                }

                ui.horizontal(|ui| {
                    if ui.button("+ Layer").clicked() {
                        let idx = session.stack.layers.len() + 1;
                        session.stack.add_layer(format!("Layer {idx}"));
                        needs_sync = true;
                    }
                    if ui.button("Dup").clicked() {
                        session.stack.duplicate_active_layer();
                        needs_sync = true;
                    }
                    if ui.button("Up").clicked() && session.stack.move_active_up() {
                        needs_sync = true;
                    }
                    if ui.button("Down").clicked() && session.stack.move_active_down() {
                        needs_sync = true;
                    }
                    if ui.button("Del").clicked() && session.stack.remove_active_layer() {
                        needs_sync = true;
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
                        if ui.selectable_label(is_selected, &layer.name).clicked() {
                            session.stack.active_index = rev_i;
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
                                    .selectable_value(&mut active.blend_mode, mode, mode.label())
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

            if needs_sync {
                with_session(|session| {
                    sync_active_channel_to_viewport(state, session, active_channel);
                });
            }

            ui.add_space(6.0);
            draw_export_controls(ui, state);
        });
}
