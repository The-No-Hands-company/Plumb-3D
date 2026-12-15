//! ZBrush-style `DragRect` VDM/Alpha stamping and Blender-style `F` / `Shift+F`
//! on-canvas modal radius & strength resizing for `plumb-sculptor`.

use std::sync::{Mutex, OnceLock};

use app::commands::SculptStrokeCommand;
use app::state::AppState;
use app::types::InteractionMode;
use core_math::{vec2, Vec3};
use graph_engine::NodeData;

use crate::sculpt_cursor_3d::build_tangent_basis;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SculptStrokeMode {
    #[default]
    Freehand,
    DragRect,
    Dots,
    Line,
}

impl SculptStrokeMode {
    pub const ALL: [Self; 4] = [Self::Freehand, Self::DragRect, Self::Dots, Self::Line];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Freehand => "Freehand",
            Self::DragRect => "DragRect",
            Self::Dots => "Dots",
            Self::Line => "Line",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
enum ModalResize {
    #[default]
    None,
    Radius { anchor_x: f32, anchor_y: f32, start: f32 },
    Strength { anchor_x: f32, anchor_y: f32, start: f32 },
}

#[derive(Debug, Clone, Copy)]
struct DragRectAnchor {
    anchor_world: Vec3,
    anchor_normal: Vec3,
    screen_start: [f32; 2],
    radius: f32,
}

#[derive(Debug, Clone, Copy)]
struct LineStrokeAnchor {
    start_world: Vec3,
    end_world: Vec3,
}

#[derive(Default)]
struct SculptStrokeUiState {
    mode: SculptStrokeMode,
    modal: ModalResize,
    drag_rect: Option<DragRectAnchor>,
    line_stroke: Option<LineStrokeAnchor>,
}

static STATE: OnceLock<Mutex<SculptStrokeUiState>> = OnceLock::new();

fn with_stroke_ui<R>(f: impl FnOnce(&mut SculptStrokeUiState) -> R) -> R {
    let lock = STATE.get_or_init(|| Mutex::new(SculptStrokeUiState::default()));
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

/// Starts `F` (Radius) or `Shift+F` (Strength) on-canvas modal resize.
pub fn trigger_modal_resize(state: &AppState, is_strength: bool) {
    let (ax, ay) = state.last_mouse_pos.unwrap_or((
        state.surface_config.width as f64 * 0.5,
        state.surface_config.height as f64 * 0.5,
    ));
    with_stroke_ui(|s| {
        s.modal = if is_strength {
            ModalResize::Strength {
                anchor_x: ax as f32,
                anchor_y: ay as f32,
                start: state.sculpt_settings.strength,
            }
        } else {
            ModalResize::Radius {
                anchor_x: ax as f32,
                anchor_y: ay as f32,
                start: state.sculpt_settings.radius,
            }
        };
    });
}

/// Renders stroke mode selector buttons in the top bar.
pub fn draw_stroke_mode_bar(ui: &mut egui::Ui) {
    with_stroke_ui(|s| {
        ui.menu_button(format!("Stroke: {}", s.mode.label()), |ui| {
            for mode in SculptStrokeMode::ALL {
                if ui.selectable_label(s.mode == mode, mode.label()).clicked() {
                    s.mode = mode;
                    ui.close_menu();
                }
            }
        });
    });
}

/// Handles modal `F`/`Shift+F` resizing and `DragRect` VDM/Alpha stamping in the viewport.
pub fn draw_and_handle_modal_and_drag_rect(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let primary_pressed = ctx.input(|i| i.pointer.primary_pressed());
    let primary_down = ctx.input(|i| i.pointer.primary_down());
    let primary_released = ctx.input(|i| i.pointer.primary_released());
    let esc_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let over_ui = ctx.is_pointer_over_area();

    // 1. Modal F / Shift+F Resize
    let modal = with_stroke_ui(|s| s.modal);
    match modal {
        ModalResize::None => {}
        ModalResize::Radius {
            anchor_x,
            anchor_y,
            start,
        } => {
            if let Some(p) = pointer {
                let dx = p.x - anchor_x;
                state.sculpt_settings.radius = (start + dx * 0.004).clamp(0.02, 4.0);
                draw_modal_overlay(&ctx, anchor_x, anchor_y, format!("Radius: {:.2}", state.sculpt_settings.radius), 40.0 + (state.sculpt_settings.radius * 45.0).min(180.0));
            }
            if esc_pressed {
                state.sculpt_settings.radius = start;
                with_stroke_ui(|s| s.modal = ModalResize::None);
            } else if primary_pressed || enter_pressed {
                with_stroke_ui(|s| s.modal = ModalResize::None);
            }
            return;
        }
        ModalResize::Strength {
            anchor_x,
            anchor_y,
            start,
        } => {
            if let Some(p) = pointer {
                let dx = p.x - anchor_x;
                state.sculpt_settings.strength = (start + dx * 0.003).clamp(0.01, 2.0);
                draw_modal_overlay(&ctx, anchor_x, anchor_y, format!("Strength: {:.2}", state.sculpt_settings.strength), 52.0);
            }
            if esc_pressed {
                state.sculpt_settings.strength = start;
                with_stroke_ui(|s| s.modal = ModalResize::None);
            } else if primary_pressed || enter_pressed {
                with_stroke_ui(|s| s.modal = ModalResize::None);
            }
            return;
        }
    }

    // 2. ZBrush-style Alt+Click SubTool pick in viewport
    if state.alt_pressed && primary_pressed && !over_ui && state.interaction_mode == InteractionMode::Sculpt {
        if let Some(p) = pointer {
            let screen = ctx.screen_rect();
            let sw = screen.width().max(1.0);
            let sh = screen.height().max(1.0);
            let ray = state.camera.screen_to_ray(vec2((p.x - screen.left()) / sw, (p.y - screen.top()) / sh));
            if let Some((picked_id, picked_name)) = pick_subtool_node(state, ray.origin, ray.direction) {
                if Some(picked_id) != state.selected_node {
                    state.selected_node = Some(picked_id);
                    state.set_status_message(format!("Switched SubTool: {} [Alt+Click]", picked_name));
                    state.window.request_redraw();
                    return;
                }
            }
        }
    }

    // 3. DragRect & Line Stroke Modes
    let mode = with_stroke_ui(|s| s.mode);
    if state.interaction_mode != InteractionMode::Sculpt {
        with_stroke_ui(|s| {
            s.drag_rect = None;
            s.line_stroke = None;
        });
        return;
    }

    let screen = ctx.screen_rect();
    let sw = screen.width().max(1.0);
    let sh = screen.height().max(1.0);

    if mode == SculptStrokeMode::Line {
        with_stroke_ui(|s| s.drag_rect = None);
        if primary_pressed && !over_ui {
            if let Some(p) = pointer {
                let ray = state.camera.screen_to_ray(vec2((p.x - screen.left()) / sw, (p.y - screen.top()) / sh));
                if let Some((hit_w, _)) = raycast_sculpt(state, ray.origin, ray.direction) {
                    with_stroke_ui(|s| {
                        s.line_stroke = Some(LineStrokeAnchor {
                            start_world: hit_w,
                            end_world: hit_w,
                        });
                    });
                }
            }
        } else if primary_down {
            if let Some(p) = pointer {
                let ray = state.camera.screen_to_ray(vec2((p.x - screen.left()) / sw, (p.y - screen.top()) / sh));
                let hit_opt = raycast_sculpt(state, ray.origin, ray.direction);
                let line_opt = with_stroke_ui(|s| {
                    if let (Some(ref mut ls), Some((hw, _))) = (&mut s.line_stroke, hit_opt) {
                        ls.end_world = hw;
                    }
                    s.line_stroke
                });
                if let Some(ls) = line_opt {
                    draw_line_stroke_preview(state, &ctx, ls, sw, sh);
                }
            }
        } else if primary_released {
            let line_opt = with_stroke_ui(|s| s.line_stroke.take());
            if let Some(ls) = line_opt {
                apply_line_stroke_dabs(state, ls);
            }
        }
        return;
    }

    with_stroke_ui(|s| s.line_stroke = None);
    if mode != SculptStrokeMode::DragRect {
        with_stroke_ui(|s| s.drag_rect = None);
        return;
    }
    if primary_pressed && !over_ui {
        if let Some(p) = pointer {
            let ray = state.camera.screen_to_ray(vec2((p.x - screen.left()) / sw, (p.y - screen.top()) / sh));
            if let Some((hit_w, hit_n)) = raycast_sculpt(state, ray.origin, ray.direction) {
                with_stroke_ui(|s| {
                    s.drag_rect = Some(DragRectAnchor {
                        anchor_world: hit_w,
                        anchor_normal: hit_n,
                        screen_start: [p.x, p.y],
                        radius: state.sculpt_settings.radius * 0.25,
                    });
                });
            }
        }
    } else if primary_down {
        if let Some(p) = pointer {
            let anchor_opt = with_stroke_ui(|s| {
                if let Some(ref mut dr) = s.drag_rect {
                    let dx = p.x - dr.screen_start[0];
                    let dy = p.y - dr.screen_start[1];
                    dr.radius = ((dx * dx + dy * dy).sqrt() * 0.006).clamp(0.05, 3.0);
                }
                s.drag_rect
            });
            if let Some(dr) = anchor_opt {
                draw_drag_rect_preview(state, &ctx, dr, sw, sh);
            }
        }
    } else if primary_released {
        let anchor_opt = with_stroke_ui(|s| s.drag_rect.take());
        if let Some(dr) = anchor_opt {
            apply_drag_rect_stamp(state, dr);
        }
    }
}

fn draw_modal_overlay(ctx: &egui::Context, ax: f32, ay: f32, label: String, px_r: f32) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("plumb_sculptor_modal_resize"),
    ));
    let c = egui::pos2(ax, ay);
    painter.circle_stroke(c, px_r, egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 190, 95)));
    painter.text(
        c + egui::vec2(0.0, -px_r - 14.0),
        egui::Align2::CENTER_BOTTOM,
        label,
        egui::FontId::proportional(13.0),
        egui::Color32::WHITE,
    );
}

fn draw_drag_rect_preview(
    state: &AppState,
    ctx: &egui::Context,
    dr: DragRectAnchor,
    sw: f32,
    sh: f32,
) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("plumb_sculptor_drag_rect"),
    ));
    let (t, b) = build_tangent_basis(dr.anchor_normal);
    let r = dr.radius;
    let corners = [
        dr.anchor_world + (-t - b) * r,
        dr.anchor_world + (t - b) * r,
        dr.anchor_world + (t + b) * r,
        dr.anchor_world + (-t + b) * r,
    ];
    let mut pts = Vec::with_capacity(5);
    for c in corners {
        if let Some(sp) = state.camera.world_to_screen(c + dr.anchor_normal * 0.004, sw, sh) {
            pts.push(egui::pos2(sp.x, sp.y));
        }
    }
    if pts.len() == 4 {
        pts.push(pts[0]);
        painter.add(egui::Shape::line(
            pts,
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(120, 225, 255)),
        ));
    }
}

fn apply_drag_rect_stamp(state: &mut AppState, dr: DragRectAnchor) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let stamp = state.active_vdm_preset.build_stamp(32);
    let strength = state.sculpt_settings.strength;
    let mut cmd_opt: Option<Box<dyn graph_engine::Command>> = None;
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        let inv = node.world_matrix.inverse();
        let lp = inv.transform_point3(dr.anchor_world);
        let ln = inv.transform_vector3(dr.anchor_normal).normalize_or_zero();
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            let old_mesh = base_mesh.clone();
            base_mesh.apply_vdm_stamp(lp, ln, dr.radius, strength, &stamp);
            cmd_opt = app::commands::DeltaVertexCommand::from_mesh_diff(
                sel_id,
                format!("DragRect VDM ({:?})", state.active_vdm_preset),
                &old_mesh,
                base_mesh,
            )
            .map(|c| Box::new(c) as Box<dyn graph_engine::Command>)
            .or_else(|| {
                Some(Box::new(SculptStrokeCommand {
                    node_id: sel_id,
                    brush_name: format!("DragRect VDM ({:?})", state.active_vdm_preset),
                    old_mesh,
                    new_mesh: base_mesh.clone(),
                }))
            });
        }
    }
    if let Some(cmd) = cmd_opt {
        state.execute_command(cmd);
    }
    state.sculpt_bvh_cache.remove(&sel_id);
    state.sync_gpu_meshes();
}

fn draw_line_stroke_preview(
    state: &AppState,
    ctx: &egui::Context,
    ls: LineStrokeAnchor,
    sw: f32,
    sh: f32,
) {
    let (Some(a), Some(b)) = (
        state.camera.world_to_screen(ls.start_world, sw, sh),
        state.camera.world_to_screen(ls.end_world, sw, sh),
    ) else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("plumb_sculptor_line_stroke"),
    ));
    let pa = egui::pos2(a.x, a.y);
    let pb = egui::pos2(b.x, b.y);
    painter.line_segment(
        [pa, pb],
        egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(255, 200, 80)),
    );
    painter.circle_filled(pa, 4.0, egui::Color32::from_rgb(100, 225, 255));
    painter.circle_filled(pb, 4.0, egui::Color32::from_rgb(255, 140, 60));
}

fn apply_line_stroke_dabs(state: &mut AppState, ls: LineStrokeAnchor) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let dist = ls.start_world.distance(ls.end_world);
    let spacing = (state.sculpt_settings.radius * state.sculpt_settings.stroke_spacing.clamp(0.05, 1.0))
        .max(0.02);
    let steps = ((dist / spacing).ceil() as usize).clamp(1, 128);
    let settings = state.sculpt_settings;

    let mut cmd_opt: Option<Box<dyn graph_engine::Command>> = None;
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        let world_mat = node.world_matrix;
        let inv = world_mat.inverse();
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            let old_mesh = base_mesh.clone();
            let bvh = geo_kernel::MeshBvh::build(base_mesh);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let w_pt = ls.start_world.lerp(ls.end_world, t);
                let l_pt = inv.transform_point3(w_pt);
                let ray_dir = state.camera.screen_to_ray(core_math::vec2(0.5, 0.5)).direction;
                let l_dir = inv.transform_vector3(ray_dir).normalize_or_zero();
                let hit_n = bvh
                    .raycast_local(l_pt - l_dir * 0.2, l_dir, false)
                    .map(|(_, n, _)| n)
                    .unwrap_or(Vec3::Y);
                base_mesh.apply_sculpt_brush(l_pt, hit_n, &settings, None);
            }
            base_mesh.update_normals();
            node.is_dirty = true;
            cmd_opt = app::commands::DeltaVertexCommand::from_mesh_diff(
                sel_id,
                "Line Stroke".to_string(),
                &old_mesh,
                base_mesh,
            )
            .map(|c| Box::new(c) as Box<dyn graph_engine::Command>)
            .or_else(|| {
                Some(Box::new(SculptStrokeCommand {
                    node_id: sel_id,
                    brush_name: "Line Stroke".to_string(),
                    old_mesh,
                    new_mesh: base_mesh.clone(),
                }))
            });
        }
    }
    if let Some(cmd) = cmd_opt {
        state.execute_command(cmd);
    }
    state.sculpt_bvh_cache.remove(&sel_id);
    state.sync_gpu_meshes();
}

fn pick_subtool_node(state: &AppState, origin: Vec3, dir: Vec3) -> Option<(graph_engine::NodeId, String)> {
    let mut best_t = f32::INFINITY;
    let mut best: Option<(graph_engine::NodeId, String)> = None;
    for (nid, node) in &state.scene.nodes {
        if !node.visible {
            continue;
        }
        let NodeData::Mesh { ref base_mesh, .. } = node.data else {
            continue;
        };
        let inv = node.world_matrix.inverse();
        let lo = inv.transform_point3(origin);
        let ld = inv.transform_vector3(dir).normalize_or_zero();
        let hit_t = if let Some((_, _, ref bvh)) = state.sculpt_bvh_cache.get(&nid) {
            bvh.raycast_local(lo, ld, false).map(|(t, _, _)| t)
        } else {
            let world_ray = core_math::Ray::new(origin, dir);
            base_mesh.raycast(&world_ray, &node.world_matrix).map(|h| h.distance)
        };
        if let Some(t) = hit_t {
            if t < best_t {
                best_t = t;
                best = Some((nid, node.name.clone()));
            }
        }
    }
    best
}

pub fn raycast_sculpt(state: &AppState, origin: Vec3, dir: Vec3) -> Option<(Vec3, Vec3)> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let mat = node.world_matrix;
    let inv = mat.inverse();
    let local_o = inv.transform_point3(origin);
    let local_d = inv.transform_vector3(dir).normalize_or_zero();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sculpt_stroke_modes_should_have_4_distinct_labels() {
        assert_eq!(SculptStrokeMode::ALL.len(), 4);
        assert_eq!(SculptStrokeMode::DragRect.label(), "DragRect");
    }
}
