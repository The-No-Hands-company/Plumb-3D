//! Sculpt Repair HUD (v2.16.0).
//!
//! Floating panel with:
//! - Auto-smooth normal controls (smooth, flat, weighted, crease-weighted).
//! - Mesh repair operations (remove isolated verts, duplicate faces, zero-area faces).
//! - Surface dynamics (gravity sag, surface tension smooth, bulge, wrinkle, sphere relax).

use geo_kernel::{Axis3D, MeshRepairReport};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_repair_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_repair_hud"))
        .fixed_pos(egui::pos2(470.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 24, 18, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 220, 120, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🔧 REPAIR & DYNAMICS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 220, 120)),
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

                        // ── Auto-Smooth Normals ──
                        ui.collapsing("Auto-Smooth Normals", |ui| {
                            ui.add(egui::Slider::new(&mut state.normal_smooth_iterations, 1u32..=8).text("Iterations"));
                            ui.horizontal(|ui| {
                                if ui.button("Smooth").on_hover_text("Angle-weighted average normals").clicked() {
                                    op = Some("normals_smooth");
                                }
                                if ui.button("Flat").on_hover_text("Face normals (flat shading)").clicked() {
                                    op = Some("normals_flat");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Weighted").on_hover_text("Area-weighted face normals").clicked() {
                                    op = Some("normals_weighted");
                                }
                                if ui.button("Crease-blend").on_hover_text("Blend smooth/flat by crease weight").clicked() {
                                    op = Some("normals_crease");
                                }
                            });
                            if ui.button("Smooth Normals ×N").on_hover_text("Laplacian smooth of normals only").clicked() {
                                op = Some("normals_laplacian");
                            }
                        });

                        ui.separator();

                        // ── Mesh Repair ──
                        ui.collapsing("Mesh Repair", |ui| {
                            ui.add(egui::Slider::new(&mut state.repair_min_area, 0.0_f32..=0.01).text("Min area"));
                            ui.horizontal(|ui| {
                                if ui.button("Remove Isolated").on_hover_text("Delete vertices with no edges").clicked() {
                                    op = Some("repair_isolated");
                                }
                                if ui.button("Remove Dups").on_hover_text("Remove duplicate faces").clicked() {
                                    op = Some("repair_dups");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Remove Zero-Area").on_hover_text("Remove faces below min area").clicked() {
                                    op = Some("repair_zero_area");
                                }
                                if ui.button("Fix Normals").on_hover_text("Flip inverted faces").clicked() {
                                    op = Some("repair_normals");
                                }
                            });
                            if ui.button("Repair All").on_hover_text("Run all repair ops in sequence").clicked() {
                                op = Some("repair_all");
                            }
                        });

                        ui.separator();

                        // ── Surface Dynamics ──
                        ui.collapsing("Surface Dynamics", |ui| {
                            ui.add(egui::Slider::new(&mut state.dynamics_strength, 0.0_f32..=1.0).text("Strength"));
                            ui.add(egui::Slider::new(&mut state.dynamics_radius, 0.1_f32..=5.0).text("Radius"));
                            ui.horizontal(|ui| {
                                if ui.button("Gravity Sag Y").on_hover_text("Droop vertices under gravity (Y down)").clicked() {
                                    op = Some("dynamics_gravity");
                                }
                                if ui.button("Surface Tension").on_hover_text("Taubin volume-preserving smooth").clicked() {
                                    op = Some("dynamics_tension");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Bulge").on_hover_text("Inflate region from mesh centre").clicked() {
                                    op = Some("dynamics_bulge");
                                }
                                if ui.button("Wrinkle").on_hover_text("Add high-frequency noise displacement").clicked() {
                                    op = Some("dynamics_wrinkle");
                                }
                            });
                            if ui.button("Relax to Sphere").on_hover_text("Attract vertices toward unit sphere").clicked() {
                                op = Some("dynamics_sphere");
                            }
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("🔧: Repair & Dynamics panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_repair_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("normals_smooth")   => do_normals_smooth(state),
        Some("normals_flat")     => do_normals_flat(state),
        Some("normals_weighted") => do_normals_weighted(state),
        Some("normals_crease")   => do_normals_crease(state),
        Some("normals_laplacian") => do_normals_laplacian(state),
        Some("repair_isolated")  => do_repair_isolated(state),
        Some("repair_dups")      => do_repair_dups(state),
        Some("repair_zero_area") => do_repair_zero_area(state),
        Some("repair_normals")   => do_repair_normals(state),
        Some("repair_all")       => do_repair_all(state),
        Some("dynamics_gravity") => do_dynamics_gravity(state),
        Some("dynamics_tension") => do_dynamics_tension(state),
        Some("dynamics_bulge")   => do_dynamics_bulge(state),
        Some("dynamics_wrinkle") => do_dynamics_wrinkle(state),
        Some("dynamics_sphere")  => do_dynamics_sphere(state),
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

// ─── Normal ops ──────────────────────────────────────────────────────────────

fn do_normals_smooth(state: &mut AppState) {
    if let Some(m) = get_mesh_mut(state) { m.set_smooth_shading(); }
    state.set_status_message("Smooth shading normals applied");
    state.window.request_redraw();
}
fn do_normals_flat(state: &mut AppState) {
    if let Some(m) = get_mesh_mut(state) { m.set_flat_shading(); }
    state.set_status_message("Flat shading normals applied");
    state.window.request_redraw();
}
fn do_normals_weighted(state: &mut AppState) {
    if let Some(m) = get_mesh_mut(state) { m.apply_weighted_normals(); }
    state.set_status_message("Area-weighted normals applied");
    state.window.request_redraw();
}
fn do_normals_crease(state: &mut AppState) {
    if let Some(m) = get_mesh_mut(state) { m.crease_weighted_normals(); }
    state.set_status_message("Crease-blended normals applied");
    state.window.request_redraw();
}
fn do_normals_laplacian(state: &mut AppState) {
    let iters = state.normal_smooth_iterations;
    if let Some(m) = get_mesh_mut(state) { m.smooth_normals(iters); }
    state.set_status_message(format!("Normal smoothing ×{} applied", iters));
    state.window.request_redraw();
}

// ─── Repair ops ──────────────────────────────────────────────────────────────

fn do_repair_isolated(state: &mut AppState) {
    let n = get_mesh_mut(state).map(|m| m.remove_isolated_vertices()).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Removed {} isolated vertices", n));
}
fn do_repair_dups(state: &mut AppState) {
    let n = get_mesh_mut(state).map(|m| m.remove_duplicate_faces()).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Removed {} duplicate faces", n));
}
fn do_repair_zero_area(state: &mut AppState) {
    let min = state.repair_min_area;
    let n = get_mesh_mut(state).map(|m| m.remove_zero_area_faces(min)).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Removed {} zero-area faces", n));
}
fn do_repair_normals(state: &mut AppState) {
    let n = get_mesh_mut(state).map(|m| m.fix_inverted_normals()).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Flipped {} inverted face normals", n));
}
fn do_repair_all(state: &mut AppState) {
    let min = state.repair_min_area;
    let report: MeshRepairReport = get_mesh_mut(state)
        .map(|m| m.repair_all(min))
        .unwrap_or_default();
    mark_dirty(state);
    state.set_status_message(format!(
        "Repair: {}v {}f {}z {}n",
        report.isolated_vertices_removed,
        report.duplicate_faces_removed,
        report.zero_area_faces_removed,
        report.normals_flipped,
    ));
}

// ─── Dynamics ops ────────────────────────────────────────────────────────────

fn do_dynamics_gravity(state: &mut AppState) {
    let strength = state.dynamics_strength;
    if let Some(m) = get_mesh_mut(state) { m.gravity_sag(strength, Axis3D::Y); }
    mark_dirty(state);
    state.set_status_message("Gravity sag applied along Y");
}
fn do_dynamics_tension(state: &mut AppState) {
    let strength = state.dynamics_strength;
    if let Some(m) = get_mesh_mut(state) {
        m.surface_tension_smooth(2, 0.5 * strength, -0.53 * strength);
    }
    mark_dirty(state);
    state.set_status_message("Surface tension smooth applied");
}
fn do_dynamics_bulge(state: &mut AppState) {
    let (strength, radius) = (state.dynamics_strength, state.dynamics_radius);
    if let Some(m) = get_mesh_mut(state) {
        m.update_normals();
        m.bulge(core_math::Vec3::ZERO, radius, strength);
    }
    mark_dirty(state);
    state.set_status_message("Bulge applied from mesh origin");
}
fn do_dynamics_wrinkle(state: &mut AppState) {
    let strength = state.dynamics_strength;
    if let Some(m) = get_mesh_mut(state) {
        m.update_normals();
        m.wrinkle_displace(strength * 0.1, 42);
    }
    mark_dirty(state);
    state.set_status_message("Wrinkle noise displacement applied");
}
fn do_dynamics_sphere(state: &mut AppState) {
    let strength = state.dynamics_strength;
    if let Some(m) = get_mesh_mut(state) {
        m.relax_to_sphere(core_math::Vec3::ZERO, 1.0, strength * 0.1);
    }
    mark_dirty(state);
    state.set_status_message("Relaxed toward unit sphere");
}
