//! Compact UI section for Physics Weathering Brushes and embedded `graph-engine` Node-Graph Materials.

use app::state::AppState;
use graph_engine::material_presets::BuiltInPreset;

use crate::node_material::evaluate_node_graph_preset;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::weathering_brush::WeatheringBrushKind;

pub(super) fn draw_weathering_and_node_materials(ui: &mut egui::Ui, state: &mut AppState) {
    let mut selected_preset: Option<BuiltInPreset> = None;

    with_session(|session| {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Weathering Brush (Physics)").small().strong());
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(session.active_weathering.is_none(), "Off")
                .clicked()
            {
                session.active_weathering = None;
            }
            for kind in WeatheringBrushKind::ALL {
                if ui
                    .selectable_label(session.active_weathering == Some(kind), kind.label())
                    .clicked()
                {
                    session.active_weathering = Some(kind);
                }
            }
        });

        ui.add_space(4.0);
        ui.label(egui::RichText::new("Node-Graph Materials (graph-engine)").small().strong());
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
                if ui.small_button(lbl).clicked() {
                    selected_preset = Some(preset);
                }
            }
        });
    });

    if let Some(preset) = selected_preset {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            session.history.record(&session.stack);
            let (albedo, rough, metal, emi) = evaluate_node_graph_preset(
                preset,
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
        state.set_status_message("Applied live graph-engine ShaderNodeGraph material");
    }
}
