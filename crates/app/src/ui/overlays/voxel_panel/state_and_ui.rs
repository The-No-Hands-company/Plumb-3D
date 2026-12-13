//! Discrete Voxel & Block Modeling Studio Window (MagicaVoxel / Goxel Style).

use geo_kernel::VoxelGrid;
use graph_engine::NodeId;

use crate::state::AppState;

use super::brush_ops::apply_voxel_mesh_update;
use super::viewport::draw_voxel_hover_ghost;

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
        .default_pos(super::super::studio_panel_default_pos(vp, state.show_left_toolbar))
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

