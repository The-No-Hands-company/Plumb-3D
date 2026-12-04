//! Interactive Freehand Face-Loop Draw -> SketchUp Planar Auto-Split Overlay.

use graph_engine::NodeData;

use crate::commands::PlanarSplitLoopCommand;
use crate::state::AppState;
use crate::types::SubElementLevel;

/// Handles LMB click when `state.planar_draw_active` is enabled in Edit Mode.
pub fn handle_planar_draw_click(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.planar_draw_active {
        return false;
    }
    let Some(sel_id) = state.selected_node else {
        return false;
    };
    let ray = state.get_screen_ray(mx, my);
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return false;
    };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return false;
    };

    if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
        let local_pt = node.world_matrix.inverse().transform_point3(hit.point);
        if state.planar_draw_face.is_none() {
            state.planar_draw_face = Some(hit.face_key);
        }
        if state.planar_draw_face == Some(hit.face_key) {
            state.planar_draw_points.push(local_pt);
            state.window.request_redraw();
            return true;
        }
    }
    false
}

/// Commits the drawn 3D face loop into an undoable `PlanarSplitLoopCommand`.
pub fn commit_planar_draw(state: &mut AppState) {
    let (Some(sel_id), Some(fk)) = (state.selected_node, state.planar_draw_face) else {
        return;
    };
    if state.planar_draw_points.len() < 3 {
        state.set_status_message("Click at least 3 points on the face before splitting.");
        return;
    }
    let pts = std::mem::take(&mut state.planar_draw_points);
    let cmd = Box::new(PlanarSplitLoopCommand {
        node_id: sel_id,
        face: fk,
        loop_points: pts,
        created_inner_face: None,
        old_mesh: None,
    });
    match state.history.execute(cmd, &mut state.scene) {
        Ok(()) => {
            state.selected_faces.clear();
            state.sub_element_level = SubElementLevel::Face;
            state.sync_gpu_meshes();
            state.set_status_message(
                "Split face with drawn loop! Drag with Push-Pull (Shift+E). (Ctrl+Z to Undo)",
            );
        }
        Err(e) => {
            state.set_status_message(format!("Face split failed: {}", e));
        }
    }
    state.planar_draw_active = false;
    state.planar_draw_face = None;
}

/// Draws the in-viewport freehand face-loop preview and Commit/Cancel floating pill.
pub fn render(state: &mut AppState) {
    if !state.planar_draw_active {
        return;
    }
    let ctx = state.egui_ctx.clone();
    let rect = ctx.available_rect();

    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("planar_draw_preview"),
            ));
            let screen_pts: Vec<egui::Pos2> = state
                .planar_draw_points
                .iter()
                .filter_map(|&lp| {
                    let wp = node.world_matrix.transform_point3(lp);
                    state
                        .camera
                        .world_to_screen(wp, rect.width(), rect.height())
                        .map(|sp| egui::pos2(sp.x, sp.y))
                })
                .collect();
            let stroke = egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(80, 235, 255));
            for i in 0..screen_pts.len() {
                painter.circle_filled(screen_pts[i], 3.5, egui::Color32::WHITE);
                if i + 1 < screen_pts.len() {
                    painter.line_segment([screen_pts[i], screen_pts[i + 1]], stroke);
                }
            }
            if screen_pts.len() >= 3 {
                if let (Some(&last), Some(&first)) = (screen_pts.last(), screen_pts.first()) {
                    painter.line_segment(
                        [last, first],
                        egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(80, 235, 255).gamma_multiply(0.6)),
                    );
                }
            }
        }
    }

    let mut do_commit = false;
    let mut do_cancel = false;
    egui::Area::new(egui::Id::new("planar_draw_pill"))
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 14.0))
        .show(&ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "Draw Face Loop: {} pt(s)",
                        state.planar_draw_points.len()
                    ));
                    if ui
                        .add_enabled(
                            !state.planar_draw_points.is_empty(),
                            egui::Button::new("Undo Pt"),
                        )
                        .clicked()
                    {
                        state.planar_draw_points.pop();
                        if state.planar_draw_points.is_empty() {
                            state.planar_draw_face = None;
                        }
                    }
                    if ui
                        .add_enabled(
                            state.planar_draw_points.len() >= 3,
                            egui::Button::new("Close & Split"),
                        )
                        .clicked()
                    {
                        do_commit = true;
                    }
                    if ui.button("Cancel").clicked() {
                        do_cancel = true;
                    }
                });
            });
        });

    if do_commit {
        commit_planar_draw(state);
    } else if do_cancel {
        state.planar_draw_active = false;
        state.planar_draw_face = None;
        state.planar_draw_points.clear();
    }
}
