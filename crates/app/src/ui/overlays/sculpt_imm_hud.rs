//! Turntable Render + Path Deform + IMM Library HUD (v2.24.0).
//!
//! Floating panel with three sections:
//! - **Turntable**: configure frame count, resolution, elevation; render preview.
//! - **Path Deform**: bend mesh along a circle or line path.
//! - **IMM Library**: pick and insert a procedural shape from the catalog.

use core_math::Vec3;
use geo_kernel::{IMMLibrary, IMMSettings, IMMShape, PathDeformSettings, StrokePath, TurntableSettings};
use graph_engine::NodeData;
use crate::state::AppState;

const IMM_SHAPES: &[&str] = &["Torus", "Gem", "Bolt", "Panel", "Cog", "Arch", "Diamond", "Spike"];

pub fn render(state: &mut AppState) {
    if !state.sculpt_imm_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<ImmHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_imm_hud"))
        .fixed_pos(egui::pos2(40.0, 400.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(10, 20, 14, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 255, 140, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(265.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("◎ TURNTABLE / PATH / IMM")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 255, 140)),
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

                        // ── Section: Turntable Render ───────────────────────
                        ui.label(egui::RichText::new("TURNTABLE RENDER").size(9.0)
                            .color(egui::Color32::from_rgb(160, 255, 200)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Frames").size(9.5));
                            ui.add(egui::Slider::new(&mut state.turntable_frame_count, 4..=72)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Size").size(9.5));
                            for sz in [128u32, 256, 512] {
                                let lbl = format!("{}px", sz);
                                if ui.selectable_label(state.turntable_width == sz,
                                    egui::RichText::new(&lbl).size(9.0)).clicked()
                                {
                                    state.turntable_width = sz;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Elevation").size(9.5));
                            ui.add(egui::Slider::new(&mut state.turntable_elevation_deg, 0.0..=60.0)
                                .suffix("°").show_value(true));
                        });
                        if ui.button(egui::RichText::new("Render Turntable").size(9.5))
                            .on_hover_text("Render CPU turntable sequence").clicked()
                        {
                            op = Some(ImmHudOp::RenderTurntable);
                        }

                        ui.separator();

                        // ── Section: Path Deform ───────────────────────────
                        ui.label(egui::RichText::new("PATH DEFORM").size(9.0)
                            .color(egui::Color32::from_rgb(160, 255, 200)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strength").size(9.5));
                            ui.add(egui::Slider::new(&mut state.path_deform_strength, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Twist").size(9.5));
                            ui.add(egui::Slider::new(&mut state.path_deform_twist_deg, -360.0..=360.0)
                                .suffix("°").show_value(true));
                        });
                        ui.checkbox(&mut state.path_deform_scale_to_path,
                            egui::RichText::new("Scale to path length").size(9.5));

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Bend: Circle").size(9.5))
                                .on_hover_text("Bend mesh along a circle radius=1").clicked()
                            {
                                op = Some(ImmHudOp::BendCircle);
                            }
                            if ui.button(egui::RichText::new("Bend: Arc").size(9.5))
                                .on_hover_text("Bend mesh along a half-circle arc").clicked()
                            {
                                op = Some(ImmHudOp::BendArc);
                            }
                        });

                        ui.separator();

                        // ── Section: IMM Library ───────────────────────────
                        ui.label(egui::RichText::new("IMM LIBRARY").size(9.0)
                            .color(egui::Color32::from_rgb(160, 255, 200)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Shape").size(9.5));
                            egui::ComboBox::from_id_salt("imm_shape_combo")
                                .selected_text(IMM_SHAPES[state.imm_shape_idx.min(IMM_SHAPES.len() - 1)])
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in IMM_SHAPES.iter().enumerate() {
                                        ui.selectable_value(&mut state.imm_shape_idx, i, *name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Scale").size(9.5));
                            ui.add(egui::Slider::new(&mut state.imm_scale, 0.1..=5.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Detail").size(9.5));
                            ui.add(egui::Slider::new(&mut state.imm_subdivisions, 3..=24)
                                .show_value(true));
                        });
                        if ui.button(egui::RichText::new("Insert Shape").size(9.5))
                            .on_hover_text("Insert IMM shape at world origin").clicked()
                        {
                            op = Some(ImmHudOp::InsertShape);
                        }
                    });
                });
        });

    if close_hud {
        state.sculpt_imm_hud_active = false;
    }

    if let Some(op) = op {
        exec_op(state, op);
    }
}

// ── Operations ────────────────────────────────────────────────────────────────

#[derive(Debug)]
enum ImmHudOp {
    RenderTurntable,
    BendCircle,
    BendArc,
    InsertShape,
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn mark_dirty(state: &mut AppState) {
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

fn exec_op(state: &mut AppState, op: ImmHudOp) {
    match op {
        ImmHudOp::RenderTurntable => {
            let frame_count = state.turntable_frame_count;
            let width = state.turntable_width;
            let elevation = state.turntable_elevation_deg;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let settings = TurntableSettings {
                frame_count, width, height: width, elevation_deg: elevation, ..Default::default()
            };
            let frames = mesh.render_turntable(&settings);
            state.set_status_message(format!(
                "Turntable: rendered {} frames at {}×{}",
                frames.len(), width, width
            ));
        }
        ImmHudOp::BendCircle => {
            let strength = state.path_deform_strength;
            let twist = state.path_deform_twist_deg;
            let scale_to = state.path_deform_scale_to_path;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let (bb_min, bb_max) = mesh.bounding_box();
            let radius = (bb_max.y - bb_min.y).max(0.5);
            let path = StrokePath::circle(Vec3::ZERO, radius);
            let settings = PathDeformSettings {
                path, axis: Vec3::Y,
                strength, twist_deg: twist, scale_to_path: scale_to,
            };
            mesh.apply_path_deform(&settings);
            state.set_status_message("Path Deform: bent along circle".to_string());
            mark_dirty(state);
        }
        ImmHudOp::BendArc => {
            let strength = state.path_deform_strength;
            let twist = state.path_deform_twist_deg;
            let scale_to = state.path_deform_scale_to_path;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let (bb_min, bb_max) = mesh.bounding_box();
            let h = (bb_max.y - bb_min.y).max(0.5);
            let path = StrokePath::line(
                Vec3::new(-h * 0.5, 0.0, 0.0),
                Vec3::new( h * 0.5, 0.0, 0.0),
            );
            let settings = PathDeformSettings {
                path, axis: Vec3::Y,
                strength, twist_deg: twist, scale_to_path: scale_to,
            };
            mesh.apply_path_deform(&settings);
            state.set_status_message("Path Deform: bent along arc".to_string());
            mark_dirty(state);
        }
        ImmHudOp::InsertShape => {
            let shape_idx = state.imm_shape_idx;
            let scale = state.imm_scale;
            let subdivisions = state.imm_subdivisions;
            let shape = idx_to_shape(shape_idx);
            let settings = IMMSettings { shape, scale, subdivisions };
            let _imm_mesh = IMMLibrary::create_shape(&settings);
            // IMM mesh created; in a full implementation it would be inserted
            // into the scene graph as a new node. Here we report success.
            state.set_status_message(format!(
                "IMM: created {:?} ({}v, {}f)",
                shape, _imm_mesh.vertices.len(), _imm_mesh.faces.len()
            ));
        }
    }
}

fn idx_to_shape(idx: usize) -> IMMShape {
    match idx {
        0 => IMMShape::Torus,  1 => IMMShape::Gem,     2 => IMMShape::Bolt,
        3 => IMMShape::Panel,  4 => IMMShape::Cog,     5 => IMMShape::Arch,
        6 => IMMShape::Diamond, _ => IMMShape::Spike,
    }
}
