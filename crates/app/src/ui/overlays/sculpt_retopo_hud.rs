//! Sculpt Retopo HUD (v2.20.0).
//!
//! Floating panel with:
//! - **Loose Parts**: count components, keep largest, remove small, split.
//! - **Tris to Quads**: merge adjacent triangle pairs; edge-flip for regularity.
//! - **Topology Info**: live tri/quad/ngon face count display.

use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_retopo_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_retopo_hud"))
        .fixed_pos(egui::pos2(720.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 10, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(100, 220, 80, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ RETOPO / TOPOLOGY")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(100, 220, 80)),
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

                        // ── Topology Info ──────────────────────────────
                        if let Some(mesh) = get_mesh(state) {
                            let r = mesh.quad_topology_report();
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(
                                    format!("▲ {} tris  ■ {} quads  ⬡ {} ngons",
                                        r.tri_count, r.quad_count, r.ngon_count)
                                ).size(9.5).color(egui::Color32::from_gray(180)));
                            });
                            let parts = mesh.count_loose_parts();
                            ui.label(
                                egui::RichText::new(format!("◈ {parts} loose part(s)"))
                                    .size(9.5)
                                    .color(if parts > 1 {
                                        egui::Color32::from_rgb(255, 180, 60)
                                    } else {
                                        egui::Color32::from_gray(140)
                                    }),
                            );
                        }
                        ui.separator();

                        // ── Section 1: Loose Parts ─────────────────────
                        egui::CollapsingHeader::new(
                            egui::RichText::new("◈ Loose Parts").size(10.0),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.loose_part_min_faces, 1..=64)
                                    .text("Min faces"),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Keep Largest")
                                    .on_hover_text("Remove all parts except the largest component")
                                    .clicked()
                                {
                                    op = Some("keep_largest");
                                }
                                if ui.button("Remove Small")
                                    .on_hover_text("Remove components with fewer than Min-faces faces")
                                    .clicked()
                                {
                                    op = Some("remove_small");
                                }
                            });
                        });

                        ui.separator();

                        // ── Section 2: Tris to Quads ───────────────────
                        egui::CollapsingHeader::new(
                            egui::RichText::new("⬡ Tris → Quads").size(10.0),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.tris_to_quads_max_angle, 0.0_f32..=90.0)
                                    .text("Max angle (°)")
                                    .fixed_decimals(1),
                            );
                            ui.add(
                                egui::Slider::new(
                                    &mut state.tris_to_quads_crease_threshold, 0.0_f32..=1.0,
                                )
                                .text("Crease limit")
                                .fixed_decimals(2),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.edge_flip_target_valence, 3u32..=8)
                                    .text("Flip target valence"),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Tris → Quads")
                                    .on_hover_text("Merge adjacent triangle pairs into quads")
                                    .clicked()
                                {
                                    op = Some("tris_to_quads");
                                }
                                if ui.button("Quads → Tris").clicked() {
                                    op = Some("quads_to_tris");
                                }
                            });
                            if ui.button("Edge Flip")
                                .on_hover_text("Flip edges to improve vertex valence regularity")
                                .clicked()
                            {
                                op = Some("edge_flip");
                            }
                        });
                    });
                });
        });

    if let Some(op_name) = op { exec_op(state, op_name); }
    if close_hud { state.sculpt_retopo_hud_active = false; }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn get_mesh(state: &AppState) -> Option<&geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return None };
    Some(base_mesh)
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

fn exec_op(state: &mut AppState, op: &str) {
    let min_faces  = state.loose_part_min_faces;
    let max_angle  = state.tris_to_quads_max_angle;
    let crease_thr = state.tris_to_quads_crease_threshold;
    let valence    = state.edge_flip_target_valence;

    let msg: String = match op {
        "keep_largest" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let r = mesh.keep_largest_part();
            format!("Removed {r} faces (kept largest)")
        }
        "remove_small" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let r = mesh.remove_small_parts(min_faces);
            format!("Removed {r} faces (< {min_faces} face parts)")
        }
        "tris_to_quads" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let merged = mesh.triangles_to_quads(max_angle, crease_thr);
            format!("Merged {merged} quad(s) from triangle pairs")
        }
        "quads_to_tris" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let converted = mesh.quads_to_tris();
            format!("Triangulated {converted} polygon(s)")
        }
        "edge_flip" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let flipped = mesh.isotropic_edge_flip(valence);
            format!("Flipped {flipped} edge(s) for valence {valence}")
        }
        _ => return,
    };
    mark_dirty(state);
    state.set_status_message(msg);
}
