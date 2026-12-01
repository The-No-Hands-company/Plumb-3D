//! Discrete Voxel & Block Modeling Studio Window (MagicaVoxel / Goxel Style).

use core_math::Transform;
use geo_kernel::VoxelGrid;
use graph_engine::{NodeData, NodeId, SceneNode};

use crate::state::AppState;

#[derive(Debug, Clone)]
pub struct VoxelStudioState {
    pub is_open: bool,
    pub grid: VoxelGrid,
    pub cursor: [i32; 3],
    pub box_end: [i32; 3],
    pub voxel_size: f32,
    pub color: [u8; 4],
    pub target_node: Option<NodeId>,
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
        let mesh = state
            .voxel_studio
            .grid
            .to_greedy_mesh(state.voxel_studio.voxel_size);
        let target_id = ensure_voxel_target(state);
        if let Some(node) = state.scene.nodes.get_mut(target_id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = mesh;
                *cached_render_mesh = None;
            }
        }
        state.scene.mark_dirty(target_id);
        state.sync_gpu_meshes();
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
