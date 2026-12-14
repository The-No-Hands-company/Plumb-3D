//! Compact UI section for Physics Weathering Brushes and embedded `graph-engine` Node-Graph Materials.

use app::state::AppState;
use graph_engine::material_presets::BuiltInPreset;

use crate::curve_stroke::stamp_curve_stroke_3d;
use crate::node_material::evaluate_node_graph_preset;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::weathering_brush::WeatheringBrushKind;
use crate::world_brush::WorldPositionCache;

pub(super) fn draw_weathering_and_node_materials(ui: &mut egui::Ui, state: &mut AppState) {
    let mut selected_preset: Option<BuiltInPreset> = None;
    let mut stamp_curve_clicked = false;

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
            ui.add_space(4.0);
        ui.label(egui::RichText::new("3D Curve / Path Brush").small().strong());
        ui.horizontal(|ui| {
            ui.checkbox(&mut session.curve_mode, "Curve Mode");
            let pts = session.curve_points.len();
            if pts >= 2 && ui.small_button(format!("Stamp ({pts})")).clicked() {
                stamp_curve_clicked = true;
            }
            if pts > 0 && ui.small_button("Clear").clicked() {
                session.curve_points.clear();
            }
        });
    });

    if stamp_curve_clicked {
        let ch = state.texture_paint_brush.channel;
        let col = state.texture_paint_brush.color;
        let rgba = [
            (col[0] * 255.0) as u8,
            (col[1] * 255.0) as u8,
            (col[2] * 255.0) as u8,
            255,
        ];
        let blend = state.texture_paint_brush.blend_mode;
        let radius_3d = (state.texture_paint_brush.radius * 0.45).clamp(0.05, 1.2);
        let strength = state.texture_paint_brush.strength;
        let mesh_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| {
                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &n.data {
                    Some(base_mesh.clone())
                } else {
                    None
                }
            })
        });
        if let Some(mesh) = mesh_opt {
            with_session(|session| {
                let w = session.stack.width;
                let h = session.stack.height;
                if session.world_cache.as_ref().is_none_or(|c| c.width != w || c.height != h) {
                    session.world_cache = Some(WorldPositionCache::build(&mesh, w, h));
                }
                let pts = session.curve_points.clone();
                if let (Some(cache), Some(layer)) =
                    (session.world_cache.as_ref(), session.stack.active_layer_mut())
                {
                    stamp_curve_stroke_3d(cache, layer, &pts, radius_3d * 0.6, radius_3d, strength, rgba, blend);
                }
                session.stack.mark_dirty();
                session.curve_points.clear();
                session.preview_revision = 0;
                session.last_live_pbr_revision = 0;
                sync_active_channel_to_viewport(state, session, ch);
                sync_full_pbr_to_viewport(state, session);
            });
            state.set_status_message("Stamped 3D curve brush stroke");
        }
    }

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
            ui.add_space(4.0);
        ui.label(egui::RichText::new("3D Curve / Path Brush").small().strong());
        ui.horizontal(|ui| {
            ui.checkbox(&mut session.curve_mode, "Curve Mode");
            let pts = session.curve_points.len();
            if pts >= 2 && ui.small_button(format!("Stamp ({pts})")).clicked() {
                stamp_curve_clicked = true;
            }
            if pts > 0 && ui.small_button("Clear").clicked() {
                session.curve_points.clear();
            }
        });
    });

    if stamp_curve_clicked {
        let ch = state.texture_paint_brush.channel;
        let col = state.texture_paint_brush.color;
        let rgba = [
            (col[0] * 255.0) as u8,
            (col[1] * 255.0) as u8,
            (col[2] * 255.0) as u8,
            255,
        ];
        let blend = state.texture_paint_brush.blend_mode;
        let radius_3d = (state.texture_paint_brush.radius * 0.45).clamp(0.05, 1.2);
        let strength = state.texture_paint_brush.strength;
        let mesh_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| {
                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &n.data {
                    Some(base_mesh.clone())
                } else {
                    None
                }
            })
        });
        if let Some(mesh) = mesh_opt {
            with_session(|session| {
                let w = session.stack.width;
                let h = session.stack.height;
                if session.world_cache.as_ref().is_none_or(|c| c.width != w || c.height != h) {
                    session.world_cache = Some(WorldPositionCache::build(&mesh, w, h));
                }
                let pts = session.curve_points.clone();
                if let (Some(cache), Some(layer)) =
                    (session.world_cache.as_ref(), session.stack.active_layer_mut())
                {
                    stamp_curve_stroke_3d(cache, layer, &pts, radius_3d * 0.6, radius_3d, strength, rgba, blend);
                }
                session.stack.mark_dirty();
                session.curve_points.clear();
                session.preview_revision = 0;
                session.last_live_pbr_revision = 0;
                sync_active_channel_to_viewport(state, session, ch);
                sync_full_pbr_to_viewport(state, session);
            });
            state.set_status_message("Stamped 3D curve brush stroke");
        }
    }
        ui.add_space(4.0);
        ui.label(egui::RichText::new("3D Curve / Path Brush").small().strong());
        ui.horizontal(|ui| {
            ui.checkbox(&mut session.curve_mode, "Curve Mode");
            let pts = session.curve_points.len();
            if pts >= 2 && ui.small_button(format!("Stamp ({pts})")).clicked() {
                stamp_curve_clicked = true;
            }
            if pts > 0 && ui.small_button("Clear").clicked() {
                session.curve_points.clear();
            }
        });
    });

    if stamp_curve_clicked {
        let ch = state.texture_paint_brush.channel;
        let col = state.texture_paint_brush.color;
        let rgba = [
            (col[0] * 255.0) as u8,
            (col[1] * 255.0) as u8,
            (col[2] * 255.0) as u8,
            255,
        ];
        let blend = state.texture_paint_brush.blend_mode;
        let radius_3d = (state.texture_paint_brush.radius * 0.45).clamp(0.05, 1.2);
        let strength = state.texture_paint_brush.strength;
        let mesh_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| {
                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &n.data {
                    Some(base_mesh.clone())
                } else {
                    None
                }
            })
        });
        if let Some(mesh) = mesh_opt {
            with_session(|session| {
                let w = session.stack.width;
                let h = session.stack.height;
                if session.world_cache.as_ref().is_none_or(|c| c.width != w || c.height != h) {
                    session.world_cache = Some(WorldPositionCache::build(&mesh, w, h));
                }
                let pts = session.curve_points.clone();
                if let (Some(cache), Some(layer)) =
                    (session.world_cache.as_ref(), session.stack.active_layer_mut())
                {
                    stamp_curve_stroke_3d(cache, layer, &pts, radius_3d * 0.6, radius_3d, strength, rgba, blend);
                }
                session.stack.mark_dirty();
                session.curve_points.clear();
                session.preview_revision = 0;
                session.last_live_pbr_revision = 0;
                sync_active_channel_to_viewport(state, session, ch);
                sync_full_pbr_to_viewport(state, session);
            });
            state.set_status_message("Stamped 3D curve brush stroke");
        }
    }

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
            ui.add_space(4.0);
        ui.label(egui::RichText::new("3D Curve / Path Brush").small().strong());
        ui.horizontal(|ui| {
            ui.checkbox(&mut session.curve_mode, "Curve Mode");
            let pts = session.curve_points.len();
            if pts >= 2 && ui.small_button(format!("Stamp ({pts})")).clicked() {
                stamp_curve_clicked = true;
            }
            if pts > 0 && ui.small_button("Clear").clicked() {
                session.curve_points.clear();
            }
        });
    });

    if stamp_curve_clicked {
        let ch = state.texture_paint_brush.channel;
        let col = state.texture_paint_brush.color;
        let rgba = [
            (col[0] * 255.0) as u8,
            (col[1] * 255.0) as u8,
            (col[2] * 255.0) as u8,
            255,
        ];
        let blend = state.texture_paint_brush.blend_mode;
        let radius_3d = (state.texture_paint_brush.radius * 0.45).clamp(0.05, 1.2);
        let strength = state.texture_paint_brush.strength;
        let mesh_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| {
                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &n.data {
                    Some(base_mesh.clone())
                } else {
                    None
                }
            })
        });
        if let Some(mesh) = mesh_opt {
            with_session(|session| {
                let w = session.stack.width;
                let h = session.stack.height;
                if session.world_cache.as_ref().is_none_or(|c| c.width != w || c.height != h) {
                    session.world_cache = Some(WorldPositionCache::build(&mesh, w, h));
                }
                let pts = session.curve_points.clone();
                if let (Some(cache), Some(layer)) =
                    (session.world_cache.as_ref(), session.stack.active_layer_mut())
                {
                    stamp_curve_stroke_3d(cache, layer, &pts, radius_3d * 0.6, radius_3d, strength, rgba, blend);
                }
                session.stack.mark_dirty();
                session.curve_points.clear();
                session.preview_revision = 0;
                session.last_live_pbr_revision = 0;
                sync_active_channel_to_viewport(state, session, ch);
                sync_full_pbr_to_viewport(state, session);
            });
            state.set_status_message("Stamped 3D curve brush stroke");
        }
    }
        state.set_status_message("Applied live graph-engine ShaderNodeGraph material");
    }
}
