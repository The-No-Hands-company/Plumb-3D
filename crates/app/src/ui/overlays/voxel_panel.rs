//! Discrete Voxel & Block Modeling Studio Window (MagicaVoxel / Goxel Style).

use core_math::Transform;
use geo_kernel::VoxelGrid;
use graph_engine::{NodeId, SceneNode};

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelToolMode {
    #[default]
    Place,
    Paint,
    Fill,
    Erase,
}

#[derive(Debug, Clone)]
pub struct VoxelStudioState {
    pub is_open: bool,
    pub grid: VoxelGrid,
    pub cursor: [i32; 3],
    pub box_end: [i32; 3],
    pub voxel_size: f32,
    pub color: [u8; 4],
    pub target_node: Option<NodeId>,
    pub paint_in_viewport: bool,
    pub tool_mode: VoxelToolMode,
    pub brush_radius: i32,
    pub mirror_x: bool,
    pub is_dragging: bool,
    pub last_drag_coord: Option<[i32; 3]>,
    pub drag_start_mesh: Option<geo_kernel::Mesh>,
}

impl Default for VoxelStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            grid: VoxelGrid::new(),
            cursor: [0, 0, 0],
            box_end: [2, 1, 2],
            voxel_size: 0.5,
            color: [185, 190, 200, 255],
            target_node: None,
            paint_in_viewport: true,
            tool_mode: VoxelToolMode::Place,
            brush_radius: 0,
            mirror_x: false,
            is_dragging: false,
            last_drag_coord: None,
            drag_start_mesh: None,
        }
    }
}

/// Renders the interactive Discrete Voxel Modeling floating studio window.
pub fn render(state: &mut AppState) {
    if !state.voxel_studio.is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    draw_voxel_hover_ghost(state, &ctx);
    let mut open = state.voxel_studio.is_open;
    let mut needs_eval = false;
    let mut bake_requested = false;

    let vp = ctx.available_rect();
    egui::Window::new("Voxel Block Studio (Greedy Mesh)")
        .open(&mut open)
        .default_pos(super::studio_panel_default_pos(vp, state.show_left_toolbar))
        .default_width(290.0)
        .constrain_to(vp)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.label(
                egui::RichText::new(
                    "Place, erase, mirror, and extrude discrete voxel blocks with greedy quad meshing.",
                )
                .small()
                .weak(),
            );
            ui.separator();

            ui.horizontal(|ui| {
                ui.checkbox(&mut state.voxel_studio.paint_in_viewport, "Click 3D");
                ui.selectable_value(&mut state.voxel_studio.tool_mode, VoxelToolMode::Place, "Place");
                ui.selectable_value(&mut state.voxel_studio.tool_mode, VoxelToolMode::Paint, "Paint");
                ui.selectable_value(&mut state.voxel_studio.tool_mode, VoxelToolMode::Fill, "Fill");
                ui.selectable_value(&mut state.voxel_studio.tool_mode, VoxelToolMode::Erase, "Erase");
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut state.voxel_studio.mirror_x, "Sym X");
                ui.label("Brush:");
                ui.selectable_value(&mut state.voxel_studio.brush_radius, 0, "1x1");
                ui.selectable_value(&mut state.voxel_studio.brush_radius, 1, "3x3");
            });

            ui.horizontal_wrapped(|ui| {
                ui.label("Color:");
                ui.color_edit_button_srgba_unmultiplied(&mut state.voxel_studio.color);
                for swatch in [
                    [185, 190, 200, 255],
                    [130, 95, 65, 255],
                    [80, 145, 75, 255],
                    [180, 75, 65, 255],
                    [225, 180, 75, 255],
                    [75, 135, 205, 255],
                    [235, 235, 240, 255],
                    [50, 54, 62, 255],
                ] {
                    let c32 = egui::Color32::from_rgba_unmultiplied(
                        swatch[0], swatch[1], swatch[2], swatch[3],
                    );
                    if ui
                        .add(egui::Button::new("  ").fill(c32))
                        .clicked()
                    {
                        state.voxel_studio.color = swatch;
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Voxel Size:");
                needs_eval |= ui
                    .add(
                        egui::DragValue::new(&mut state.voxel_studio.voxel_size)
                            .speed(0.02)
                            .range(0.05..=2.0)
                            .suffix("m"),
                    )
                    .changed();
                ui.label(format!("Blocks: {}", state.voxel_studio.grid.voxels.len()));
            });

            ui.horizontal(|ui| {
                ui.label("Cursor:");
                ui.add(egui::DragValue::new(&mut state.voxel_studio.cursor[0]).prefix("X "));
                ui.add(egui::DragValue::new(&mut state.voxel_studio.cursor[1]).prefix("Y "));
                ui.add(egui::DragValue::new(&mut state.voxel_studio.cursor[2]).prefix("Z "));
            });

            ui.horizontal(|ui| {
                if ui.button("+ Place").clicked() {
                    let c = state.voxel_studio.cursor;
                    let col = state.voxel_studio.color;
                    state.voxel_studio.grid.set_voxel(c, col);
                    needs_eval = true;
                }
                if ui.button("- Erase").clicked() {
                    let c = state.voxel_studio.cursor;
                    state.voxel_studio.grid.erase_voxel(c);
                    needs_eval = true;
                }
                if ui.button("Extrude Top").clicked() {
                    let col = state.voxel_studio.color;
                    state.voxel_studio.grid.extrude_top_layer(col);
                    needs_eval = true;
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Box Max:");
                ui.add(egui::DragValue::new(&mut state.voxel_studio.box_end[0]).prefix("X "));
                ui.add(egui::DragValue::new(&mut state.voxel_studio.box_end[1]).prefix("Y "));
                ui.add(egui::DragValue::new(&mut state.voxel_studio.box_end[2]).prefix("Z "));
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Fill Box").clicked() {
                    let a = state.voxel_studio.cursor;
                    let b = state.voxel_studio.box_end;
                    let col = state.voxel_studio.color;
                    state.voxel_studio.grid.fill_box(a, b, col);
                    needs_eval = true;
                }
                if ui.button("Mirror X").clicked() {
                    state.voxel_studio.grid.mirror_x();
                    needs_eval = true;
                }
                if ui.button("Mirror Z").clicked() {
                    state.voxel_studio.grid.mirror_z();
                    needs_eval = true;
                }
                if ui.button("Clear").clicked() {
                    state.voxel_studio.grid.voxels.clear();
                    needs_eval = true;
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Rebuild Greedy Mesh").clicked() {
                    needs_eval = true;
                }
                if ui.button("Bake to Static Mesh").clicked() {
                    bake_requested = true;
                }
            });
        });

    state.voxel_studio.is_open = open;

    if needs_eval {
        apply_voxel_mesh_update(state);
    }

    if bake_requested {
        state.voxel_studio.target_node = None;
        state.voxel_studio.grid = VoxelGrid::new();
        state.voxel_studio.is_open = false;
        state.set_status_message("Baked Greedy Voxel Mesh to editable mesh!");
    }
}

fn ensure_voxel_target(state: &mut AppState) -> NodeId {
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

fn active_voxel_mode(state: &AppState) -> VoxelToolMode {
    if state.shift_pressed {
        VoxelToolMode::Erase
    } else {
        state.voxel_studio.tool_mode
    }
}

fn raycast_voxel_target(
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

fn draw_voxel_hover_ghost(state: &AppState, ctx: &egui::Context) {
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

fn update_voxel_preview_mesh(state: &mut AppState, target_id: NodeId) {
    let mesh = state
        .voxel_studio
        .grid
        .to_greedy_mesh(state.voxel_studio.voxel_size);
    if let Some(node) = state.scene.nodes.get_mut(target_id) {
        if let graph_engine::NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            *base_mesh = mesh;
            *cached_render_mesh = None;
            state.scene.mark_dirty(target_id);
        }
    }
    state.sync_gpu_meshes();
}

fn apply_voxel_brush(
    studio: &mut VoxelStudioState,
    center: [i32; 3],
    mode: VoxelToolMode,
) -> bool {
    if mode == VoxelToolMode::Fill {
        return flood_fill_voxels(studio, center);
    }
    let r = studio.brush_radius.clamp(0, 2);
    let col = studio.color;
    let mut changed = false;
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                let p = [center[0] + dx, center[1] + dy, center[2] + dz];
                changed |= apply_voxel_op(studio, p, col, mode);
                if studio.mirror_x && p[0] != 0 {
                    changed |= apply_voxel_op(studio, [-p[0], p[1], p[2]], col, mode);
                }
            }
        }
    }
    if mode != VoxelToolMode::Erase {
        studio.cursor = center;
    }
    changed
}

fn flood_fill_voxels(studio: &mut VoxelStudioState, start: [i32; 3]) -> bool {
    let Some(&target_col) = studio.grid.voxels.get(&start) else {
        return false;
    };
    let new_col = studio.color;
    if target_col == new_col {
        return false;
    }
    let mut queue = std::collections::VecDeque::new();
    let mut visited = std::collections::HashSet::new();
    queue.push_back(start);
    visited.insert(start);
    let mut count = 0usize;
    while let Some(c) = queue.pop_front() {
        if count >= 4096 {
            break;
        }
        studio.grid.set_voxel(c, new_col);
        if studio.mirror_x && c[0] != 0 {
            let m = [-c[0], c[1], c[2]];
            if studio.grid.voxels.contains_key(&m) {
                studio.grid.set_voxel(m, new_col);
            }
        }
        count += 1;
        for d in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let n = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
            if !visited.contains(&n) && studio.grid.voxels.get(&n) == Some(&target_col) {
                visited.insert(n);
                queue.push_back(n);
            }
        }
    }
    studio.cursor = start;
    count > 0
}

fn apply_voxel_op(
    studio: &mut VoxelStudioState,
    coord: [i32; 3],
    col: [u8; 4],
    mode: VoxelToolMode,
) -> bool {
    match mode {
        VoxelToolMode::Erase => studio.grid.erase_voxel(coord),
        VoxelToolMode::Paint | VoxelToolMode::Place | VoxelToolMode::Fill => {
            studio.grid.set_voxel(coord, col);
            true
        }
    }
}

fn apply_voxel_mesh_update(state: &mut AppState) {
    let mesh = state
        .voxel_studio
        .grid
        .to_greedy_mesh(state.voxel_studio.voxel_size);
    let target_id = ensure_voxel_target(state);
    let cmd = Box::new(ReplaceNodeMeshCommand {
        label: "Voxel Greedy Mesh Edit",
        node_id: target_id,
        new_mesh: mesh,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
    }
}

fn ray_aabb_hit(
    orig: core_math::Vec3,
    dir: core_math::Vec3,
    bmin: core_math::Vec3,
    bmax: core_math::Vec3,
) -> Option<(f32, [i32; 3])> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut hit_normal = [0i32; 3];

    for axis in 0..3 {
        let o = orig[axis];
        let d = dir[axis];
        let mn = bmin[axis];
        let mx = bmax[axis];
        if d.abs() < 1e-7 {
            if o < mn || o > mx {
                return None;
            }
            continue;
        }
        let mut t1 = (mn - o) / d;
        let mut t2 = (mx - o) / d;
        let mut n = [0i32; 3];
        n[axis] = -1;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            n[axis] = 1;
        }
        if t1 > tmin {
            tmin = t1;
            hit_normal = n;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    Some((tmin, hit_normal))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voxel_brush_symmetry_and_flood_fill() {
        let mut st = VoxelStudioState::default();
        st.mirror_x = true;
        st.brush_radius = 0;
        assert!(apply_voxel_brush(&mut st, [2, 0, 0], VoxelToolMode::Place));
        assert!(st.grid.voxels.contains_key(&[2, 0, 0]));
        assert!(st.grid.voxels.contains_key(&[-2, 0, 0]));
        st.color = [255, 0, 0, 255];
        assert!(flood_fill_voxels(&mut st, [2, 0, 0]));
        assert_eq!(st.grid.voxels.get(&[2, 0, 0]), Some(&[255, 0, 0, 255]));
    }
}
