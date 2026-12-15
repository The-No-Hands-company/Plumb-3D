//! Sculpt Retopo HUD (v2.20.0).
//!
//! Floating panel with:
//! - **Loose Parts**: count components, keep largest, remove small, split.
//! - **Tris to Quads**: merge adjacent triangle pairs; edge-flip for regularity.
//! - **Topology Info**: live tri/quad/ngon face count display.

use graph_engine::NodeData;
use std::cell::RefCell;

use app::state::AppState;

struct GuidedRetopoUiState {
    density: geo_kernel::RetopoTargetDensity,
    detect_hard_edges: bool,
    symmetry_x: bool,
    drawing_guide: bool,
    guides: Vec<geo_kernel::RetopoGuideCurve>,
}

impl Default for GuidedRetopoUiState {
    fn default() -> Self {
        Self {
            density: geo_kernel::RetopoTargetDensity::Same,
            detect_hard_edges: true,
            symmetry_x: true,
            drawing_guide: false,
            guides: Vec::new(),
        }
    }
}

thread_local! {
    static GUIDED_RETOPO_UI: RefCell<GuidedRetopoUiState> =
        RefCell::new(GuidedRetopoUiState::default());
}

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

                        ui.separator();
                        egui::CollapsingHeader::new(
                            egui::RichText::new("⬡ ZRemesher (Guide Curves)").size(10.0),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            GUIDED_RETOPO_UI.with(|cell| {
                                let mut g = cell.borrow_mut();
                                ui.horizontal(|ui| {
                                    ui.selectable_value(&mut g.density, geo_kernel::RetopoTargetDensity::Half, "Half");
                                    ui.selectable_value(&mut g.density, geo_kernel::RetopoTargetDensity::Same, "Same");
                                    ui.selectable_value(&mut g.density, geo_kernel::RetopoTargetDensity::Double, "2x");
                                });
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut g.detect_hard_edges, "Creases");
                                    ui.checkbox(&mut g.symmetry_x, "Sym X");
                                });
                                ui.horizontal(|ui| {
                                    let label = if g.drawing_guide {
                                        "Drawing Guide..."
                                    } else {
                                        "+ Draw Guide"
                                    };
                                    if ui.selectable_label(g.drawing_guide, label).clicked() {
                                        g.drawing_guide = !g.drawing_guide;
                                    }
                                    if ui.button(format!("Clear ({})", g.guides.len())).clicked() {
                                        g.guides.clear();
                                    }
                                });
                            });
                            if ui
                                .button(
                                    egui::RichText::new("ZRemesh (Guided)")
                                        .strong()
                                        .color(egui::Color32::from_rgb(120, 235, 110)),
                                )
                                .clicked()
                            {
                                op = Some("zremesh_guided");
                            }
                        });
                    });
                });
        });

    let drawing_guide = GUIDED_RETOPO_UI.with(|c| c.borrow().drawing_guide);
    if drawing_guide && !state.egui_ctx.wants_pointer_input() {
        handle_guide_curve_input(state);
    }

    if let Some(op_name) = op { exec_op(state, op_name); }
    if close_hud {
        GUIDED_RETOPO_UI.with(|c| c.borrow_mut().drawing_guide = false);
        state.sculpt_retopo_hud_active = false;
    }
}

fn handle_guide_curve_input(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let (primary_down, ptr_pos) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.interact_pos()));
    let Some(pos) = ptr_pos else { return };
    if !primary_down {
        return;
    }
    let screen = ctx.screen_rect();
    let sw = screen.width().max(1.0);
    let sh = screen.height().max(1.0);
    let ray = state.camera.screen_to_ray(core_math::vec2(
        (pos.x - screen.left()) / sw,
        (pos.y - screen.top()) / sh,
    ));
    let Some((hit, _)) = crate::sculpt_stroke_mode::raycast_sculpt(state, ray.origin, ray.direction) else {
        return;
    };
    GUIDED_RETOPO_UI.with(|cell| {
        let mut g = cell.borrow_mut();
        if g.guides.is_empty()
            || g.guides
                .last()
                .is_some_and(|c| c.points.last().is_some_and(|p| p.distance(hit) > 0.25))
        {
            g.guides.push(geo_kernel::RetopoGuideCurve { points: vec![hit] });
        } else if let Some(last) = g.guides.last_mut() {
            if last.points.last().is_none_or(|p| p.distance(hit) > 0.03) {
                last.points.push(hit);
            }
        }
    });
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
        "zremesh_guided" => {
            let (guides, settings) = GUIDED_RETOPO_UI.with(|cell| {
                let g = cell.borrow();
                (
                    g.guides.clone(),
                    geo_kernel::GuideRetopoSettings {
                        density: g.density,
                        detect_hard_edges: g.detect_hard_edges,
                        symmetry_x: g.symmetry_x,
                        ..Default::default()
                    },
                )
            });
            let Some(mesh) = get_mesh_mut(state) else { return };
            match geo_kernel::retopologize_with_guides(mesh, &guides, &settings) {
                Ok(new_mesh) => {
                    let f = new_mesh.faces.len();
                    *mesh = new_mesh;
                    format!("ZRemesher (Guided): {f} quads ({} guide curves)", guides.len())
                }
                Err(e) => format!("ZRemesher failed: {:?}", e),
            }
        }
        _ => return,
    };
    mark_dirty(state);
    state.set_status_message(msg);
}
