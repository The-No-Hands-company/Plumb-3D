//! Saveable brush presets and Submesh / Texture-Set solo isolation UI.

use app::state::AppState;
use graph_engine::NodeData;

use crate::brush_alphas::BrushAlphaStamp;
use crate::painter_state::PainterSession;

/// Reusable brush preset combining size, strength, stamp tip, and multi-channel mode.
#[derive(Debug, Clone)]
pub struct BrushPreset {
    pub name: String,
    pub radius: f32,
    pub strength: f32,
    pub stamp: BrushAlphaStamp,
    pub multi_channel: bool,
}

/// Returns the default starter brush presets for Plumb Painter.
#[must_use]
pub fn default_brush_presets() -> Vec<BrushPreset> {
    vec![
        BrushPreset {
            name: "Soft Airbrush".to_string(),
            radius: 0.42,
            strength: 0.35,
            stamp: BrushAlphaStamp::SoftRound,
            multi_channel: true,
        },
        BrushPreset {
            name: "Hard Liner".to_string(),
            radius: 0.14,
            strength: 0.92,
            stamp: BrushAlphaStamp::HardRound,
            multi_channel: false,
        },
        BrushPreset {
            name: "Edge Chipper".to_string(),
            radius: 0.26,
            strength: 0.78,
            stamp: BrushAlphaStamp::Cracks,
            multi_channel: true,
        },
        BrushPreset {
            name: "Grunge Splatter".to_string(),
            radius: 0.55,
            strength: 0.60,
            stamp: BrushAlphaStamp::Splatter,
            multi_channel: true,
        },
    ]
}

/// Renders saveable Brush Presets and Submesh Texture-Set isolation controls inside the Brush Panel.
pub(crate) fn draw_brush_presets_and_submesh_ui(
    ui: &mut egui::Ui,
    state: &mut AppState,
    session: &mut PainterSession,
) {
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Brush Presets").strong());
        if ui.small_button("+ Save").clicked() {
            let idx = session.extra_shelf.brush_presets.len() + 1;
            session.extra_shelf.brush_presets.push(BrushPreset {
                name: format!("Custom #{idx}"),
                radius: state.texture_paint_brush.radius,
                strength: state.texture_paint_brush.strength,
                stamp: session.active_stamp,
                multi_channel: session.multi_channel_brush,
            });
        }
    });
    ui.horizontal_wrapped(|ui| {
        for preset in &session.extra_shelf.brush_presets {
            if ui.small_button(&preset.name).clicked() {
                state.texture_paint_brush.radius = preset.radius;
                state.texture_paint_brush.strength = preset.strength;
                session.active_stamp = preset.stamp;
                session.custom_alpha = None;
                session.multi_channel_brush = preset.multi_channel;
            }
        }
    });

    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh { ref materials, .. } = node.data {
                if !materials.is_empty() {
                    ui.separator();
                    ui.label(egui::RichText::new("Texture Set / Submesh").strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(session.extra_shelf.active_submesh_slot.is_none(), "All")
                            .clicked()
                        {
                            session.extra_shelf.active_submesh_slot = None;
                            session.world_cache = None;
                            session.world_brush_gpu = None;
                        }
                        for (idx, mat) in materials.iter().enumerate() {
                            let lbl = if mat.name.is_empty() {
                                format!("Slot {idx}")
                            } else {
                                mat.name.clone()
                            };
                            if ui
                                .selectable_label(
                                    session.extra_shelf.active_submesh_slot == Some(idx),
                                    lbl,
                                )
                                .clicked()
                            {
                                session.extra_shelf.active_submesh_slot = Some(idx);
                                session.world_cache = None;
                                session.world_brush_gpu = None;
                            }
                        }
                    });
                }
            }
        }
    }

    ui.separator();
    ui.horizontal(|ui| {
        ui.toggle_value(&mut session.extra_shelf.picking_material_id, "Pick Mat-ID from 3D");
        ui.add(
            egui::DragValue::new(&mut session.extra_shelf.id_pick_tolerance)
                .speed(0.01)
                .range(0.02..=0.5)
                .prefix("Tol "),
        );
    });
}
