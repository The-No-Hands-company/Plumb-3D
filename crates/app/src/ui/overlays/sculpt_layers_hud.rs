//! Sculpt Layers HUD (v2.15.0).
//!
//! Floating panel with:
//! - Sculpt layer list (add, delete, rename, opacity slider, mute toggle).
//! - Flatten all / apply active layer buttons.
//! - UV island mask controls (u0/v0, u1/v1, strength).
//! - Boundary ops: fill all holes, mask boundary vertices.

use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_layers_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_layers_hud"))
        .fixed_pos(egui::pos2(240.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 160, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🗂 SCULPT LAYERS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 160, 255)),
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

                        // ── Layer List ──
                        ui.collapsing("Layers", |ui| {
                            render_layer_list(ui, state, &mut op);
                        });

                        ui.separator();

                        // ── UV Island Mask ──
                        ui.collapsing("UV Island Mask", |ui| {
                            egui::Grid::new("uv_grid")
                                .num_columns(2)
                                .spacing([4.0, 2.0])
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("U min").size(9.5).weak());
                                    ui.add(egui::Slider::new(&mut state.uv_mask_u0, 0.0_f32..=1.0));
                                    ui.end_row();
                                    ui.label(egui::RichText::new("V min").size(9.5).weak());
                                    ui.add(egui::Slider::new(&mut state.uv_mask_v0, 0.0_f32..=1.0));
                                    ui.end_row();
                                    ui.label(egui::RichText::new("U max").size(9.5).weak());
                                    ui.add(egui::Slider::new(&mut state.uv_mask_u1, 0.0_f32..=1.0));
                                    ui.end_row();
                                    ui.label(egui::RichText::new("V max").size(9.5).weak());
                                    ui.add(egui::Slider::new(&mut state.uv_mask_v1, 0.0_f32..=1.0));
                                    ui.end_row();
                                    ui.label(egui::RichText::new("Strength").size(9.5).weak());
                                    ui.add(egui::Slider::new(&mut state.uv_mask_strength, 0.0_f32..=1.0));
                                    ui.end_row();
                                });
                            ui.horizontal(|ui| {
                                if ui.button("Mask Inside").on_hover_text("Mask vertices inside the UV region").clicked() {
                                    op = Some("uv_mask_inside");
                                }
                                if ui.button("Mask Outside").on_hover_text("Mask vertices outside the UV region").clicked() {
                                    op = Some("uv_mask_outside");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Mask Stretch").on_hover_text("Mask by UV stretch distortion").clicked() {
                                    op = Some("uv_mask_stretch");
                                }
                                if ui.button("Mask Seams").on_hover_text("Mask UV seam edges").clicked() {
                                    op = Some("uv_mask_seams");
                                }
                            });
                        });

                        ui.separator();

                        // ── Boundary Ops ──
                        ui.collapsing("Boundary Ops", |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Fill All Holes").on_hover_text("Fan-triangulate every open boundary loop").clicked() {
                                    op = Some("fill_holes");
                                }
                                if ui.button("Mask Boundary").on_hover_text("Set sculpt_mask on boundary vertices").clicked() {
                                    op = Some("mask_boundary");
                                }
                            });
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("🗂: Layers panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_layers_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("layer_add")       => do_layer_add(state),
        Some("layer_flatten")   => do_layer_flatten(state),
        Some("uv_mask_inside")  => do_uv_mask_inside(state),
        Some("uv_mask_outside") => do_uv_mask_outside(state),
        Some("uv_mask_stretch") => do_uv_mask_stretch(state),
        Some("uv_mask_seams")   => do_uv_mask_seams(state),
        Some("fill_holes")      => do_fill_holes(state),
        Some("mask_boundary")   => do_mask_boundary(state),
        _ => {}
    }
}

// ─── Layer list sub-panel ─────────────────────────────────────────────────────

fn render_layer_list(ui: &mut egui::Ui, state: &mut AppState, op: &mut Option<&'static str>) {
    ui.horizontal(|ui| {
        if ui.button("+ Add Layer").clicked() { *op = Some("layer_add"); }
        if ui.button("Flatten All").on_hover_text("Apply all layers to base mesh").clicked() {
            *op = Some("layer_flatten");
        }
    });
    ui.add_space(2.0);

    let count = state.sculpt_layers.len();
    if count == 0 {
        ui.label(egui::RichText::new("No layers").size(9.0).weak());
        return;
    }

    let active_id = state.sculpt_layers.active_layer_id();
    let mut delete_id: Option<u64> = None;
    let mut set_active_id: Option<u64> = None;

    for layer in state.sculpt_layers.layers_mut() {
        ui.horizontal(|ui| {
            let is_active = active_id == Some(layer.id);
            let name_color = if is_active {
                egui::Color32::from_rgb(80, 160, 255)
            } else {
                egui::Color32::LIGHT_GRAY
            };
            if ui.add(
                egui::Button::new(egui::RichText::new(&layer.name).size(9.0).color(name_color))
                    .min_size(egui::vec2(80.0, 16.0)),
            ).clicked() {
                set_active_id = Some(layer.id);
            }
            // Mute toggle
            let mute_lbl = if layer.is_muted { "●" } else { "○" };
            if ui.small_button(mute_lbl).on_hover_text("Mute/Unmute layer").clicked() {
                layer.is_muted = !layer.is_muted;
            }
            // Opacity
            ui.add(egui::Slider::new(&mut layer.opacity, 0.0_f32..=1.0).show_value(false));
            // Delete
            if ui.small_button("✕").on_hover_text("Delete layer").clicked() {
                delete_id = Some(layer.id);
            }
        });
    }
    if let Some(sid) = set_active_id {
        state.sculpt_layers.set_active_layer_id(sid);
    }
    if let Some(did) = delete_id {
        state.sculpt_layers.remove_layer(did);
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

fn do_layer_add(state: &mut AppState) {
    let n = state.sculpt_layers.len() + 1;
    state.sculpt_layers.add_layer(&format!("Layer {}", n));
    state.set_status_message(format!("Layer {} added", n));
    state.window.request_redraw();
}

fn do_layer_flatten(state: &mut AppState) {
    let Some(node_id) = state.selected_node else { return };
    let layer_count = state.sculpt_layers.len();

    // Collect layers (immutable borrow on sculpt_layers).
    let layers: Vec<geo_kernel::SculptLayer> = state.sculpt_layers.layers().to_vec();

    // Apply to mesh (mutable borrow on scene).
    {
        let Some(node) = state.scene.nodes.get_mut(node_id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };
        for layer in &layers {
            base_mesh.apply_sculpt_layer(layer);
        }
    }
    state.sculpt_layers.flatten_all("base");
    mark_dirty(state);
    state.set_status_message(format!("Flattened {} layers to base mesh", layer_count));
}

fn do_uv_mask_inside(state: &mut AppState) {
    let (u0, v0, u1, v1, strength) = (
        state.uv_mask_u0, state.uv_mask_v0,
        state.uv_mask_u1, state.uv_mask_v1,
        state.uv_mask_strength,
    );
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_by_uv_region(u0, v0, u1, v1, strength);
        state.set_status_message(format!("UV mask: {} vertices masked inside region", n));
    }
    state.window.request_redraw();
}

fn do_uv_mask_outside(state: &mut AppState) {
    let (u0, v0, u1, v1, strength) = (
        state.uv_mask_u0, state.uv_mask_v0,
        state.uv_mask_u1, state.uv_mask_v1,
        state.uv_mask_strength,
    );
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_outside_uv_region(u0, v0, u1, v1, strength);
        state.set_status_message(format!("UV mask: {} vertices masked outside region", n));
    }
    state.window.request_redraw();
}

fn do_uv_mask_stretch(state: &mut AppState) {
    let strength = state.uv_mask_strength;
    if let Some(mesh) = get_mesh_mut(state) {
        mesh.mask_uv_stretch(strength);
    }
    state.set_status_message("UV stretch mask applied");
    state.window.request_redraw();
}

fn do_uv_mask_seams(state: &mut AppState) {
    let strength = state.uv_mask_strength;
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_uv_seams(strength);
        state.set_status_message(format!("UV seam mask: {} seam vertices masked", n));
    }
    state.window.request_redraw();
}

fn do_fill_holes(state: &mut AppState) {
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.fill_all_holes();
        state.set_status_message(format!("Filled {} boundary hole(s)", n));
    }
    mark_dirty(state);
}

fn do_mask_boundary(state: &mut AppState) {
    let strength = state.uv_mask_strength;
    if let Some(mesh) = get_mesh_mut(state) {
        let n = mesh.mask_boundary_vertices(strength);
        state.set_status_message(format!("Masked {} boundary vertices", n));
    }
    state.window.request_redraw();
}
