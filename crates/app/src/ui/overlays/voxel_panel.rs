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
        }
    }
}

/// Renders the interactive Discrete Voxel Modeling floating studio window.
pub fn render(state: &mut AppState) {
    if !state.voxel_studio.is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let mut open = state.voxel_studio.is_open;
    let mut needs_eval = false;
    let mut bake_requested = false;

    egui::Window::new("Voxel Block Studio (Greedy Mesh)")
        .open(&mut open)
        .default_width(290.0)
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

/// Handles LMB click in the 3D viewport when Voxel `paint_in_viewport` is active.
pub fn handle_voxel_viewport_click(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.voxel_studio.is_open || !state.voxel_studio.paint_in_viewport {
        return false;
    }
    let ray = state.get_screen_ray(mx, my);
    let s = state.voxel_studio.voxel_size.max(0.05);

    // Raycast against existing voxel AABBs first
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

    let mode = if state.shift_pressed {
        VoxelToolMode::Erase
    } else {
        state.voxel_studio.tool_mode
    };
    let changed = if let Some((coord, normal)) = best_hit {
        let target = match mode {
            VoxelToolMode::Place => [
                coord[0] + normal[0],
                coord[1] + normal[1],
                coord[2] + normal[2],
            ],
            VoxelToolMode::Paint | VoxelToolMode::Erase => coord,
        };
        apply_voxel_brush(&mut state.voxel_studio, target, mode)
    } else if mode == VoxelToolMode::Place && ray.direction.y.abs() > 1e-5 {
        // Intersect ground plane Y = 0
        let t = -ray.origin.y / ray.direction.y;
        if t > 0.0 {
            let hit = ray.origin + ray.direction * t;
            let place = [
                (hit.x / s).floor() as i32,
                0,
                (hit.z / s).floor() as i32,
            ];
            apply_voxel_brush(&mut state.voxel_studio, place, mode)
        } else {
            false
        }
    } else {
        false
    };

    if changed {
        apply_voxel_mesh_update(state);
        state.window.request_redraw();
    }
    true
}

fn apply_voxel_brush(
    studio: &mut VoxelStudioState,
    center: [i32; 3],
    mode: VoxelToolMode,
) -> bool {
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

fn apply_voxel_op(
    studio: &mut VoxelStudioState,
    coord: [i32; 3],
    col: [u8; 4],
    mode: VoxelToolMode,
) -> bool {
    match mode {
        VoxelToolMode::Erase => studio.grid.erase_voxel(coord),
        VoxelToolMode::Paint | VoxelToolMode::Place => {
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
