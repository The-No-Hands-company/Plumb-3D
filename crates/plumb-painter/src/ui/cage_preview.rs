//! Real 3D normal-extruded baking cage wireframe projected onto the viewport.

use app::state::AppState;
use core_math::Vec4;
use graph_engine::NodeData;

use crate::painter_state::with_session;

/// Projects the active mesh's normal-extruded cage edges through `state.camera` as a 3D wireframe.
pub(super) fn draw_cage_preview_overlay(state: &mut AppState) {
    let (show_cage, cage_dist) = with_session(|s| (s.show_cage_preview, s.cage_distance));
    if !show_cage {
        return;
    }
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return;
    };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return;
    };

    let ctx = state.egui_ctx.clone();
    let screen = ctx.screen_rect();
    let vp = state.camera.view_projection_matrix() * node.world_matrix;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("plumb_painter_cage_preview"),
    ));
    let stroke = egui::Stroke::new(1.2_f32, egui::Color32::from_rgba_unmultiplied(90, 225, 255, 175));

    let project = |local_pos: core_math::Vec3, local_norm: core_math::Vec3| -> Option<egui::Pos2> {
        let p = local_pos + local_norm * cage_dist;
        let clip = vp * Vec4::new(p.x, p.y, p.z, 1.0);
        if clip.w <= 1e-4 {
            return None;
        }
        let ndc_x = clip.x / clip.w;
        let ndc_y = clip.y / clip.w;
        Some(egui::pos2(
            screen.left() + (ndc_x * 0.5 + 0.5) * screen.width(),
            screen.top() + (0.5 - ndc_y * 0.5) * screen.height(),
        ))
    };

    let mut drawn = 0usize;
    for face_key in base_mesh.faces.keys() {
        let verts = base_mesh.face_vertices(face_key);
        if verts.len() < 2 {
            continue;
        }
        for i in 0..verts.len() {
            let v0 = base_mesh.vertices.get(verts[i]);
            let v1 = base_mesh.vertices.get(verts[(i + 1) % verts.len()]);
            if let (Some(a), Some(b)) = (v0, v1) {
                if let (Some(pa), Some(pb)) = (project(a.position, a.normal), project(b.position, b.normal)) {
                    painter.line_segment([pa, pb], stroke);
                    drawn += 1;
                    if drawn >= 2400 {
                        return;
                    }
                }
            }
        }
    }
}
