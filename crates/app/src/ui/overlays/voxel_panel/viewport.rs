//! Discrete Voxel & Block Modeling Studio Window (MagicaVoxel / Goxel Style).

use core_math::Transform;
use graph_engine::{NodeId, SceneNode};

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

use super::brush_ops::{apply_voxel_brush, ray_aabb_hit, update_voxel_preview_mesh};
use super::state_and_ui::VoxelToolMode;

pub(super) fn ensure_voxel_target(state: &mut AppState) -> NodeId {
    if let Some(id) = state.voxel_studio.target_node {
        if state.scene.nodes.contains_key(id) {
            return id;
        }
    }
    let id = state.scene.add_node(SceneNode::new_mesh(
        "Voxel_Greedy_Mesh",
        Transform::IDENTITY,
        geo_kernel::Mesh::new(),
    ));
    state.selected_node = Some(id);
    state.voxel_studio.target_node = Some(id);
    id
}

pub(super) fn active_voxel_mode(state: &AppState) -> VoxelToolMode {
    if state.shift_pressed {
        VoxelToolMode::Erase
    } else {
        state.voxel_studio.tool_mode
    }
}

pub(super) fn raycast_voxel_target(
    state: &AppState,
    mx: f64,
    my: f64,
    mode: VoxelToolMode,
) -> Option<[i32; 3]> {
    let ray = state.get_screen_ray(mx, my);
    let s = state.voxel_studio.voxel_size.max(0.05);

    let mut best_t = f32::INFINITY;
    let mut best_hit: Option<([i32; 3], [i32; 3])> = None;
    for &[vx, vy, vz] in state.voxel_studio.grid.voxels.keys() {
        let bmin = core_math::vec3(vx as f32 * s, vy as f32 * s, vz as f32 * s);
        let bmax = bmin + core_math::Vec3::splat(s);
        if let Some((t, normal)) = ray_aabb_hit(ray.origin, ray.direction, bmin, bmax) {
            if t > 0.0 && t < best_t {
                best_t = t;
                best_hit = Some(([vx, vy, vz], normal));
            }
        }
    }

    if let Some((coord, normal)) = best_hit {
        Some(match mode {
            VoxelToolMode::Place => [
                coord[0] + normal[0],
                coord[1] + normal[1],
                coord[2] + normal[2],
            ],
            VoxelToolMode::Paint | VoxelToolMode::Fill | VoxelToolMode::Erase => coord,
        })
    } else if mode == VoxelToolMode::Place && ray.direction.y.abs() > 1e-5 {
        let t = -ray.origin.y / ray.direction.y;
        if t > 0.0 {
            let hit = ray.origin + ray.direction * t;
            Some([(hit.x / s).floor() as i32, 0, (hit.z / s).floor() as i32])
        } else {
            None
        }
    } else {
        None
    }
}

pub(super) fn draw_voxel_hover_ghost(state: &AppState, ctx: &egui::Context) {
    if !state.voxel_studio.paint_in_viewport || state.voxel_studio.is_dragging {
        return;
    }
    let Some((mx, my)) = state.last_mouse_pos else {
        return;
    };
    let mode = active_voxel_mode(state);
    let Some(target) = raycast_voxel_target(state, mx, my, mode) else {
        return;
    };
    let s = state.voxel_studio.voxel_size.max(0.05);
    let r = state.voxel_studio.brush_radius.clamp(0, 2);
    let col = match mode {
        VoxelToolMode::Place => egui::Color32::from_rgb(90, 235, 130),
        VoxelToolMode::Paint => egui::Color32::from_rgb(80, 225, 255),
        VoxelToolMode::Fill => egui::Color32::from_rgb(255, 215, 70),
        VoxelToolMode::Erase => egui::Color32::from_rgb(245, 95, 95),
    };
    let rect = ctx.available_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("voxel_hover_ghost"),
    ));
    draw_ghost_box(state, &painter, rect, target, r, s, col);
    if state.voxel_studio.mirror_x && target[0] != 0 {
        draw_ghost_box(state, &painter, rect, [-target[0], target[1], target[2]], r, s, col);
    }
}

fn draw_ghost_box(
    state: &AppState,
    painter: &egui::Painter,
    rect: egui::Rect,
    center: [i32; 3],
    r: i32,
    s: f32,
    col: egui::Color32,
) {
    let bmin = core_math::vec3(
        (center[0] - r) as f32 * s,
        (center[1] - r) as f32 * s,
        (center[2] - r) as f32 * s,
    );
    let bmax = core_math::vec3(
        (center[0] + r + 1) as f32 * s,
        (center[1] + r + 1) as f32 * s,
        (center[2] + r + 1) as f32 * s,
    );
    let corners = [
        core_math::vec3(bmin.x, bmin.y, bmin.z),
        core_math::vec3(bmax.x, bmin.y, bmin.z),
        core_math::vec3(bmax.x, bmax.y, bmin.z),
        core_math::vec3(bmin.x, bmax.y, bmin.z),
        core_math::vec3(bmin.x, bmin.y, bmax.z),
        core_math::vec3(bmax.x, bmin.y, bmax.z),
        core_math::vec3(bmax.x, bmax.y, bmax.z),
        core_math::vec3(bmin.x, bmax.y, bmax.z),
    ];
    let proj: Vec<Option<egui::Pos2>> = corners
        .iter()
        .map(|&p| {
            state
                .camera
                .world_to_screen(p, rect.width(), rect.height())
                .map(|sp| egui::pos2(sp.x, sp.y))
        })
        .collect();
    let stroke = egui::Stroke::new(1.8_f32, col);
    for (a, b) in [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ] {
        if let (Some(pa), Some(pb)) = (proj[a], proj[b]) {
            painter.line_segment([pa, pb], stroke);
        }
    }
}

/// Handles LMB click in the 3D viewport when Voxel `paint_in_viewport` is active.
pub fn handle_voxel_viewport_click(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.voxel_studio.is_open || !state.voxel_studio.paint_in_viewport {
        return false;
    }
    let mode = active_voxel_mode(state);
    let Some(target) = raycast_voxel_target(state, mx, my, mode) else {
        return false;
    };

    let target_id = ensure_voxel_target(state);
    if state.voxel_studio.drag_start_mesh.is_none() {
        if let Some(graph_engine::NodeData::Mesh { base_mesh, .. }) =
            state.scene.nodes.get(target_id).map(|n| &n.data)
        {
            state.voxel_studio.drag_start_mesh = Some(base_mesh.clone());
        }
    }
    state.voxel_studio.is_dragging = true;
    state.voxel_studio.last_drag_coord = Some(target);
    if apply_voxel_brush(&mut state.voxel_studio, target, mode) {
        update_voxel_preview_mesh(state, target_id);
        state.window.request_redraw();
    }
    true
}

/// Continues drag-painting or drag-erasing voxels across the 3D viewport.
pub fn handle_voxel_viewport_drag(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.voxel_studio.is_dragging {
        return false;
    }
    let mode = active_voxel_mode(state);
    if let Some(target) = raycast_voxel_target(state, mx, my, mode) {
        if state.voxel_studio.last_drag_coord != Some(target) {
            state.voxel_studio.last_drag_coord = Some(target);
            if apply_voxel_brush(&mut state.voxel_studio, target, mode) {
                let target_id = ensure_voxel_target(state);
                update_voxel_preview_mesh(state, target_id);
                state.window.request_redraw();
            }
        }
    }
    true
}

/// Finalizes a voxel drag stroke as a single undoable `ReplaceNodeMeshCommand`.
pub fn handle_voxel_viewport_release(state: &mut AppState) -> bool {
    if !state.voxel_studio.is_dragging {
        return false;
    }
    state.voxel_studio.is_dragging = false;
    state.voxel_studio.last_drag_coord = None;
    let old_mesh = state.voxel_studio.drag_start_mesh.take();
    let mesh = state
        .voxel_studio
        .grid
        .to_greedy_mesh(state.voxel_studio.voxel_size);
    let target_id = ensure_voxel_target(state);
    let cmd = Box::new(ReplaceNodeMeshCommand {
        label: "Voxel Greedy Mesh Stroke",
        node_id: target_id,
        new_mesh: mesh,
        old_mesh,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
    }
    state.window.request_redraw();
    true
}

