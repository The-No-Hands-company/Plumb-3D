//! Alpha Stamp HUD (v2.9.0).
//!
//! Floating panel to pick and configure the active brush alpha stamp.
//! Also exposes Smooth-Region and Grab brush quick-actions.

use geo_kernel::{AlphaStamp, BrushFalloff};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_alpha_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let mut preview_stamp = state.alpha_stamp_kind.clone();
    let mut stamp_size = state.alpha_stamp_size;
    let mut stamp_strength = state.alpha_stamp_strength;

    let hud_pos = egui::pos2(10.0, 50.0);

    egui::Area::new(egui::Id::new("sculpt_alpha_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 14, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(255, 180, 60, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(205.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("◉ ALPHA STAMP")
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

                        // ── Stamp shape picker ──
                        ui.label(egui::RichText::new("Stamp Shape").size(9.5).weak());
                        ui.horizontal_wrapped(|ui| {
                            for &kind in &["Circle", "Square", "Diamond", "Noise", "Dots"] {
                                let active = preview_stamp == kind;
                                let color = if active {
                                    egui::Color32::from_rgb(255, 180, 60)
                                } else {
                                    egui::Color32::GRAY
                                };
                                if ui
                                    .add(
                                        egui::Button::new(egui::RichText::new(kind).size(9.5).color(color))
                                            .min_size(egui::vec2(55.0, 20.0)),
                                    )
                                    .clicked()
                                {
                                    preview_stamp = kind.to_string();
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // ── Stamp parameters ──
                        ui.add(egui::Slider::new(&mut stamp_size, 16..=128).text("Resolution"));
                        ui.add(egui::Slider::new(&mut stamp_strength, 0.01..=1.0).text("Strength"));

                        ui.separator();

                        // ── Apply stamp ──
                        if ui
                            .button(egui::RichText::new("Apply Alpha Stamp Brush").size(9.5))
                            .on_hover_text("Stamp the alpha shape onto the mesh at the current brush position")
                            .clicked()
                        {
                            op = Some("stamp");
                        }

                        ui.separator();

                        // ── Smooth region ops ──
                        ui.collapsing("Smooth Region Ops", |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Smooth Mask×3").on_hover_text("Laplacian smooth masked area × 3 iterations").clicked() {
                                    op = Some("smooth");
                                }
                                if ui.button("Relax×3").on_hover_text("Tangential relax masked area").clicked() {
                                    op = Some("relax");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Inflate +").on_hover_text("Inflate masked region along normals").clicked() {
                                    op = Some("inflate_pos");
                                }
                                if ui.button("Deflate −").on_hover_text("Deflate masked region along normals").clicked() {
                                    op = Some("inflate_neg");
                                }
                            });
                            if ui.button("Flatten Region").on_hover_text("Flatten masked vertices to their average plane").clicked() {
                                op = Some("flatten");
                            }
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("A: Alpha stamp panel").size(8.5).weak());
                    });
                });
        });

    // Write settings back.
    state.alpha_stamp_kind = preview_stamp;
    state.alpha_stamp_size = stamp_size;
    state.alpha_stamp_strength = stamp_strength;

    if close_hud {
        state.sculpt_alpha_hud_active = false;
        state.window.request_redraw();
    }

    // ── Execute mesh ops ──
    match op {
        Some("stamp") => apply_stamp(state),
        Some("smooth") => smooth_region(state),
        Some("relax") => relax_region(state),
        Some("inflate_pos") => inflate_region(state, true),
        Some("inflate_neg") => inflate_region(state, false),
        Some("flatten") => flatten_region(state),
        _ => {}
    }
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn apply_stamp(state: &mut AppState) {
    let stamp = build_stamp(&state.alpha_stamp_kind, state.alpha_stamp_size as usize);
    let strength = state.alpha_stamp_strength;
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
    // Stamp at the mesh centroid as a one-shot preview; in-stroke use is handled per hit.
    let centroid: core_math::Vec3 = base_mesh.vertices.values().fold(core_math::Vec3::ZERO, |a, v| a + v.position)
        / base_mesh.vertices.len().max(1) as f32;
    base_mesh.update_normals();
    let avg_normal = base_mesh.vertices.values().fold(core_math::Vec3::ZERO, |a, v| a + v.normal)
        / base_mesh.vertices.len().max(1) as f32;
    let bounds = base_mesh.vertices.values()
        .map(|v| (v.position - centroid).length())
        .fold(0.0_f32, f32::max);
    base_mesh.apply_alpha_stamp_brush(centroid, avg_normal, bounds, strength, &stamp, BrushFalloff::Smooth);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Alpha stamp applied");
    state.window.request_redraw();
}

fn smooth_region(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.smooth_masked_region(3, 0.1, 0.5);
    }
    state.set_status_message("Smooth × 3 applied to masked region");
    state.window.request_redraw();
}

fn relax_region(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.relax_masked_region(3, 0.1);
    }
    state.set_status_message("Relax × 3 applied to masked region");
    state.window.request_redraw();
}

fn inflate_region(state: &mut AppState, positive: bool) {
    if let Some(mesh) = get_mesh_mut(state) {
        let amount = if positive { 0.05 } else { -0.05 };
        mesh.inflate_masked_region(amount, 0.1);
    }
    state.set_status_message(if positive { "Inflate applied" } else { "Deflate applied" });
    state.window.request_redraw();
}

fn flatten_region(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.flatten_masked_region(0.1);
    }
    state.set_status_message("Flatten applied to masked region");
    state.window.request_redraw();
}

fn build_stamp(kind: &str, size: usize) -> AlphaStamp {
    let sz = size.clamp(16, 128);
    match kind {
        "Square" => AlphaStamp::square(sz),
        "Diamond" => AlphaStamp::diamond(sz),
        "Noise" => AlphaStamp::noise(sz, 42),
        "Dots" => AlphaStamp::dots(sz, 12, 7),
        _ => AlphaStamp::circle_gradient(sz),
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::AlphaStamp;

    #[test]
    fn test_build_all_stamp_kinds_smoke() {
        for kind in &["Circle", "Square", "Diamond", "Noise", "Dots"] {
            let s = match *kind {
                "Square" => AlphaStamp::square(32),
                "Diamond" => AlphaStamp::diamond(32),
                "Noise" => AlphaStamp::noise(32, 1),
                "Dots" => AlphaStamp::dots(32, 5, 1),
                _ => AlphaStamp::circle_gradient(32),
            };
            assert_eq!(s.data.len(), 32 * 32, "stamp {} wrong size", kind);
        }
    }
}
