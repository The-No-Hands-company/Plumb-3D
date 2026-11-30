//! Sculpt Analytics & Geodesic Mask HUD (v2.11.0).
//!
//! Floating panel with:
//! - Live mesh statistics (vertex/face/edge count, area, volume, bbox, valence).
//! - Geodesic distance mask controls (pick-nearest-to-camera, max-dist, ring).
//! - Topology-aware smooth buttons (HC-Laplacian, Taubin, Cotangent).

use core_math::Vec3;
use geo_kernel::{analyze_mesh, MeshAnalyticsReport};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_analytics_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;

    // Compute analytics from the current mesh (immutable borrow).
    let report: Option<MeshAnalyticsReport> = {
        let sel_id = state.selected_node;
        sel_id.and_then(|id| {
            let node = state.scene.nodes.get(id)?;
            let NodeData::Mesh { base_mesh, .. } = &node.data else { return None };
            Some(analyze_mesh(base_mesh))
        })
    };

    egui::Area::new(egui::Id::new("sculpt_analytics_hud"))
        .fixed_pos(egui::pos2(10.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 28, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(100, 160, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(215.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("📊 ANALYTICS & GEO MASK")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(100, 160, 255)),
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

                        // ── Mesh stats ──
                        ui.collapsing("Mesh Statistics", |ui| {
                            if let Some(ref r) = report {
                                egui::Grid::new("analytics_grid")
                                    .num_columns(2)
                                    .spacing([6.0, 2.0])
                                    .show(ui, |ui| {
                                        label_row(ui, "Vertices", &r.vertex_count.to_string());
                                        label_row(ui, "Faces", &r.face_count.to_string());
                                        label_row(ui, "Edges", &r.edge_count.to_string());
                                        label_row(ui, "Euler χ", &r.euler_characteristic.to_string());
                                        label_row(ui, "Area", &format!("{:.3}", r.surface_area));
                                        label_row(ui, "Volume", &format!("{:.3}", r.volume));
                                        label_row(ui, "Valence (avg)", &format!("{:.2}", r.mean_valence));
                                        label_row(ui, "Edge (avg)", &format!("{:.4}", r.mean_edge_length));
                                        label_row(ui, "Edge (min/max)", &format!("{:.3}/{:.3}", r.min_edge_length, r.max_edge_length));
                                        let size = r.bbox_size();
                                        label_row(ui, "BBox W×H×D", &format!("{:.2}×{:.2}×{:.2}", size.x, size.y, size.z));
                                        label_row(ui, "Aspect ratio >4", &format!("{:.1}%", r.high_aspect_ratio_fraction * 100.0));
                                        label_row(ui, "Non-manifold edges", &r.non_manifold_edge_count.to_string());
                                    });
                            } else {
                                ui.label(egui::RichText::new("No mesh selected").size(9.5).weak());
                            }
                        });

                        ui.separator();

                        // ── Geodesic mask ──
                        ui.collapsing("Geodesic Mask", |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.geodesic_max_dist, 0.1..=20.0)
                                    .text("Max Dist"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.geodesic_strength, 0.0..=1.0)
                                    .text("Strength"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.geodesic_ring, 1u32..=16)
                                    .text("Ring"),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Gradient from Nearest")
                                    .on_hover_text("Mask from vertex nearest to scene origin")
                                    .clicked()
                                {
                                    op = Some("geo_gradient");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Ring Select")
                                    .on_hover_text("Select topology ring at given hop distance")
                                    .clicked()
                                {
                                    op = Some("geo_ring");
                                }
                                if ui.button("Clear Mask").on_hover_text("Set all sculpt_mask to 0").clicked() {
                                    op = Some("clear_mask");
                                }
                            });
                        });

                        ui.separator();

                        // ── Topology smooth ──
                        ui.collapsing("Topo Smooth", |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.topo_smooth_iterations, 1u32..=20)
                                    .text("Iterations"),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .button("HC-Laplacian")
                                    .on_hover_text("Bias-corrected Laplacian (reduces shrinkage)")
                                    .clicked()
                                {
                                    op = Some("hc_smooth");
                                }
                                if ui
                                    .button("Taubin λ–μ")
                                    .on_hover_text("Volume-preserving two-pass smooth")
                                    .clicked()
                                {
                                    op = Some("taubin");
                                }
                            });
                            if ui
                                .button("Cotangent")
                                .on_hover_text("Geometry-aware inverse-distance-weighted smooth")
                                .clicked()
                            {
                                op = Some("cot_smooth");
                            }
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("📊: Analytics & Geodesic panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_analytics_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("geo_gradient") => apply_geodesic_gradient(state),
        Some("geo_ring") => apply_geodesic_ring(state),
        Some("clear_mask") => clear_sculpt_mask(state),
        Some("hc_smooth") => run_hc_smooth(state),
        Some("taubin") => run_taubin(state),
        Some("cot_smooth") => run_cot_smooth(state),
        _ => {}
    }
}

fn label_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(egui::RichText::new(label).size(9.5).weak());
    ui.label(egui::RichText::new(value).size(9.5));
    ui.end_row();
}

// ─── Ops ─────────────────────────────────────────────────────────────────────

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn nearest_to_origin(state: &AppState) -> Option<geo_kernel::VertexKey> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return None };
    base_mesh.nearest_vertex(Vec3::ZERO)
}

fn apply_geodesic_gradient(state: &mut AppState) {
    let seed = match nearest_to_origin(state) {
        Some(k) => k,
        None => return,
    };
    let max_dist = state.geodesic_max_dist;
    let strength = state.geodesic_strength;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.mask_by_geodesic_distance(seed, max_dist, strength);
    }
    state.set_status_message("Geodesic gradient mask applied");
    state.window.request_redraw();
}

fn apply_geodesic_ring(state: &mut AppState) {
    let seed = match nearest_to_origin(state) {
        Some(k) => k,
        None => return,
    };
    let ring = state.geodesic_ring;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.mask_geodesic_ring(seed, ring);
    }
    state.set_status_message(format!("Geodesic ring {} selected", ring));
    state.window.request_redraw();
}

fn clear_sculpt_mask(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        for v in mesh.vertices.values_mut() {
            v.sculpt_mask = 0.0;
        }
    }
    state.set_status_message("Sculpt mask cleared");
    state.window.request_redraw();
}

fn run_hc_smooth(state: &mut AppState) {
    let iters = state.topo_smooth_iterations;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.hc_laplacian_smooth(iters, 0.5, 0.5);
    }
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.set_status_message(format!("HC-Laplacian smooth ×{}", iters));
    state.window.request_redraw();
}

fn run_taubin(state: &mut AppState) {
    let iters = state.topo_smooth_iterations;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.taubin_smooth(iters, 0.5, -0.53);
    }
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.set_status_message(format!("Taubin λ–μ smooth ×{}", iters));
    state.window.request_redraw();
}

fn run_cot_smooth(state: &mut AppState) {
    let iters = state.topo_smooth_iterations;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.cotangent_smooth(iters, 0.5);
    }
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.set_status_message(format!("Cotangent smooth ×{}", iters));
    state.window.request_redraw();
}

#[cfg(test)]
mod tests {
    use geo_kernel::analyze_mesh;
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_analyze_mesh_roundtrip() {
        let mesh = Primitives::create_cube(2.0);
        let r = analyze_mesh(&mesh);
        assert_eq!(r.vertex_count, 8);
        assert_eq!(r.face_count, 6);
        assert!(r.surface_area > 0.0);
    }
}
