//! Sculpt Performance HUD (v2.17.0).
//!
//! Floating panel showing real-time mesh statistics and performance controls:
//! - Vertex / edge / face counts.
//! - Spatial-hash status (cell size, entry count).
//! - Mesh simplification slider (target ratio) with one-click apply.
//! - Deferred-normals mode toggle: when ON, brush handlers defer full
//!   `update_normals()` to end-of-stroke; reduces per-stroke cost on
//!   dense meshes.
//! - LOD level generation (1–4 levels) for viewport switching.

use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_perf_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    // Gather stats once before the closure borrows state.
    let (vert_count, edge_count, face_count) = get_mesh_stats(state);

    egui::Area::new(egui::Id::new("sculpt_perf_hud"))
        .fixed_pos(egui::pos2(700.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(10, 10, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 160, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.vertical(|ui| {
                        // ── Title ──
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⚡ PERF & LOD")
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

                        // ── Mesh Stats ──
                        ui.collapsing("Mesh Stats", |ui| {
                            ui.label(egui::RichText::new(
                                format!("Vertices : {}", vert_count)).size(10.0).monospace());
                            ui.label(egui::RichText::new(
                                format!("Edges    : {}", edge_count)).size(10.0).monospace());
                            ui.label(egui::RichText::new(
                                format!("Faces    : {}", face_count)).size(10.0).monospace());
                            let ratio = if vert_count > 0 {
                                face_count as f32 / vert_count as f32
                            } else { 0.0 };
                            ui.label(egui::RichText::new(
                                format!("F/V ratio: {:.2}", ratio)).size(10.0).monospace());
                        });

                        ui.separator();

                        // ── Deferred Normals ──
                        ui.collapsing("Deferred Normals", |ui| {
                            let dn = state.deferred_normals_enabled;
                            let label = if dn { "Deferred: ON  (fast)" } else { "Deferred: OFF (accurate)" };
                            if ui.selectable_label(dn, egui::RichText::new(label).size(10.0))
                                .on_hover_text("Defer normal recompute to end-of-stroke; faster on dense meshes")
                                .clicked()
                            {
                                state.deferred_normals_enabled = !dn;
                                let mode = if !dn { "enabled" } else { "disabled" };
                                state.set_status_message(format!("Deferred normals {}", mode));
                            }
                            ui.add(egui::Slider::new(
                                &mut state.deferred_normals_radius_scale, 1.0_f32..=4.0)
                                .text("Region scale"));
                        });

                        ui.separator();

                        // ── Spatial Hash ──
                        ui.collapsing("Spatial Hash", |ui| {
                            ui.add(egui::Slider::new(
                                &mut state.spatial_hash_cell_size, 0.05_f32..=2.0)
                                .text("Cell size"));
                            if ui.button("Rebuild Hash").on_hover_text(
                                "Rebuild spatial hash with current cell size (auto-rebuilt on stroke start)").clicked() {
                                op = Some("rebuild_hash");
                            }
                        });

                        ui.separator();

                        // ── Simplification ──
                        ui.collapsing("Simplify / LOD", |ui| {
                            ui.add(egui::Slider::new(
                                &mut state.simplify_target_ratio, 0.1_f32..=1.0)
                                .text("Target ratio"));
                            ui.horizontal(|ui| {
                                if ui.button("Simplify").on_hover_text(
                                    "Reduce face count to target ratio (destructive)").clicked() {
                                    op = Some("simplify");
                                }
                                if ui.button("Generate LOD").on_hover_text(
                                    "Generate 3 LOD levels (stored separately)").clicked() {
                                    op = Some("gen_lod");
                                }
                            });
                            if face_count > 0 {
                                let target = (face_count as f32 * state.simplify_target_ratio) as usize;
                                ui.label(egui::RichText::new(
                                    format!("→ ~{} faces", target)).size(9.5).weak());
                            }
                        });

                        ui.add_space(2.0);
                        ui.separator();
                        ui.label(egui::RichText::new("⚡: Perf & LOD panel").size(8.5).weak());
                    });
                });
        });

    if close_hud {
        state.sculpt_perf_hud_active = false;
        state.window.request_redraw();
    }

    match op {
        Some("rebuild_hash") => do_rebuild_hash(state),
        Some("simplify")     => do_simplify(state),
        Some("gen_lod")      => do_gen_lod(state),
        _ => {}
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn get_mesh_stats(state: &AppState) -> (usize, usize, usize) {
    let Some(id) = state.selected_node else { return (0, 0, 0) };
    let Some(node) = state.scene.nodes.get(id) else { return (0, 0, 0) };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return (0, 0, 0) };
    (base_mesh.vertices.len(), base_mesh.edges.len(), base_mesh.faces.len())
}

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

fn do_rebuild_hash(state: &mut AppState) {
    let cell = state.spatial_hash_cell_size;
    if let Some(m) = get_mesh_mut(state) {
        let sh = m.spatial_hash(cell);
        state.set_status_message(format!(
            "Spatial hash rebuilt: {} cells, {} entries",
            sh.cell_count(), sh.entry_count()
        ));
    }
}

fn do_simplify(state: &mut AppState) {
    let ratio = state.simplify_target_ratio;
    let removed = get_mesh_mut(state).map(|m| m.simplify_to_ratio(ratio)).unwrap_or(0);
    mark_dirty(state);
    state.set_status_message(format!("Simplified: removed {} faces", removed));
}

fn do_gen_lod(state: &mut AppState) {
    let levels = {
        let Some(id) = state.selected_node else { return };
        let Some(node) = state.scene.nodes.get(id) else { return };
        let NodeData::Mesh { base_mesh, .. } = &node.data else { return };
        base_mesh.generate_lod_levels(3)
    };
    state.lod_levels = levels;
    state.set_status_message("Generated 3 LOD levels");
    state.window.request_redraw();
}
