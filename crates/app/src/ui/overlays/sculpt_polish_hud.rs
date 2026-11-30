//! Sculpt Polish HUD (v2.13.0).
//!
//! Floating panel with:
//! - Mesh weld & cleanup ops (weld, remove degenerates, dissolve flat, snap to grid).
//! - Polypaint tools (blur, sharpen, smear, invert, desaturate, fill).
//! - Stroke jitter settings (position, angle, strength jitter; lazy mouse lag).

use core_math::Vec3;
use geo_kernel::BrushFalloff;
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_polish_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;

    egui::Area::new(egui::Id::new("sculpt_polish_hud"))
        .fixed_pos(egui::pos2(10.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 24, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 220, 160, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(215.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("✨ POLISH")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 220, 160)),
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

                        // ── Mesh Cleanup ──
                        ui.collapsing("Mesh Cleanup", |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.weld_threshold, 0.0001_f32..=0.5)
                                    .text("Weld Dist"),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Weld Vertices").on_hover_text("Merge vertices within weld distance").clicked() {
                                    op = Some("weld");
                                }
                                if ui.button("Remove Degen").on_hover_text("Remove zero-area faces").clicked() {
                                    op = Some("remove_degen");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Dissolve Flat").on_hover_text("Clear sharpness on coplanar edges (< 5°)").clicked() {
                                    op = Some("dissolve_flat");
                                }
                                if ui.button("Snap Grid").on_hover_text("Snap vertices to 0.1 grid").clicked() {
                                    op = Some("snap_grid");
                                }
                            });
                        });

                        ui.separator();

                        // ── Polypaint ──
                        ui.collapsing("Vertex Color Tools", |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Blur Colors").on_hover_text("Laplacian smooth vertex colors").clicked() {
                                    op = Some("blur_colors");
                                }
                                if ui.button("Sharpen").on_hover_text("Unsharp-mask sharpening on vertex colors").clicked() {
                                    op = Some("sharpen_colors");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Invert").on_hover_text("Invert RGB channels").clicked() {
                                    op = Some("invert_colors");
                                }
                                if ui.button("Desaturate").on_hover_text("Convert to greyscale").clicked() {
                                    op = Some("desaturate_colors");
                                }
                            });
                            if ui.button("Fill Red").on_hover_text("Fill all vertices with red (demo)").clicked() {
                                op = Some("fill_red");
                            }
                        });

                        ui.separator();

                        // ── Stroke Jitter ──
                        ui.collapsing("Stroke Jitter", |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.stroke_jitter.position_jitter, 0.0..=1.0)
                                    .text("Position"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.stroke_jitter.angle_jitter, 0.0..=std::f32::consts::PI)
                                    .text("Angle"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.stroke_jitter.strength_jitter, 0.0..=1.0)
                                    .text("Strength"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.lazy_mouse_lag, 0.05_f32..=1.0)
                                    .text("Lazy Mouse"),
                            );
                            ui.label(
                                egui::RichText::new("Jitter applies on each brush stroke event.")
                                    .size(8.5)
                                    .weak(),
                            );
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("✨: Polish panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_polish_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("weld") => do_weld(state),
        Some("remove_degen") => do_remove_degen(state),
        Some("dissolve_flat") => do_dissolve_flat(state),
        Some("snap_grid") => do_snap_grid(state),
        Some("blur_colors") => do_blur_colors(state),
        Some("sharpen_colors") => do_sharpen_colors(state),
        Some("invert_colors") => do_invert_colors(state),
        Some("desaturate_colors") => do_desaturate_colors(state),
        Some("fill_red") => do_fill_red(state),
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

fn do_weld(state: &mut AppState) {
    let threshold = state.weld_threshold;
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.weld_vertices(threshold);
        state.set_status_message(format!("Welded {} vertex positions", n));
    }
    mark_dirty(state);
}

fn do_remove_degen(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.remove_degenerate_faces(1e-6);
        state.set_status_message(format!("Removed {} degenerate faces", n));
    }
    mark_dirty(state);
}

fn do_dissolve_flat(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.update_normals();
        let n = mesh.dissolve_flat_edges(0.087); // ≈ 5°
        state.set_status_message(format!("Dissolved {} flat edges", n));
    }
    state.window.request_redraw();
}

fn do_snap_grid(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.snap_to_grid(0.1);
        state.set_status_message(format!("Snapped {} vertices to 0.1 grid", n));
    }
    mark_dirty(state);
}

fn do_blur_colors(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.blur_vertex_colors(3, 0.5);
    }
    state.set_status_message("Vertex colors blurred ×3");
    mark_dirty(state);
}

fn do_sharpen_colors(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.sharpen_vertex_colors(2, 0.5);
    }
    state.set_status_message("Vertex colors sharpened ×2");
    mark_dirty(state);
}

fn do_invert_colors(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.invert_vertex_colors();
    }
    state.set_status_message("Vertex colors inverted");
    mark_dirty(state);
}

fn do_desaturate_colors(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.desaturate_vertex_colors(1.0);
    }
    state.set_status_message("Vertex colors desaturated to greyscale");
    mark_dirty(state);
}

fn do_fill_red(state: &mut AppState) {
    let center = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        let n = base_mesh.vertices.len().max(1) as f32;
        base_mesh.vertices.values().fold(Vec3::ZERO, |a, v| a + v.position) / n
    };
    if let Some(mesh) = get_mesh_mut(state) {
        let radius = mesh.vertices.values()
            .map(|v| (v.position - center).length())
            .fold(0.0_f32, f32::max)
            .max(0.1);
        mesh.fill_vertex_color(center, radius, [1.0, 0.0, 0.0], 1.0, BrushFalloff::Smooth);
    }
    state.set_status_message("Filled vertex colors with red");
    mark_dirty(state);
}

#[cfg(test)]
mod tests {
    use geo_kernel::StrokeJitterSettings;

    #[test]
    fn test_stroke_jitter_defaults() {
        let s = StrokeJitterSettings::default();
        assert_eq!(s.position_jitter, 0.0);
        assert_eq!(s.strength_jitter, 0.0);
    }
}
