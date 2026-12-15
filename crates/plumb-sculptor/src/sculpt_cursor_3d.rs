//! Surface-aligned 3D sculpt brush ring, inner falloff ring, and X/Y/Z symmetry ghost cursors.

use app::state::AppState;
use app::types::InteractionMode;
use core_math::{vec2, vec3, Vec3};
use graph_engine::NodeData;

/// Projects a tangent-aligned 3D brush ring and mirrored symmetry ghosts onto the sculpt surface.
pub fn draw_sculpt_3d_surface_cursor(state: &AppState) {
    if state.interaction_mode != InteractionMode::Sculpt {
        return;
    }
    let ctx = state.egui_ctx.clone();
    if ctx.is_pointer_over_area() {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };

    let screen = ctx.screen_rect();
    let sw = screen.width().max(1.0);
    let sh = screen.height().max(1.0);
    let uv = vec2((pos.x - screen.left()) / sw, (pos.y - screen.top()) / sh);
    let ray = state.camera.screen_to_ray(uv);

    let Some((hit_pos, hit_norm)) = raycast_active_sculpt_mesh(state, ray.origin, ray.direction)
    else {
        return;
    };

    let radius = state.sculpt_settings.radius.clamp(0.02, 4.0);
    let inner_radius = radius * 0.52;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("plumb_sculptor_3d_brush_ring"),
    ));

    let primary_col = if state.sculpt_settings.invert {
        egui::Color32::from_rgba_unmultiplied(110, 185, 255, 235)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 165, 85, 235)
    };
    draw_ring_on_surface(
        state,
        &painter,
        hit_pos,
        hit_norm,
        radius,
        sw,
        sh,
        egui::Stroke::new(1.8_f32, primary_col),
    );
    draw_ring_on_surface(
        state,
        &painter,
        hit_pos,
        hit_norm,
        inner_radius,
        sw,
        sh,
        egui::Stroke::new(1.1_f32, egui::Color32::from_rgba_unmultiplied(255, 225, 170, 175)),
    );
    if let (Some(a), Some(b)) = (
        state.camera.world_to_screen(hit_pos, sw, sh),
        state
            .camera
            .world_to_screen(hit_pos + hit_norm * (radius * 0.45), sw, sh),
    ) {
        painter.line_segment(
            [egui::pos2(a.x, a.y), egui::pos2(b.x, b.y)],
            egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(130, 235, 165)),
        );
    }

    // Mirrored symmetry ghost rings (X, Y, Z)
    let sym_ghost = egui::Stroke::new(
        1.2_f32,
        egui::Color32::from_rgba_unmultiplied(160, 215, 255, 140),
    );
    for (enabled, sign) in [
        (state.sculpt_symmetry_x, vec3(-1.0, 1.0, 1.0)),
        (state.sculpt_symmetry_y, vec3(1.0, -1.0, 1.0)),
        (state.sculpt_symmetry_z, vec3(1.0, 1.0, -1.0)),
    ] {
        if enabled {
            let mp = hit_pos * sign;
            let mn = (hit_norm * sign).normalize_or_zero();
            draw_ring_on_surface(state, &painter, mp, mn, radius, sw, sh, sym_ghost);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ring_on_surface(
    state: &AppState,
    painter: &egui::Painter,
    center: Vec3,
    normal: Vec3,
    radius: f32,
    sw: f32,
    sh: f32,
    stroke: egui::Stroke,
) {
    let (t, b) = build_tangent_basis(normal);
    let offset_c = center + normal * 0.003;
    const SEGMENTS: usize = 24;
    let mut pts = Vec::with_capacity(SEGMENTS + 1);
    for i in 0..=SEGMENTS {
        let ang = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
        let (s, c) = ang.sin_cos();
        let wp = offset_c + (t * c + b * s) * radius;
        if let Some(sp) = state.camera.world_to_screen(wp, sw, sh) {
            pts.push(egui::pos2(sp.x, sp.y));
        }
    }
    if pts.len() >= 2 {
        painter.add(egui::Shape::line(pts, stroke));
    }
}

fn raycast_active_sculpt_mesh(state: &AppState, origin: Vec3, dir: Vec3) -> Option<(Vec3, Vec3)> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let mat = node.world_matrix;
    let inv = mat.inverse();
    let local_o = inv.transform_point3(origin);
    let local_d = inv.transform_vector3(dir).normalize_or_zero();

    if state.vdb_sculpt_enabled {
        if let Some(vdb) = state.vdb_sculpt_grids.get(&sel_id) {
            if let Some((lp, ln)) = vdb.raycast_sdf(local_o, local_d, 100.0) {
                return Some((
                    mat.transform_point3(lp),
                    mat.transform_vector3(ln).normalize_or_zero(),
                ));
            }
        }
    }

    if let Some((_, _, ref bvh)) = state.sculpt_bvh_cache.get(&sel_id) {
        if let Some((t, ln, _)) = bvh.raycast_local(local_o, local_d, false) {
            return Some((
                mat.transform_point3(local_o + local_d * t),
                mat.transform_vector3(ln).normalize_or_zero(),
            ));
        }
    }

    let NodeData::Mesh { ref base_mesh, .. } = node.data else {
        return None;
    };
    let ray = core_math::Ray::new(origin, dir);
    base_mesh.raycast(&ray, &mat).map(|h| (h.point, h.normal))
}

/// Builds an orthonormal `(tangent, bitangent)` pair perpendicular to `n`.
#[must_use]
pub fn build_tangent_basis(n: Vec3) -> (Vec3, Vec3) {
    let up = if n.y.abs() < 0.99 {
        vec3(0.0, 1.0, 0.0)
    } else {
        vec3(1.0, 0.0, 0.0)
    };
    let t = up.cross(n).normalize_or_zero();
    let b = n.cross(t).normalize_or_zero();
    (t, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_tangent_basis_should_be_orthonormal() {
        let n = vec3(0.3, 0.8, -0.5).normalize();
        let (t, b) = build_tangent_basis(n);
        assert!(t.dot(n).abs() < 1e-4);
        assert!(b.dot(n).abs() < 1e-4);
        assert!(t.dot(b).abs() < 1e-4);
        assert!((t.length() - 1.0).abs() < 1e-4);
    }
}
