//! Mesh Bisect + Smoothing Groups + Proximity Weld HUD (v2.28.0).

use geo_kernel::{BisectSettings, ProximityWeldSettings, SmoothingGroups};
use graph_engine::NodeData;
use app::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_bisect_hud_active { return; }

    let mut close_hud = false;
    let mut op: Option<BisectHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_bisect_hud"))
        .fixed_pos(egui::pos2(40.0, 560.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 5, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(190, 80, 255, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(270.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ BISECT / SMOOTH GRP / WELD")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(190, 80, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(
                                    egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                ).frame(false)).on_hover_text("Close").clicked() {
                                    close_hud = true;
                                }
                            });
                        });
                        ui.separator();

                        // ── Mesh Bisect ────────────────────────────────────
                        ui.label(egui::RichText::new("MESH BISECT")
                            .size(9.5).strong()
                            .color(egui::Color32::from_rgb(190, 80, 255)));

                        egui::Grid::new("bisect_grid")
                            .num_columns(2).spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Fill cap").size(9.0));
                                ui.checkbox(&mut state.bisect_fill_cap, "");
                                ui.end_row();
                                ui.label(egui::RichText::new("Keep +side").size(9.0));
                                ui.checkbox(&mut state.bisect_keep_positive, "");
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Bisect Y=0").size(9.0))
                                .on_hover_text("Cut mesh along the XZ plane at Y=0")
                                .clicked()
                            { op = Some(BisectHudOp::BisectY); }
                            if ui.button(egui::RichText::new("Bisect X=0").size(9.0))
                                .on_hover_text("Cut mesh along the YZ plane at X=0")
                                .clicked()
                            { op = Some(BisectHudOp::BisectX); }
                        });
                        ui.add_space(4.0);

                        // ── Smoothing Groups ───────────────────────────────
                        ui.separator();
                        ui.label(egui::RichText::new("SMOOTHING GROUPS")
                            .size(9.5).strong()
                            .color(egui::Color32::from_rgb(190, 80, 255)));

                        egui::Grid::new("smooth_grid")
                            .num_columns(2).spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Angle °").size(9.0));
                                ui.add(egui::Slider::new(&mut state.smooth_group_angle, 1.0..=180.0)
                                    .text(""));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Auto Groups").size(9.0))
                                .on_hover_text("Auto-assign smoothing groups by face angle")
                                .clicked()
                            { op = Some(BisectHudOp::AutoSmoothGroups); }
                            if ui.button(egui::RichText::new("Hard Edges").size(9.0))
                                .on_hover_text("Mark group boundaries as sharp edges")
                                .clicked()
                            { op = Some(BisectHudOp::FlattenHardEdges); }
                        });
                        ui.add_space(4.0);

                        // ── Proximity Weld ─────────────────────────────────
                        ui.separator();
                        ui.label(egui::RichText::new("PROXIMITY WELD")
                            .size(9.5).strong()
                            .color(egui::Color32::from_rgb(190, 80, 255)));

                        egui::Grid::new("weld_grid")
                            .num_columns(2).spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Threshold").size(9.0));
                                ui.add(egui::Slider::new(&mut state.proximity_weld_threshold, 0.00001..=0.1)
                                    .logarithmic(true).text(""));
                                ui.end_row();
                                ui.label(egui::RichText::new("Keep seams").size(9.0));
                                ui.checkbox(&mut state.weld_preserve_seams, "");
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Proximity Weld").size(9.0))
                                .on_hover_text("Merge vertices within threshold distance")
                                .clicked()
                            { op = Some(BisectHudOp::ProximityWeld); }
                        });
                    });
                });
        });

    if close_hud { state.sculpt_bisect_hud_active = false; }
    if let Some(op) = op { execute_op(state, op); }
}

#[derive(Debug)]
enum BisectHudOp {
    BisectY,
    BisectX,
    AutoSmoothGroups,
    FlattenHardEdges,
    ProximityWeld,
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let n = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { ref mut base_mesh, .. } = n.data else { return None };
    Some(base_mesh)
}

fn mark_dirty(state: &mut AppState) {
    if let Some(sel_id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(sel_id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

fn execute_op(state: &mut AppState, op: BisectHudOp) {
    match op {
        BisectHudOp::BisectY => {
            let fill = state.bisect_fill_cap;
            let keep_pos = state.bisect_keep_positive;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for bisect".to_string());
                return;
            };
            let settings = BisectSettings {
                plane_origin: core_math::Vec3::ZERO,
                plane_normal: core_math::Vec3::Y,
                fill_cap: fill,
                keep_positive: keep_pos,
            };
            let result = mesh.bisect_plane(&settings);
            mark_dirty(state);
            state.set_status_message(format!(
                "Bisect Y=0: {} faces removed, {} new verts, cap={}",
                result.removed_face_count, result.new_vertex_count, result.cap_added
            ));
        }
        BisectHudOp::BisectX => {
            let fill = state.bisect_fill_cap;
            let keep_pos = state.bisect_keep_positive;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for bisect".to_string());
                return;
            };
            let settings = BisectSettings {
                plane_origin: core_math::Vec3::ZERO,
                plane_normal: core_math::Vec3::X,
                fill_cap: fill,
                keep_positive: keep_pos,
            };
            let result = mesh.bisect_plane(&settings);
            mark_dirty(state);
            state.set_status_message(format!(
                "Bisect X=0: {} faces removed, {} new verts",
                result.removed_face_count, result.new_vertex_count
            ));
        }
        BisectHudOp::AutoSmoothGroups => {
            let angle = state.smooth_group_angle;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for smoothing groups".to_string());
                return;
            };
            let mut sg = SmoothingGroups::new();
            sg.auto_smooth(mesh, angle);
            let gc = sg.group_count();
            sg.apply_normals(mesh);
            mark_dirty(state);
            state.set_status_message(format!("Auto smooth groups: {gc} groups at {angle:.0}°"));
        }
        BisectHudOp::FlattenHardEdges => {
            let angle = state.smooth_group_angle;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected".to_string());
                return;
            };
            let mut sg = SmoothingGroups::new();
            sg.auto_smooth(mesh, angle);
            sg.flatten_to_hard_edges(mesh);
            let sharp = mesh.edges.values().filter(|e| e.is_sharp).count();
            mark_dirty(state);
            state.set_status_message(format!("Hard edges marked: {sharp} sharp edges"));
        }
        BisectHudOp::ProximityWeld => {
            let threshold = state.proximity_weld_threshold;
            let preserve = state.weld_preserve_seams;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for weld".to_string());
                return;
            };
            let settings = ProximityWeldSettings {
                threshold, preserve_uv_seams: preserve, average_crease: true,
            };
            let result = mesh.proximity_weld(&settings);
            mark_dirty(state);
            state.set_status_message(format!(
                "Weld: {} → {} verts ({} merged, {} degen faces removed)",
                result.vertices_before, result.vertices_after,
                result.merged_count, result.degenerate_faces_removed
            ));
        }
    }
}
