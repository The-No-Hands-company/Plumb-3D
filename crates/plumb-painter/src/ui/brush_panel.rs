//! Left docked brush, channel/mask target, symmetry, and procedural preset panel.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};
use geo_kernel::{PaintBlendMode, PaintChannel};

use crate::brush_alphas::BrushAlphaStamp;
use crate::layer_stack::ProceduralFillPreset;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::triplanar::apply_triplanar_fill;

pub(super) fn draw_brush_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let prev_channel = state.texture_paint_brush.channel;
    let mut preset_clicked: Option<ProceduralFillPreset> = None;
    let mut target_changed = false;

    egui::SidePanel::left("plumb_painter_brush_panel")
        .default_width(256.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Brush & Channel");
                ui.separator();

                with_session(|session| {
                    ui.label(egui::RichText::new("Paint Target").strong());
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(!session.editing_mask, "Channel")
                            .clicked()
                            && session.editing_mask
                        {
                            session.editing_mask = false;
                            target_changed = true;
                        }
                        if ui
                            .selectable_label(session.editing_mask, "Layer Mask")
                            .clicked()
                            && !session.editing_mask
                        {
                            if let Some(layer) = session.stack.active_layer_mut() {
                                if layer.mask.is_none() {
                                    layer.enable_mask(255);
                                }
                            }
                            session.editing_mask = true;
                            target_changed = true;
                        }
                    });
                    ui.checkbox(&mut session.multi_channel_brush, "Multi-Channel Brush");

                    ui.add_space(4.0);
                    egui::ComboBox::from_label("Alpha Stamp")
                        .selected_text(session.active_stamp.label())
                        .show_ui(ui, |ui| {
                            for stamp in BrushAlphaStamp::ALL {
                                ui.selectable_value(&mut session.active_stamp, stamp, stamp.label());
                            }
                        });

                    ui.horizontal(|ui| {
                        ui.label("Fill Mode:");
                        ui.selectable_value(&mut session.triplanar_fill, false, "UV");
                        ui.selectable_value(&mut session.triplanar_fill, true, "Tri-Planar");
                    });
                    if session.triplanar_fill {
                        ui.add(
                            egui::Slider::new(&mut session.triplanar_scale, 0.5..=6.0)
                                .text("Tri-Planar Scale"),
                        );
                    }
                });

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Target PBR Channel").strong());
                ui.horizontal_wrapped(|ui| {
                    for (ch, lbl) in [
                        (PaintChannel::Albedo, "Albedo"),
                        (PaintChannel::Roughness, "Roughness"),
                        (PaintChannel::Metallic, "Metallic"),
                        (PaintChannel::Height, "Height"),
                    ] {
                        ui.selectable_value(&mut state.texture_paint_brush.channel, ch, lbl);
                    }
                });

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Blend Mode").strong());
                ui.horizontal_wrapped(|ui| {
                    for (mode, lbl) in [
                        (PaintBlendMode::Mix, "Mix"),
                        (PaintBlendMode::Add, "Add"),
                        (PaintBlendMode::Multiply, "Mult"),
                        (PaintBlendMode::Screen, "Screen"),
                        (PaintBlendMode::Erase, "Erase"),
                    ] {
                        ui.selectable_value(&mut state.texture_paint_brush.blend_mode, mode, lbl);
                    }
                });

                ui.add_space(6.0);
                let mut rgb = [
                    state.texture_paint_brush.color[0],
                    state.texture_paint_brush.color[1],
                    state.texture_paint_brush.color[2],
                ];
                ui.horizontal(|ui| {
                    ui.label("Brush Color:");
                    if ui.color_edit_button_rgb(&mut rgb).changed() {
                        state.texture_paint_brush.color[0] = rgb[0];
                        state.texture_paint_brush.color[1] = rgb[1];
                        state.texture_paint_brush.color[2] = rgb[2];
                    }
                });

                // Quick mask / material swatch buttons
                ui.horizontal_wrapped(|ui| {
                    for (lbl, col) in [
                        ("Oak", [0.52, 0.34, 0.20]),
                        ("Iron", [0.30, 0.31, 0.34]),
                        ("Gold", [0.85, 0.67, 0.26]),
                        ("Rust", [0.50, 0.22, 0.11]),
                        ("Moss", [0.28, 0.40, 0.18]),
                        ("White", [1.0, 1.0, 1.0]),
                        ("Black", [0.0, 0.0, 0.0]),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            state.texture_paint_brush.color = [col[0], col[1], col[2], 1.0];
                        }
                    }
                });

                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.radius, 0.02..=2.0)
                        .text("Radius"),
                );
                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.strength, 0.01..=1.0)
                        .text("Strength"),
                );
                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.bleed_pixels, 0..=8)
                        .text("Seam Bleed (px)"),
                );

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Symmetry:");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_x, "X");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_y, "Y");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_z, "Z");
                });

                ui.separator();
                ui.label(egui::RichText::new("Quick Prop Fills (PlumbWorld)").strong());
                ui.label(
                    egui::RichText::new("Fills the active layer with procedural PBR detail.")
                        .small()
                        .color(tokens.text_muted),
                );
                ui.add_space(4.0);
                for preset in ProceduralFillPreset::ALL {
                    if ui
                        .add_sized(
                            [ui.available_width(), 24.0],
                            egui::Button::new(preset.label()),
                        )
                        .clicked()
                    {
                        preset_clicked = Some(preset);
                    }
                }
            });
        });

    let new_channel = state.texture_paint_brush.channel;
    if let Some(preset) = preset_clicked {
        with_session(|session| {
            session.history.record(&session.stack);
            let use_triplanar = session.triplanar_fill;
            let tri_scale = session.triplanar_scale;
            let baked_clone = if use_triplanar {
                session.baked_maps.clone()
            } else {
                None
            };
            if let Some(layer) = session.stack.active_layer_mut() {
                if use_triplanar {
                    apply_triplanar_fill(layer, baked_clone.as_ref(), preset, tri_scale);
                } else {
                    layer.apply_procedural_fill(preset);
                }
                session.stack.mark_dirty();
            }
            sync_active_channel_to_viewport(state, session, new_channel);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message(format!("Filled active layer with {}", preset.label()));
    } else if target_changed || new_channel != prev_channel {
        with_session(|session| {
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
        });
    }
}
