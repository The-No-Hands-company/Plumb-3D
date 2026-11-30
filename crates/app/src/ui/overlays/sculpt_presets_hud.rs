//! Sculpt Presets HUD (v2.14.0).
//!
//! Floating panel with:
//! - Brush preset grid (10 built-in presets, click to activate).
//! - Height map export (project → HeightMapData) and apply (displacement).
//! - Crease weight tools: auto by curvature, spread, invert, threshold, from mask.

use geo_kernel::{Axis3D, HeightMapData};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_presets_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;

    egui::Area::new(egui::Id::new("sculpt_presets_hud"))
        .fixed_pos(egui::pos2(10.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(22, 18, 14, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(255, 180, 60, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🖌 BRUSH PRESETS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(255, 180, 60)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                    ).frame(false))
                                    .on_hover_text("Close")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();

                        // ── Brush Presets Grid ──
                        ui.collapsing("Brush Presets", |ui| {
                            egui::Grid::new("preset_grid")
                                .num_columns(2)
                                .spacing([4.0, 3.0])
                                .show(ui, |ui| {
                                    let active_name = state.brush_presets.active_preset().name.clone();
                                    for (i, preset) in state.brush_presets.presets.iter().enumerate() {
                                        let is_active = preset.name == active_name;
                                        let color = if is_active {
                                            egui::Color32::from_rgb(255, 180, 60)
                                        } else {
                                            egui::Color32::LIGHT_GRAY
                                        };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(&preset.name).size(9.5).color(color),
                                        )
                                        .min_size(egui::vec2(96.0, 18.0));
                                        if ui.add(btn).on_hover_text(preset.description).clicked() {
                                            state.brush_presets.active = i;
                                        }
                                        if i % 2 == 1 { ui.end_row(); }
                                    }
                                });

                            ui.add_space(2.0);
                            let active = state.brush_presets.active_preset();
                            ui.label(
                                egui::RichText::new(format!(
                                    "Str: {:.2}  R: {:.2}  Lag: {:.2}",
                                    active.strength, active.radius, active.lazy_mouse_lag
                                ))
                                .size(8.5)
                                .weak(),
                            );
                        });

                        ui.separator();

                        // ── Height Map ──
                        ui.collapsing("Height Map", |ui| {
                            ui.label(egui::RichText::new("Resolution:").size(9.5).weak());
                            ui.add(egui::Slider::new(&mut state.height_map_resolution, 16usize..=256).text("px"));
                            ui.add(egui::Slider::new(&mut state.height_map_amplitude, 0.0_f32..=5.0).text("Amplitude"));
                            ui.horizontal(|ui| {
                                if ui.button("Export → Apply Y").on_hover_text("Bake height map and apply back as Y displacement").clicked() {
                                    op = Some("height_bake_y");
                                }
                                if ui.button("Export → Apply Z").on_hover_text("Bake height map and apply back as Z displacement").clicked() {
                                    op = Some("height_bake_z");
                                }
                            });
                        });

                        ui.separator();

                        // ── Crease Weights ──
                        ui.collapsing("Crease Weights", |ui| {
                            ui.add(egui::Slider::new(&mut state.crease_threshold, 0.0_f32..=1.0).text("Threshold"));
                            ui.horizontal(|ui| {
                                if ui.button("Auto by Curvature").on_hover_text("Set crease weight from mean curvature").clicked() {
                                    op = Some("crease_curvature");
                                }
                                if ui.button("Spread").on_hover_text("Diffuse crease weights to neighbours").clicked() {
                                    op = Some("crease_spread");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Invert").on_hover_text("1.0 − crease_weight for all edges").clicked() {
                                    op = Some("crease_invert");
                                }
                                if ui.button("Threshold").on_hover_text("Binarise at threshold").clicked() {
                                    op = Some("crease_threshold");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("From Mask").on_hover_text("Copy sculpt_mask → crease_weight").clicked() {
                                    op = Some("crease_from_mask");
                                }
                                if ui.button("Clear All").on_hover_text("Set all crease weights to 0").clicked() {
                                    op = Some("crease_clear");
                                }
                            });
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("🖌: Brush Presets panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_presets_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("height_bake_y") => apply_height_bake(state, Axis3D::Y),
        Some("height_bake_z") => apply_height_bake(state, Axis3D::Z),
        Some("crease_curvature") => do_crease_curvature(state),
        Some("crease_spread") => do_crease_spread(state),
        Some("crease_invert") => do_crease_invert(state),
        Some("crease_threshold") => do_crease_threshold(state),
        Some("crease_from_mask") => do_crease_from_mask(state),
        Some("crease_clear") => do_crease_clear(state),
        _ => {}
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn mark_dirty(state: &mut AppState) {
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

// ─── Ops ─────────────────────────────────────────────────────────────────────

fn apply_height_bake(state: &mut AppState, axis: Axis3D) {
    let resolution = state.height_map_resolution;
    let amplitude = state.height_map_amplitude;

    // Bake from immutable borrow.
    let hm: HeightMapData = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.to_height_map(axis, resolution)
    };

    // Apply via mutable borrow.
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.apply_height_map(&hm, amplitude * 0.1, axis);
    }
    mark_dirty(state);
    state.set_status_message(format!("Height map baked at {}px and applied", resolution));
}

fn do_crease_curvature(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.update_normals();
        mesh.auto_crease_by_curvature(1.0);
    }
    state.set_status_message("Crease weights set from curvature");
    state.window.request_redraw();
}

fn do_crease_spread(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.spread_crease_weight(2, 0.5);
    }
    state.set_status_message("Crease weights spread ×2");
    state.window.request_redraw();
}

fn do_crease_invert(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.invert_crease_weights();
    }
    state.set_status_message("Crease weights inverted");
    state.window.request_redraw();
}

fn do_crease_threshold(state: &mut AppState) {
    let threshold = state.crease_threshold;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.threshold_crease_weights(threshold);
    }
    state.set_status_message(format!("Crease weights thresholded at {:.2}", threshold));
    state.window.request_redraw();
}

fn do_crease_from_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.crease_from_mask();
    }
    state.set_status_message("Crease weights copied from sculpt mask");
    state.window.request_redraw();
}

fn do_crease_clear(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.clear_crease_weights();
    }
    state.set_status_message("All crease weights cleared");
    state.window.request_redraw();
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_preset_catalog_roundtrip() {
        let mut cat = geo_kernel::BrushPresetCatalog::default();
        assert!(cat.set_active("Grab"));
        assert_eq!(cat.active_preset().name, "Grab");
    }
}
