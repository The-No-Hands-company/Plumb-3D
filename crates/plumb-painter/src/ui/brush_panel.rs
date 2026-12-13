//! Left docked brush, channel, symmetry, and procedural preset panel for Plumb Painter.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};
use geo_kernel::{PaintBlendMode, PaintChannel};

use crate::layer_stack::ProceduralFillPreset;
use crate::painter_state::{sync_active_channel_to_viewport, with_session};

pub(super) fn draw_brush_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let prev_channel = state.texture_paint_brush.channel;
    let mut preset_clicked: Option<ProceduralFillPreset> = None;

    egui::SidePanel::left("plumb_painter_brush_panel")
        .default_width(248.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            ui.heading("Brush & Channel");
            ui.separator();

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
                    .add_sized([ui.available_width(), 24.0], egui::Button::new(preset.label()))
                    .clicked()
                {
                    preset_clicked = Some(preset);
                }
            }
        });

    let new_channel = state.texture_paint_brush.channel;
    if let Some(preset) = preset_clicked {
        with_session(|session| {
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.apply_procedural_fill(preset);
                session.stack.mark_dirty();
            }
            sync_active_channel_to_viewport(state, session, new_channel);
        });
        state.set_status_message(format!("Filled active layer with {}", preset.label()));
    } else if new_channel != prev_channel {
        with_session(|session| {
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
        });
    }
}
