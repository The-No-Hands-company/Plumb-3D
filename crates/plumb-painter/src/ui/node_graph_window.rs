//! Interactive `graph-engine` `ShaderNodeGraph` Material Editor window.

use app::state::AppState;
use graph_engine::material_presets::BuiltInPreset;

use crate::node_material::evaluate_node_graph_preset;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};

pub(super) fn draw_node_graph_window(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let mut open = with_session(|s| s.show_node_graph_editor);
    if !open {
        return;
    }

    let mut apply_clicked = false;
    egui::Window::new("ShaderNodeGraph Material Editor")
        .open(&mut open)
        .default_size([310.0, 260.0])
        .show(&ctx, |ui| {
            with_session(|session| {
                ui.label(egui::RichText::new("graph-engine Preset Graph").strong());
                ui.horizontal_wrapped(|ui| {
                    for (preset, lbl) in [
                        (BuiltInPreset::Chrome, "Chrome"),
                        (BuiltInPreset::Gold, "Gold"),
                        (BuiltInPreset::RoughPlastic, "Plastic"),
                        (BuiltInPreset::MatteClay, "Clay"),
                        (BuiltInPreset::Rubber, "Rubber"),
                        (BuiltInPreset::EmissionLight, "Emission"),
                        (BuiltInPreset::SkinSss, "Skin SSS"),
                    ] {
                        if ui
                            .selectable_label(session.active_node_preset == preset, lbl)
                            .clicked()
                        {
                            session.active_node_preset = preset;
                        }
                    }
                });

                ui.separator();
                let mat = session.active_node_preset.build_graph().evaluate_to_pbr();
                ui.label(format!(
                    "Principled BSDF: R={:.2}  M={:.2}  Emissive={:.2}",
                    mat.roughness, mat.metallic, mat.emissive
                ));
                ui.add(
                    egui::Slider::new(&mut session.shader_params.scale, 0.25..=6.0)
                        .text("Mapping UV Scale"),
                );
                ui.add(
                    egui::Slider::new(&mut session.shader_params.emissive_boost, 0.0..=3.0)
                        .text("HDR Emissive Boost"),
                );
                ui.add_space(6.0);
                if ui.button("Evaluate ShaderNodeGraph → Active Layer").clicked() {
                    apply_clicked = true;
                }
            });
        });

    with_session(|s| s.show_node_graph_editor = open);
    if apply_clicked {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            session.history.record(&session.stack);
            let (albedo, rough, metal, emi) = evaluate_node_graph_preset(
                session.active_node_preset,
                session.stack.width,
                session.stack.height,
                session.shader_params.scale,
            );
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.albedo = albedo;
                layer.roughness = rough;
                layer.metallic = metal;
                session.stack.mark_dirty();
            }
            session.emissive_map = emi;
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message("Evaluated ShaderNodeGraph into active layer");
    }
}
