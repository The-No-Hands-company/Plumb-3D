//! Surface-aligned 3D brush cursor ring + Shelf-to-Viewport Drag-and-Drop assignment.

use app::state::AppState;
use app::types::InteractionMode;
use core_math::{vec2, vec3, Vec3};
use graph_engine::NodeData;

use crate::material_catalog::fill_layer_with_catalog_material;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::smart_material::instantiate_smart_material;
use crate::smart_material_catalog::to_manifest;

/// Draws a tangent-aligned 3D brush ring on the active mesh and handles Shelf->Mesh drops.
pub(super) fn draw_surface_brush_cursor_and_dnd(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let primary_down = ctx.input(|i| i.pointer.primary_down());
    let over_ui = ctx.is_pointer_over_area();

    let (drag_mat, drag_smat) = with_session(|s| {
        (
            s.extra_shelf.dragging_material_id,
            s.extra_shelf.dragging_smart_mat_id,
        )
    });

    if drag_mat.is_some() || drag_smat.is_some() {
        if let Some(pos) = pointer {
            let label = if drag_mat.is_some() {
                "Drop Material onto Mesh"
            } else {
                "Drop Smart Material onto Mesh"
            };
            egui::Area::new(egui::Id::new("plumb_painter_dnd_badge"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pos + egui::vec2(14.0, 14.0))
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(label);
                    });
                });
        }
        if !primary_down {
            if !over_ui {
                apply_dropped_asset(state, drag_mat, drag_smat);
            }
            with_session(|s| {
                s.extra_shelf.dragging_material_id = None;
                s.extra_shelf.dragging_smart_mat_id = None;
            });
        }
        return;
    }

    if state.interaction_mode != InteractionMode::TexturePaint || over_ui {
        return;
    }
    let Some(pos) = pointer else {
        return;
    };

    let screen = ctx.screen_rect();
    let sw = screen.width().max(1.0);
    let sh = screen.height().max(1.0);
    draw_symmetry_planes(state, &ctx, sw, sh);
    let uv = vec2((pos.x - screen.left()) / sw, (pos.y - screen.top()) / sh);
    let ray = state.camera.screen_to_ray(uv);

    let Some((hit_pos, hit_norm)) = raycast_selected_mesh(state, ray.origin, ray.direction) else {
        return;
    };

    let world_radius = (state.texture_paint_brush.radius * 0.008).clamp(0.02, 1.5);
    let inner_radius = world_radius * 0.55;
    let (tangent, bitangent) = build_tangent_basis(hit_norm);
    let fg = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("plumb_painter_3d_brush_ring"),
    ));

    draw_world_circle(
        state,
        &fg,
        hit_pos + hit_norm * 0.003,
        tangent,
        bitangent,
        world_radius,
        sw,
        sh,
        egui::Stroke::new(1.8_f32, egui::Color32::from_rgba_unmultiplied(255, 210, 95, 230)),
    );
    draw_world_circle(
        state,
        &fg,
        hit_pos + hit_norm * 0.003,
        tangent,
        bitangent,
        inner_radius,
        sw,
        sh,
        egui::Stroke::new(1.1_f32, egui::Color32::from_rgba_unmultiplied(120, 220, 255, 170)),
    );
    if let (Some(a), Some(b)) = (
        state.camera.world_to_screen(hit_pos, sw, sh),
        state
            .camera
            .world_to_screen(hit_pos + hit_norm * (world_radius * 0.6), sw, sh),
    ) {
        fg.line_segment(
            [egui::pos2(a.x, a.y), egui::pos2(b.x, b.y)],
            egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(130, 235, 165)),
        );
    }
}

fn apply_dropped_asset(state: &mut AppState, drag_mat: Option<usize>, drag_smat: Option<usize>) {
    let ch = state.texture_paint_brush.channel;
    let status = with_session(|session| {
        if let Some(mat_id) = drag_mat {
            let mat = session.catalog.get(mat_id).cloned()?;
            session.history.record(&session.stack);
            let emi = session
                .stack
                .active_layer_mut()
                .and_then(|layer| fill_layer_with_catalog_material(layer, &mat));
            session.emissive_map = emi;
            session.stack.mark_dirty();
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
            return Some(format!("Assigned material: {}", mat.name));
        }
        if let Some(sid) = drag_smat {
            let item = session.extra_shelf.smart_mats.get(sid).cloned()?;
            session.history.record(&session.stack);
            let manifest = to_manifest(&item);
            session.stack = instantiate_smart_material(
                &manifest,
                session.stack.width,
                session.stack.height,
                session.baked_maps.as_ref(),
            );
            session.emissive_map = None;
            session.stack.mark_dirty();
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
            return Some(format!("Applied Smart Material: {}", item.name));
        }
        None
    });
    if let Some(msg) = status {
        state.set_status_message(msg);
    }
}

fn raycast_selected_mesh(state: &AppState, origin: Vec3, dir: Vec3) -> Option<(Vec3, Vec3)> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let NodeData::Mesh { ref base_mesh, .. } = node.data else {
        return None;
    };
    let mat = node.world_matrix;
    let inv = mat.inverse();
    let local_orig = inv.transform_point3(origin);
    let local_dir = inv.transform_vector3(dir).normalize();

    let mut best_t = f32::MAX;
    let mut best_norm = vec3(0.0, 1.0, 0.0);
    for face in base_mesh.faces.keys() {
        let verts = base_mesh.face_vertices(face);
        if verts.len() < 3 {
            continue;
        }
        let p0 = base_mesh
            .vertices
            .get(verts[0])
            .map_or(Vec3::ZERO, |v| v.position);
        for i in 1..verts.len() - 1 {
            let p1 = base_mesh
                .vertices
                .get(verts[i])
                .map_or(Vec3::ZERO, |v| v.position);
            let p2 = base_mesh
                .vertices
                .get(verts[i + 1])
                .map_or(Vec3::ZERO, |v| v.position);
            if let Some(t) = ray_tri_hit(local_orig, local_dir, p0, p1, p2) {
                if t > 0.0 && t < best_t {
                    best_t = t;
                    let n = (p1 - p0).cross(p2 - p0);
                    if n.length_squared() > 1e-10 {
                        best_norm = n.normalize();
                    }
                }
            }
        }
    }
    if best_t < f32::MAX {
        let world_pos = mat.transform_point3(local_orig + local_dir * best_t);
        let world_norm = mat.transform_vector3(best_norm).normalize();
        Some((world_pos, world_norm))
    } else {
        None
    }
}

fn ray_tri_hit(orig: Vec3, dir: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let h = dir.cross(e2);
    let a = e1.dot(h);
    if a.abs() < 1e-6 {
        return None;
    }
    let f = 1.0 / a;
    let s = orig - v0;
    let u = f * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = f * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * e2.dot(q);
    (t > 1e-5).then_some(t)
}

fn build_tangent_basis(n: Vec3) -> (Vec3, Vec3) {
    let up = if n.y.abs() < 0.99 {
        vec3(0.0, 1.0, 0.0)
    } else {
        vec3(1.0, 0.0, 0.0)
    };
    let t = up.cross(n).normalize();
    let b = n.cross(t).normalize();
    (t, b)
}

#[allow(clippy::too_many_arguments)]
fn draw_world_circle(
    state: &AppState,
    painter: &egui::Painter,
    center: Vec3,
    t: Vec3,
    b: Vec3,
    radius: f32,
    sw: f32,
    sh: f32,
    stroke: egui::Stroke,
) {
    const SEGMENTS: usize = 24;
    let mut pts = Vec::with_capacity(SEGMENTS + 1);
    for i in 0..=SEGMENTS {
        let ang = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
        let (s, c) = ang.sin_cos();
        let wp = center + (t * c + b * s) * radius;
        if let Some(sp) = state.camera.world_to_screen(wp, sw, sh) {
            pts.push(egui::pos2(sp.x, sp.y));
        }
    }
    if pts.len() >= 2 {
        painter.add(egui::Shape::line(pts, stroke));
    }
}

fn draw_symmetry_planes(state: &AppState, ctx: &egui::Context, sw: f32, sh: f32) {
    let sym = [
        state.texture_paint_brush.symmetry_x,
        state.texture_paint_brush.symmetry_y,
        state.texture_paint_brush.symmetry_z,
    ];
    if !sym[0] && !sym[1] && !sym[2] {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("plumb_painter_symmetry_planes"),
    ));
    let e = 1.1_f32;
    let axes: [(bool, [Vec3; 4], egui::Color32); 3] = [
        (
            sym[0],
            [vec3(0.0, -e, -e), vec3(0.0, e, -e), vec3(0.0, e, e), vec3(0.0, -e, e)],
            egui::Color32::from_rgba_unmultiplied(235, 95, 95, 110),
        ),
        (
            sym[1],
            [vec3(-e, 0.0, -e), vec3(e, 0.0, -e), vec3(e, 0.0, e), vec3(-e, 0.0, e)],
            egui::Color32::from_rgba_unmultiplied(95, 225, 120, 110),
        ),
        (
            sym[2],
            [vec3(-e, -e, 0.0), vec3(e, -e, 0.0), vec3(e, e, 0.0), vec3(-e, e, 0.0)],
            egui::Color32::from_rgba_unmultiplied(95, 165, 245, 110),
        ),
    ];
    for (enabled, corners, col) in axes {
        if !enabled {
            continue;
        }
        let mut pts = Vec::with_capacity(5);
        for c in corners {
            if let Some(sp) = state.camera.world_to_screen(c, sw, sh) {
                pts.push(egui::pos2(sp.x, sp.y));
            }
        }
        if pts.len() == 4 {
            pts.push(pts[0]);
            painter.add(egui::Shape::line(pts, egui::Stroke::new(1.3_f32, col)));
        }
    }
}
