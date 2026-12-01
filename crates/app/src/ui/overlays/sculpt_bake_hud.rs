//! Sculpt Bake HUD (v2.18.0).
//!
//! Floating panel with:
//! - **Clip Brushes**: flatten to plane, clip to plane, pinch to crease,
//!   trim sphere, trim cylinder.
//! - **AO Bake**: bake ambient occlusion to sculpt mask or vertex colour.
//! - **Detail Projection**: project surface detail / colours / mask from a
//!   second mesh (the "detail source") onto the active mesh.

use core_math::Vec3;
use geo_kernel::Axis3D;
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_bake_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_bake_hud"))
        .fixed_pos(egui::pos2(240.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(20, 10, 28, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(180, 80, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(230.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("✂ CLIP / AO / PROJECT")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(180, 80, 255)),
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

                        // ── Clip Brushes ──
                        ui.collapsing("Clip Brushes", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Plane Y=").size(9.5));
                                ui.add(egui::DragValue::new(&mut state.clip_plane_d).speed(0.05));
                            });
                            ui.add(egui::Slider::new(&mut state.clip_brush_radius, 0.1_f32..=5.0).text("Radius"));
                            ui.add(egui::Slider::new(&mut state.clip_brush_strength, 0.0_f32..=1.0).text("Strength"));

                            ui.horizontal(|ui| {
                                if ui.button("Flatten↓Y").on_hover_text("Push vertices toward Y=d plane").clicked() {
                                    op = Some("flatten_plane");
                                }
                                if ui.button("Clip↓Y").on_hover_text("Delete faces below Y=d").clicked() {
                                    op = Some("clip_plane");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Pinch Crease").on_hover_text("Pull verts onto Y=d crease line").clicked() {
                                    op = Some("pinch_crease");
                                }
                                if ui.button("Trim Sphere").on_hover_text("Remove faces inside sphere at origin").clicked() {
                                    op = Some("trim_sphere");
                                }
                            });
                            if ui.button("Trim Cylinder Y").on_hover_text("Remove faces inside cylinder along Y").clicked() {
                                op = Some("trim_cylinder");
                            }
                        });

                        ui.separator();

                        // ── AO Bake ──
                        ui.collapsing("Ambient Occlusion", |ui| {
                            ui.add(egui::Slider::new(&mut state.ao_ray_count, 4u32..=64).text("Rays"));
                            ui.add(egui::Slider::new(&mut state.ao_strength, 0.0_f32..=1.0).text("Strength"));
                            ui.horizontal(|ui| {
                                if ui.button("Bake → Mask").on_hover_text("Write AO occlusion to sculpt mask").clicked() {
                                    op = Some("ao_to_mask");
                                }
                                if ui.button("Bake → Color").on_hover_text("Darken vertex colour by AO (cavity)").clicked() {
                                    op = Some("ao_to_color");
                                }
                            });
                            ui.label(egui::RichText::new(
                                format!("({} rays — {} quality)", state.ao_ray_count,
                                    if state.ao_ray_count < 16 { "preview" }
                                    else if state.ao_ray_count < 32 { "medium" }
                                    else { "quality" }))
                                .size(8.5).weak());
                        });

                        ui.separator();

                        // ── Detail Projection ──
                        ui.collapsing("Detail Projection", |ui| {
                            ui.add(egui::Slider::new(&mut state.project_search_radius, 0.1_f32..=3.0).text("Search radius"));
                            ui.add(egui::Slider::new(&mut state.project_strength, 0.0_f32..=1.0).text("Strength"));
                            if ui.button("Project Detail").on_hover_text(
                                "Transfer surface detail from scene's first other mesh").clicked() {
                                op = Some("project_detail");
                            }
                            ui.horizontal(|ui| {
                                if ui.button("Transfer Colors").on_hover_text("Copy vertex colours from source mesh").clicked() {
                                    op = Some("transfer_colors");
                                }
                                if ui.button("Transfer Mask").on_hover_text("Copy sculpt mask from source mesh").clicked() {
                                    op = Some("transfer_mask");
                                }
                            });
                            if ui.button("Snap to Surface").on_hover_text(
                                "Pull vertices onto nearest surface point of source mesh").clicked() {
                                op = Some("snap_surface");
                            }
                            ui.label(egui::RichText::new(
                                "Source = first other mesh in scene").size(8.5).weak());
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("✂: Clip / AO / Project panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_bake_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("flatten_plane")  => do_flatten_plane(state),
        Some("clip_plane")     => do_clip_plane(state),
        Some("pinch_crease")   => do_pinch_crease(state),
        Some("trim_sphere")    => do_trim_sphere(state),
        Some("trim_cylinder")  => do_trim_cylinder(state),
        Some("ao_to_mask")     => do_ao_to_mask(state),
        Some("ao_to_color")    => do_ao_to_color(state),
        Some("project_detail") => do_project_detail(state),
        Some("transfer_colors")=> do_transfer_colors(state),
        Some("transfer_mask")  => do_transfer_mask(state),
        Some("snap_surface")   => do_snap_surface(state),
        _ => {}
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn get_source_mesh(state: &AppState) -> Option<geo_kernel::Mesh> {
    let sel = state.selected_node?;
    for (id, node) in state.scene.nodes.iter() {
        if id == sel { continue; }
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            return Some(base_mesh.clone());
        }
    }
    None
}

fn mark_dirty(state: &mut AppState) {
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

// ─── Clip ops ────────────────────────────────────────────────────────────────

fn do_flatten_plane(state: &mut AppState) {
    let (d, r, s) = (state.clip_plane_d, state.clip_brush_radius, state.clip_brush_strength);
    if let Some(m) = get_mesh_mut(state) {
        m.flatten_to_plane(Vec3::ZERO, Vec3::Y, d, r, s);
    }
    mark_dirty(state);
    state.set_status_message(format!("Flatten to plane Y={:.2}", d));
}

fn do_clip_plane(state: &mut AppState) {
    let d = state.clip_plane_d;
    let n = get_mesh_mut(state).map(|m| m.clip_to_plane(Vec3::Y, d)).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Clipped {} faces below Y={:.2}", n, d));
}

fn do_pinch_crease(state: &mut AppState) {
    let (d, r, s) = (state.clip_plane_d, state.clip_brush_radius, state.clip_brush_strength);
    if let Some(m) = get_mesh_mut(state) { m.pinch_to_crease(Vec3::ZERO, Vec3::Y, d, r, s); }
    mark_dirty(state);
    state.set_status_message("Pinch to crease applied");
}

fn do_trim_sphere(state: &mut AppState) {
    let r = state.clip_brush_radius;
    let n = get_mesh_mut(state).map(|m| m.trim_sphere(Vec3::ZERO, r)).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Trimmed {} faces inside sphere r={:.2}", n, r));
}

fn do_trim_cylinder(state: &mut AppState) {
    let r = state.clip_brush_radius;
    let n = get_mesh_mut(state).map(|m| m.trim_cylinder(Vec3::ZERO, Axis3D::Y, r)).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Trimmed {} faces inside cylinder r={:.2}", n, r));
}

// ─── AO ops ──────────────────────────────────────────────────────────────────

fn do_ao_to_mask(state: &mut AppState) {
    let (rays, strength) = (state.ao_ray_count, state.ao_strength);
    if let Some(m) = get_mesh_mut(state) { m.apply_ao_to_mask(rays, 0.001, strength); }
    mark_dirty(state);
    state.set_status_message(format!("AO baked to mask ({} rays)", rays));
}

fn do_ao_to_color(state: &mut AppState) {
    let rays = state.ao_ray_count;
    if let Some(m) = get_mesh_mut(state) { m.apply_ao_to_color(rays, 0.001); }
    mark_dirty(state);
    state.set_status_message(format!("AO baked to vertex colour ({} rays)", rays));
}

// ─── Projection ops ──────────────────────────────────────────────────────────

fn do_project_detail(state: &mut AppState) {
    let (r, s) = (state.project_search_radius, state.project_strength);
    let source = get_source_mesh(state);
    if let Some(src) = source {
        if let Some(m) = get_mesh_mut(state) { m.project_detail_from(&src, r, s); }
        mark_dirty(state);
        state.set_status_message("Surface detail projected");
    } else {
        state.set_status_message("No source mesh found in scene");
    }
}

fn do_transfer_colors(state: &mut AppState) {
    let r = state.project_search_radius;
    let source = get_source_mesh(state);
    if let Some(src) = source {
        if let Some(m) = get_mesh_mut(state) { m.transfer_vertex_colors(&src, r); }
        mark_dirty(state);
        state.set_status_message("Vertex colours transferred");
    } else {
        state.set_status_message("No source mesh found in scene");
    }
}

fn do_transfer_mask(state: &mut AppState) {
    let r = state.project_search_radius;
    let source = get_source_mesh(state);
    if let Some(src) = source {
        if let Some(m) = get_mesh_mut(state) { m.transfer_sculpt_mask(&src, r); }
        mark_dirty(state);
        state.set_status_message("Sculpt mask transferred");
    } else {
        state.set_status_message("No source mesh found in scene");
    }
}

fn do_snap_surface(state: &mut AppState) {
    let (r, s) = (state.project_search_radius, state.project_strength);
    let source = get_source_mesh(state);
    if let Some(src) = source {
        if let Some(m) = get_mesh_mut(state) { m.snap_to_surface(&src, r, s); }
        mark_dirty(state);
        state.set_status_message("Snapped to surface");
    } else {
        state.set_status_message("No source mesh found in scene");
    }
}
