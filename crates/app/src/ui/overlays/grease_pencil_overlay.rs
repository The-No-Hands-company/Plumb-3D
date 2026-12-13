//! Live viewport renderer for Grease Pencil strokes (with onion skinning)
//! and analytical `OverlaySettings` diagnostics (normals, bone labels).

use core_math::Vec3;
use graph_engine::{GpSpaceType, GpStroke, NodeData};
use render_viewport::NormalsDisplayMode;

use crate::state::AppState;

/// Captures interactive freehand Grease Pencil strokes from viewport pointer drag
/// when `state.gp_draw_mode` is enabled, committing to the active layer keyframe on release.
pub fn handle_freehand_draw(state: &mut AppState) {
    if !state.gp_draw_mode {
        state.gp_active_stroke = None;
        return;
    }
    let ctx = state.egui_ctx.clone();
    if ctx.wants_pointer_input() {
        return;
    }
    let (pressed, down, released, pos) = ctx.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.pointer.interact_pos(),
        )
    });
    let pressure = if state.stylus_pressure_active {
        state.stylus_pressure
    } else {
        1.0
    };

    if pressed {
        let mut stroke = GpStroke::new([0.96, 0.78, 0.25, 1.0]);
        stroke.line_width = 3.0;
        stroke.space_type = GpSpaceType::Screen;
        if let Some(p) = pos {
            stroke.add_point([p.x, p.y, 0.0], pressure, 1.0);
        }
        state.gp_active_stroke = Some(stroke);
    } else if down {
        if let (Some(stroke), Some(p)) = (state.gp_active_stroke.as_mut(), pos) {
            let append = stroke.points.last().is_none_or(|last| {
                let dx = p.x - last.position[0];
                let dy = p.y - last.position[1];
                dx * dx + dy * dy >= 9.0
            });
            if append {
                stroke.add_point([p.x, p.y, 0.0], pressure, 1.0);
            }
        }
    } else if released {
        if let Some(stroke) = state.gp_active_stroke.take() {
            if stroke.is_valid() {
                if state.gp_registry.objects.is_empty() {
                    state.gp_registry.add(graph_engine::GpObject::new("GP Sketch"));
                }
                let active_idx = state.gp_registry.active.unwrap_or(0);
                if let Some(obj) = state.gp_registry.objects.get_mut(active_idx) {
                    let li = obj.active_layer;
                    if let Some(layer) = obj.layers.get_mut(li) {
                        if !layer.locked {
                            let frame_no = state.animation.current_frame.round() as i32;
                            let frame_idx = layer.add_keyframe(frame_no);
                            if let Some(frame) = layer.frames.get_mut(frame_idx) {
                                frame.add_stroke(stroke);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders Grease Pencil strokes/onion-skin frames and active `OverlaySettings` guides.
pub fn render(state: &AppState) {
    let has_gp = !state.gp_registry.objects.is_empty() || state.gp_active_stroke.is_some();
    let has_normals = state.overlay_settings.show_normals;
    let has_bone_names = state.overlay_settings.show_bone_names;
    if !has_gp && !has_normals && !has_bone_names {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let width = state.surface_config.width.max(1) as f32;
    let height = state.surface_config.height.max(1) as f32;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("gp_and_diagnostics_overlay"),
    ));

    if has_gp {
        let cur_frame = state.animation.current_frame.round() as i32;
        for obj in &state.gp_registry.objects {
            for (layer_idx, layer) in obj.layers.iter().enumerate() {
                if layer.hide {
                    continue;
                }
                // Onion-skin ghost frames behind active frame
                for (ghost_frame_no, alpha, is_after) in obj.onion_frames(layer_idx, cur_frame) {
                    if let Some(frame) = layer.frames.iter().find(|f| f.frame_number == ghost_frame_no) {
                        let tint = if is_after {
                            egui::Color32::from_rgba_unmultiplied(80, 210, 120, (alpha * 110.0) as u8)
                        } else {
                            egui::Color32::from_rgba_unmultiplied(230, 100, 90, (alpha * 110.0) as u8)
                        };
                        for stroke in &frame.strokes {
                            draw_stroke(state, &painter, stroke, width, height, Some(tint), 1.0);
                        }
                    }
                }
            }
            // Active frame strokes on top
            for (layer, frame) in obj.visible_frames_at(cur_frame) {
                for stroke in &frame.strokes {
                    draw_stroke(state, &painter, stroke, width, height, None, layer.opacity);
                }
            }
        }
        if let Some(active_stroke) = &state.gp_active_stroke {
            draw_stroke(state, &painter, active_stroke, width, height, None, 1.0);
        }
    }

    if has_normals {
        draw_normals_overlay(state, &painter, width, height);
    }

    if has_bone_names {
        draw_bone_names_overlay(state, &painter, width, height);
    }
}

fn draw_stroke(
    state: &AppState,
    painter: &egui::Painter,
    stroke: &GpStroke,
    width: f32,
    height: f32,
    tint_override: Option<egui::Color32>,
    layer_opacity: f32,
) {
    if stroke.points.len() < 2 {
        return;
    }
    let mut screen_pts = Vec::with_capacity(stroke.points.len());
    for pt in &stroke.points {
        let p = match stroke.space_type {
            GpSpaceType::Screen => Some(egui::pos2(pt.position[0], pt.position[1])),
            GpSpaceType::World | GpSpaceType::Surface => state
                .camera
                .world_to_screen(Vec3::from_array(pt.position), width, height)
                .map(|sp| egui::pos2(sp.x, sp.y)),
        };
        if let Some(sp) = p {
            screen_pts.push((sp, pt.pressure.clamp(0.1, 1.0), pt.strength.clamp(0.0, 1.0)));
        }
    }
    if screen_pts.len() < 2 {
        return;
    }

    let base_col = stroke.line_color;
    let draw_seg = |a: (egui::Pos2, f32, f32), b: (egui::Pos2, f32, f32)| {
        let avg_p = 0.5 * (a.1 + b.1);
        let avg_s = 0.5 * (a.2 + b.2) * layer_opacity;
        let col = tint_override.unwrap_or_else(|| {
            egui::Color32::from_rgba_unmultiplied(
                (base_col[0] * 255.0) as u8,
                (base_col[1] * 255.0) as u8,
                (base_col[2] * 255.0) as u8,
                (base_col[3] * avg_s * 255.0) as u8,
            )
        });
        painter.line_segment(
            [a.0, b.0],
            egui::Stroke::new((stroke.line_width * avg_p).max(1.0), col),
        );
    };

    for pair in screen_pts.windows(2) {
        draw_seg(pair[0], pair[1]);
    }
    if stroke.cyclic {
        draw_seg(screen_pts[screen_pts.len() - 1], screen_pts[0]);
    }
}

fn draw_normals_overlay(state: &AppState, painter: &egui::Painter, width: f32, height: f32) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return;
    };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return;
    };
    let ov = &state.overlay_settings;
    let len = ov.normals_length.max(0.01);
    let col = egui::Color32::from_rgba_unmultiplied(
        (ov.normals_color[0] * 255.0) as u8,
        (ov.normals_color[1] * 255.0) as u8,
        (ov.normals_color[2] * 255.0) as u8,
        (ov.normals_color[3] * 255.0) as u8,
    );
    let stroke = egui::Stroke::new(1.0_f32, col);
    let wm = node.world_matrix;

    if matches!(ov.normals_mode, NormalsDisplayMode::Vertex | NormalsDisplayMode::Both) {
        for v in base_mesh.vertices.values().take(400) {
            let p0 = wm.transform_point3(v.position);
            let n = wm.transform_vector3(v.normal).normalize_or_zero();
            let p1 = p0 + n * len;
            if let (Some(s0), Some(s1)) = (
                state.camera.world_to_screen(p0, width, height),
                state.camera.world_to_screen(p1, width, height),
            ) {
                painter.line_segment([egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)], stroke);
            }
        }
    }

    if matches!(ov.normals_mode, NormalsDisplayMode::Face | NormalsDisplayMode::Both) {
        for (fk, f) in base_mesh.faces.iter().take(400) {
            let verts = base_mesh.face_vertices(fk);
            if verts.is_empty() {
                continue;
            }
            let center: Vec3 = verts
                .iter()
                .filter_map(|&vk| base_mesh.vertices.get(vk).map(|v| v.position))
                .fold(Vec3::ZERO, |acc, p| acc + p)
                / verts.len() as f32;
            let p0 = wm.transform_point3(center);
            let n = wm.transform_vector3(f.normal).normalize_or_zero();
            let p1 = p0 + n * len;
            if let (Some(s0), Some(s1)) = (
                state.camera.world_to_screen(p0, width, height),
                state.camera.world_to_screen(p1, width, height),
            ) {
                painter.line_segment([egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)], stroke);
            }
        }
    }
}

fn draw_bone_names_overlay(state: &AppState, painter: &egui::Painter, width: f32, height: f32) {
    let font = egui::FontId::proportional(11.0);
    for (_, node) in &state.scene.nodes {
        if !node.visible || !matches!(node.data, NodeData::Joint { .. }) {
            continue;
        }
        let world_pos = node.world_matrix.transform_point3(Vec3::ZERO);
        if let Some(sp) = state.camera.world_to_screen(world_pos, width, height) {
            painter.text(
                egui::pos2(sp.x + 6.0, sp.y - 6.0),
                egui::Align2::LEFT_BOTTOM,
                &node.name,
                font.clone(),
                egui::Color32::from_rgb(240, 220, 140),
            );
        }
    }
}
