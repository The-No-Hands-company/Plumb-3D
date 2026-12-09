use core_math::Vec3;
use geo_kernel::Mesh;

use crate::state::AppState;
use crate::types::*;

fn draw_3d_tangent_ring(
    painter: &egui::Painter,
    camera: &render_viewport::ViewportCamera,
    center: Vec3,
    normal: Vec3,
    radius: f32,
    width: f32,
    height: f32,
    stroke: egui::Stroke,
) {
    let n = if normal.length_squared() > 1e-4 {
        normal.normalize()
    } else {
        (camera.eye_position() - center).normalize_or_zero()
    };
    let ref_up = if n.y.abs() > 0.96 { Vec3::Z } else { Vec3::Y };
    let t = n.cross(ref_up).normalize_or_zero();
    let b = n.cross(t).normalize_or_zero();
    let lifted = center + n * (radius * 0.015).max(0.002);

    const SEGS: usize = 32;
    let mut pts = Vec::with_capacity(SEGS + 1);
    for i in 0..=SEGS {
        let th = (i as f32 / SEGS as f32) * std::f32::consts::TAU;
        let p = lifted + (t * th.cos() + b * th.sin()) * radius;
        if let Some(sp) = camera.world_to_screen(p, width, height) {
            pts.push(egui::pos2(sp.x, sp.y));
        }
    }
    if pts.len() >= 2 {
        painter.add(egui::Shape::line(pts, stroke));
    }
}

pub fn render(state: &mut AppState) {
    // 1. Render Weight / Vertex / Texture Paint / Sculpt Brush Circular Overlay
    if state.interaction_mode == InteractionMode::WeightPaint
        || state.interaction_mode == InteractionMode::VertexPaint
        || state.interaction_mode == InteractionMode::TexturePaint
        || state.interaction_mode == InteractionMode::Sculpt
    {
        if let Some((hit_pos, hit_normal)) = state.last_sculpt_hit {
            let width = state.surface_config.width as f32;
            let height = state.surface_config.height as f32;
            let radius = match state.interaction_mode {
                InteractionMode::WeightPaint => state.weight_brush_radius,
                InteractionMode::VertexPaint => state.vertex_paint_radius,
                InteractionMode::TexturePaint => state.texture_paint_brush.radius,
                InteractionMode::Sculpt => state.sculpt_settings.radius,
                _ => 0.5,
            };
            let stroke_color = match state.interaction_mode {
                InteractionMode::Sculpt => {
                    if state.sculpt_settings.invert {
                        egui::Color32::from_rgb(255, 95, 75)
                    } else {
                        match state.sculpt_settings.brush {
                            geo_kernel::SculptBrush::Smooth
                            | geo_kernel::SculptBrush::SlideRelax
                            | geo_kernel::SculptBrush::Fairing => {
                                egui::Color32::from_rgb(80, 200, 255)
                            }
                            geo_kernel::SculptBrush::Mask
                            | geo_kernel::SculptBrush::GradientMask
                            | geo_kernel::SculptBrush::FloodFillMask => {
                                egui::Color32::from_rgb(230, 75, 75)
                            }
                            geo_kernel::SculptBrush::Flatten
                            | geo_kernel::SculptBrush::Scrape
                            | geo_kernel::SculptBrush::MultiPlaneScrape
                            | geo_kernel::SculptBrush::Fill
                            | geo_kernel::SculptBrush::TrimDynamic
                            | geo_kernel::SculptBrush::TrimFlat
                            | geo_kernel::SculptBrush::Polish
                            | geo_kernel::SculptBrush::Chisel
                            | geo_kernel::SculptBrush::Terrace => {
                                egui::Color32::from_rgb(110, 190, 250)
                            }
                            _ => egui::Color32::from_rgb(226, 179, 87),
                        }
                    }
                }
                InteractionMode::WeightPaint => {
                    if state.weight_paint_tool == crate::types::WeightPaintTool::NormalizeBrush {
                        egui::Color32::from_rgb(0, 220, 255)
                    } else {
                        let c = Mesh::weight_to_heatmap_rgb(state.weight_brush_target);
                        egui::Color32::from_rgba_premultiplied(
                            (c[0] * 255.0) as u8,
                            (c[1] * 255.0) as u8,
                            (c[2] * 255.0) as u8,
                            255,
                        )
                    }
                }
                InteractionMode::VertexPaint => egui::Color32::from_rgba_premultiplied(
                    (state.vertex_paint_color[0] * 255.0) as u8,
                    (state.vertex_paint_color[1] * 255.0) as u8,
                    (state.vertex_paint_color[2] * 255.0) as u8,
                    (state.vertex_paint_color[3] * 255.0) as u8,
                ),
                InteractionMode::TexturePaint => egui::Color32::from_rgba_premultiplied(
                    (state.texture_paint_brush.color[0] * 255.0) as u8,
                    (state.texture_paint_brush.color[1] * 255.0) as u8,
                    (state.texture_paint_brush.color[2] * 255.0) as u8,
                    255,
                ),
                _ => egui::Color32::WHITE,
            };

            if let Some(center_screen) = state.camera.world_to_screen(hit_pos, width, height) {
                let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("brush_overlay"),
                ));

                // Surface-conforming 3D outer brush ring + inner strength/falloff ring
                draw_3d_tangent_ring(
                    &painter,
                    &state.camera,
                    hit_pos,
                    hit_normal,
                    radius,
                    width,
                    height,
                    egui::Stroke::new(1.75_f32, stroke_color),
                );
                if state.interaction_mode == InteractionMode::Sculpt {
                    let falloff_scale = match state.sculpt_settings.falloff {
                        geo_kernel::BrushFalloff::Constant => 0.94,
                        geo_kernel::BrushFalloff::Spherical => 0.86,
                        geo_kernel::BrushFalloff::Smooth | geo_kernel::BrushFalloff::Linear => 0.50,
                        geo_kernel::BrushFalloff::Gaussian => 0.39,
                        geo_kernel::BrushFalloff::Root => 0.25,
                        geo_kernel::BrushFalloff::Sharp => 0.21,
                    };
                    let str_t = (0.35 + 0.65 * state.sculpt_settings.strength).clamp(0.25, 1.0);
                    let inner_r = radius * (falloff_scale * str_t).clamp(0.10, 0.95);
                    let inner_col = stroke_color.gamma_multiply(0.55);
                    draw_3d_tangent_ring(
                        &painter,
                        &state.camera,
                        hit_pos,
                        hit_normal,
                        inner_r,
                        width,
                        height,
                        egui::Stroke::new(1.0_f32, inner_col),
                    );
                    painter.circle_filled(
                        egui::pos2(center_screen.x, center_screen.y),
                        2.5,
                        stroke_color,
                    );

                    // Mirror & Radial symmetry ghost cursor rings
                    let sym_col = stroke_color.gamma_multiply(0.45);
                    let sym_stroke = egui::Stroke::new(1.1_f32, sym_col);
                    for (enabled, sign_v) in [
                        (state.sculpt_symmetry_x, Vec3::new(-1.0, 1.0, 1.0)),
                        (state.sculpt_symmetry_y, Vec3::new(1.0, -1.0, 1.0)),
                        (state.sculpt_symmetry_z, Vec3::new(1.0, 1.0, -1.0)),
                    ] {
                        if enabled {
                            draw_3d_tangent_ring(
                                &painter, &state.camera, hit_pos * sign_v, hit_normal * sign_v,
                                radius, width, height, sym_stroke,
                            );
                        }
                    }
                    if state.radial_symmetry.enabled && state.radial_symmetry.count > 1 {
                        for (rp, rn) in state.radial_symmetry.transform_hit(hit_pos, hit_normal).into_iter().skip(1) {
                            draw_3d_tangent_ring(
                                &painter, &state.camera, rp, rn, radius, width, height, sym_stroke,
                            );
                        }
                    }
                }

                // LazyMouse Trailing Leash Cord & Stabilizer Anchor
                if state.interaction_mode == InteractionMode::Sculpt
                    && state.sculpt_lazy_mouse.enabled
                {
                    if let Some(anchor_pos) = state.sculpt_lazy_mouse.current_pos {
                        if let Some(anchor_screen) =
                            state.camera.world_to_screen(anchor_pos, width, height)
                        {
                            let anchor_p = egui::pos2(anchor_screen.x, anchor_screen.y);
                            let cursor_p = egui::pos2(center_screen.x, center_screen.y);

                            // Elastic drag leash cord
                            painter.line_segment(
                                [anchor_p, cursor_p],
                                egui::Stroke::new(
                                    2.0_f32,
                                    egui::Color32::from_rgb(255, 120, 50),
                                ),
                            );

                            // Stabilizer tip anchor bead
                            painter.circle_filled(
                                anchor_p,
                                4.0,
                                egui::Color32::from_rgb(255, 120, 50),
                            );
                            painter.circle_stroke(
                                anchor_p,
                                8.0,
                                egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
                            );
                        }
                    }
                }
            }
        }
    }

    // 3. Render 3D Measurement Overlay (Maya Distance / Blender Measure)
    if state.measure_mode || !state.measure_points.is_empty() {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("measurement_overlay"),
        ));

        for i in 0..state.measure_points.len() {
            let p_curr = state.measure_points[i];
            if let Some(s_curr) = state.camera.world_to_screen(p_curr, width, height) {
                painter.circle_filled(
                    egui::pos2(s_curr.x, s_curr.y),
                    5.0,
                    egui::Color32::from_rgb(255, 215, 0),
                );
                painter.circle_stroke(
                    egui::pos2(s_curr.x, s_curr.y),
                    5.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                );

                if i > 0 {
                    let p_prev = state.measure_points[i - 1];
                    if let Some(s_prev) = state.camera.world_to_screen(p_prev, width, height) {
                        let p0 = egui::pos2(s_prev.x, s_prev.y);
                        let p1 = egui::pos2(s_curr.x, s_curr.y);
                        painter.line_segment(
                            [p0, p1],
                            egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(255, 215, 0)),
                        );

                        let dist = (p_curr - p_prev).length();
                        let mid = egui::pos2((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
                        let label = format!("{:.3} m", dist);
                        painter.rect_filled(
                            egui::Rect::from_center_size(
                                mid,
                                egui::vec2(label.len() as f32 * 7.5 + 10.0, 18.0),
                            ),
                            3.0,
                            egui::Color32::from_black_alpha(190),
                        );
                        painter.text(
                            mid,
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(12.0),
                            egui::Color32::from_rgb(255, 255, 120),
                        );
                    }
                }

                if i >= 2 {
                    let p0 = state.measure_points[i - 2];
                    let p1 = state.measure_points[i - 1];
                    let p2 = state.measure_points[i];
                    let v10 = (p0 - p1).normalize_or_zero();
                    let v12 = (p2 - p1).normalize_or_zero();
                    let dot = v10.dot(v12).clamp(-1.0, 1.0);
                    let angle_deg = dot.acos() * 180.0 / std::f32::consts::PI;

                    if let Some(s1) = state.camera.world_to_screen(p1, width, height) {
                        let angle_pos = egui::pos2(s1.x, s1.y - 18.0);
                        let angle_label = format!("{:.1} deg", angle_deg);
                        painter.rect_filled(
                            egui::Rect::from_center_size(
                                angle_pos,
                                egui::vec2(angle_label.len() as f32 * 7.5 + 8.0, 16.0),
                            ),
                            3.0,
                            egui::Color32::from_rgba_premultiplied(20, 60, 120, 210),
                        );
                        painter.text(
                            angle_pos,
                            egui::Align2::CENTER_CENTER,
                            angle_label,
                            egui::FontId::proportional(11.0),
                            egui::Color32::from_rgb(120, 210, 255),
                        );
                    }
                }
            }
        }

        // Measurement Tool floating panel
        egui::Window::new("3D Measurement Tool (Ruler)")
            .default_pos(egui::pos2(width - 320.0, height - 260.0))
            .show(&state.egui_ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.measure_mode, "Measurement Active");
                    if ui.button("Clear Points").clicked() {
                        state.measure_points.clear();
                    }
                });
                ui.label("Click in viewport to place measurement anchors.");
                ui.separator();

                if state.measure_points.is_empty() {
                    ui.label(egui::RichText::new("No measurement points placed.").italics());
                } else {
                    ui.label(format!("Anchors placed: {}", state.measure_points.len()));
                    for i in 1..state.measure_points.len() {
                        let p0 = state.measure_points[i - 1];
                        let p1 = state.measure_points[i];
                        let d = (p1 - p0).length();
                        let dx = (p1.x - p0.x).abs();
                        let dy = (p1.y - p0.y).abs();
                        let dz = (p1.z - p0.z).abs();
                        ui.label(format!(
                            "P{} -> P{}: Dist: {:.3}m (dX: {:.2}, dY: {:.2}, dZ: {:.2})",
                            i - 1,
                            i,
                            d,
                            dx,
                            dy,
                            dz
                        ));
                    }
                }
            });
    }

    // 4. Render Precision CAD Snapping Glyph & HUD Pill Overlay
    if let Some((hit_pos, label)) = state.last_snap_hit {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("snap_overlay"),
        ));
        if let Some(s_pos) = state.camera.world_to_screen(hit_pos, width, height) {
            let center = egui::pos2(s_pos.x, s_pos.y);
            let (target_color, bg_glow) = match label {
                "Vertex" => (
                    egui::Color32::from_rgb(0, 240, 255),
                    egui::Color32::from_rgba_premultiplied(0, 180, 255, 40),
                ),
                "Edge Midpoint" => (
                    egui::Color32::from_rgb(50, 255, 120),
                    egui::Color32::from_rgba_premultiplied(50, 255, 120, 40),
                ),
                "Face Center" => (
                    egui::Color32::from_rgb(255, 200, 50),
                    egui::Color32::from_rgba_premultiplied(255, 200, 50, 40),
                ),
                "Perpendicular" => (
                    egui::Color32::from_rgb(255, 150, 40),
                    egui::Color32::from_rgba_premultiplied(255, 150, 40, 40),
                ),
                "Tangent" => (
                    egui::Color32::from_rgb(180, 100, 255),
                    egui::Color32::from_rgba_premultiplied(180, 100, 255, 40),
                ),
                "Object Center" => (
                    egui::Color32::from_rgb(255, 70, 120),
                    egui::Color32::from_rgba_premultiplied(255, 70, 120, 40),
                ),
                "Angle" => (
                    egui::Color32::from_rgb(255, 100, 220),
                    egui::Color32::from_rgba_premultiplied(255, 100, 220, 40),
                ),
                _ => (
                    egui::Color32::from_rgb(100, 160, 255),
                    egui::Color32::from_rgba_premultiplied(100, 160, 255, 40),
                ),
            };

            // Magnetic outer glow & ring
            painter.circle_filled(center, 12.0_f32, bg_glow);
            painter.circle_stroke(center, 10.0_f32, egui::Stroke::new(1.5_f32, target_color));
            painter.circle_filled(center, 2.5_f32, target_color);

            // Precision crosshairs
            painter.line_segment(
                [
                    egui::pos2(center.x - 16.0, center.y),
                    egui::pos2(center.x - 4.0, center.y),
                ],
                egui::Stroke::new(1.5_f32, target_color),
            );
            painter.line_segment(
                [
                    egui::pos2(center.x + 4.0, center.y),
                    egui::pos2(center.x + 16.0, center.y),
                ],
                egui::Stroke::new(1.5_f32, target_color),
            );
            painter.line_segment(
                [
                    egui::pos2(center.x, center.y - 16.0),
                    egui::pos2(center.x, center.y - 4.0),
                ],
                egui::Stroke::new(1.5_f32, target_color),
            );
            painter.line_segment(
                [
                    egui::pos2(center.x, center.y + 4.0),
                    egui::pos2(center.x, center.y + 16.0),
                ],
                egui::Stroke::new(1.5_f32, target_color),
            );

            // Snap guide line to current gizmo pivot
            if let Some(pivot) = state.get_gizmo_world_position() {
                if let Some(pivot_s) = state.camera.world_to_screen(pivot, width, height) {
                    painter.line_segment(
                        [egui::pos2(pivot_s.x, pivot_s.y), center],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(100)),
                    );
                }
            }

            let pill_text = if label == "Angle" {
                let snap_step = if state.ctrl_pressed && state.shift_pressed {
                    90.0
                } else if state.shift_pressed {
                    45.0
                } else if state.ctrl_pressed {
                    15.0
                } else {
                    state.angle_snap_degrees
                };
                format!("Angle Snapped ({:.0} deg step)", snap_step)
            } else {
                format!(
                    "Snapped to {} ({:.2}, {:.2}, {:.2})",
                    label, hit_pos.x, hit_pos.y, hit_pos.z
                )
            };
            let pill_pos = egui::pos2(center.x, center.y - 24.0);
            let pill_rect = egui::Rect::from_center_size(
                pill_pos,
                egui::vec2(pill_text.len() as f32 * 6.8 + 14.0, 20.0),
            );
            painter.rect_filled(pill_rect, 4.0, egui::Color32::from_black_alpha(225));
            painter.rect_stroke(pill_rect, 4.0, egui::Stroke::new(1.0_f32, target_color));
            painter.text(
                pill_pos,
                egui::Align2::CENTER_CENTER,
                pill_text,
                egui::FontId::proportional(11.5),
                target_color,
            );
        }
    }

    // 5d. Render Motion Paths Trajectory Overlay for Selected Node
    if state.show_motion_paths {
        if let Some(sel_id) = state.selected_node {
            if let Some(track) = state.animation.tracks.get(&sel_id) {
                let default_tf = state
                    .scene
                    .nodes
                    .get(sel_id)
                    .map(|n| n.local_transform)
                    .unwrap_or_default();
                let width = state.surface_config.width as f32;
                let height = state.surface_config.height as f32;
                let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("motion_path_overlay"),
                ));
                let start = state.animation.start_frame as i32;
                let end = state.animation.end_frame as i32;
                let mut prev: Option<egui::Pos2> = None;
                let stroke = egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(90, 210, 255));
                for f in (start..=end).step_by(2) {
                    let t = track.evaluate(f as f32, default_tf);
                    if let Some(s) = state.camera.world_to_screen(t.translation, width, height) {
                        let p = egui::pos2(s.x, s.y);
                        if let Some(p0) = prev {
                            painter.line_segment([p0, p], stroke);
                        }
                        painter.circle_filled(p, 2.5, egui::Color32::from_rgb(255, 220, 80));
                        prev = Some(p);
                    } else {
                        prev = None;
                    }
                }
            }
        }
    }

    // 5c. Render In-App 3D Grease Pencil Annotation Strokes & Palette
    if !state.grease_strokes.is_empty() || state.grease_annotate_active {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("grease_annotate_overlay"),
        ));
        for stroke in &state.grease_strokes {
            let col = egui::Color32::from_rgba_unmultiplied(
                stroke.color[0],
                stroke.color[1],
                stroke.color[2],
                stroke.color[3],
            );
            let mut prev: Option<egui::Pos2> = None;
            for &wp in &stroke.points {
                if let Some(s) = state.camera.world_to_screen(wp, width, height) {
                    let p = egui::pos2(s.x, s.y);
                    if let Some(p0) = prev {
                        painter.line_segment([p0, p], egui::Stroke::new(stroke.width, col));
                    }
                    prev = Some(p);
                } else {
                    prev = None;
                }
            }
        }
        if state.grease_annotate_active {
            egui::Window::new("Grease Pencil Annotations")
                .default_pos(egui::pos2(240.0, 74.0))
                .resizable(false)
                .show(&state.egui_ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgba_unmultiplied(&mut state.grease_color);
                        ui.add(
                            egui::Slider::new(&mut state.grease_width, 1.0..=10.0)
                                .text("Width"),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Undo Stroke").clicked() {
                            state.grease_strokes.pop();
                        }
                        if ui.button("Clear All").clicked() {
                            state.grease_strokes.clear();
                        }
                        if ui.button("Done").clicked() {
                            state.grease_annotate_active = false;
                        }
                    });
                });
        }
    }

    // 5b. Render Interactive Quad Draw Retopology Overlay
    if state.quad_draw_active && !state.quad_draw_points.is_empty() {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("quad_draw_overlay"),
        ));
        let q_color = egui::Color32::from_rgb(56, 224, 165);
        let mut pts_2d = Vec::with_capacity(state.quad_draw_points.len());
        for &wp in &state.quad_draw_points {
            if let Some(s) = state.camera.world_to_screen(wp, width, height) {
                let p = egui::pos2(s.x, s.y);
                pts_2d.push(p);
                painter.circle_filled(p, 5.0, q_color);
                painter.circle_stroke(p, 6.5, egui::Stroke::new(1.2_f32, egui::Color32::WHITE));
            }
        }
        for win in pts_2d.windows(2) {
            painter.line_segment([win[0], win[1]], egui::Stroke::new(1.8_f32, q_color));
        }
    }

    // 5. Render Interactive Curve Pen Tool Overlay
    if state.curve_pen_active {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("curve_pen_overlay"),
        ));

        let pen_color = egui::Color32::from_rgb(0, 220, 255);
        let handle_color = egui::Color32::from_rgb(255, 200, 60);

        let mut screen_pts: Vec<egui::Pos2> = Vec::new();
        for pt in &state.curve_pen_points {
            if let Some(s) = state.camera.world_to_screen(pt.position, width, height) {
                let p = egui::pos2(s.x, s.y);
                screen_pts.push(p);

                // Anchor point dot
                painter.circle_filled(p, 4.5, pen_color);
                painter.circle_stroke(p, 6.0, egui::Stroke::new(1.0_f32, egui::Color32::WHITE));

                // Tangent handles if smooth
                if pt.handle_out.length_squared() > 1e-4 {
                    if let Some(h_out) =
                        state
                            .camera
                            .world_to_screen(pt.position + pt.handle_out, width, height)
                    {
                        let hp = egui::pos2(h_out.x, h_out.y);
                        painter.line_segment([p, hp], egui::Stroke::new(1.0_f32, handle_color));
                        painter.circle_filled(hp, 3.0, handle_color);
                    }
                    if let Some(h_in) =
                        state
                            .camera
                            .world_to_screen(pt.position + pt.handle_in, width, height)
                    {
                        let hp = egui::pos2(h_in.x, h_in.y);
                        painter.line_segment([p, hp], egui::Stroke::new(1.0_f32, handle_color));
                        painter.circle_filled(hp, 3.0, handle_color);
                    }
                }
            }
        }

        // Connect placed anchor points with curve line segments
        for i in 1..screen_pts.len() {
            painter.line_segment(
                [screen_pts[i - 1], screen_pts[i]],
                egui::Stroke::new(2.0_f32, pen_color),
            );
        }

        // Rubber-band line from last point to mouse cursor
        if let Some((mx, my)) = state.last_mouse_pos {
            let mouse_pos = egui::pos2(mx as f32, my as f32);
            if let Some(&last_p) = screen_pts.last() {
                painter.line_segment(
                    [last_p, mouse_pos],
                    egui::Stroke::new(
                        1.5_f32,
                        egui::Color32::from_rgba_premultiplied(0, 220, 255, 160),
                    ),
                );
            }

            // If mouse is near start point, draw closing ring
            if screen_pts.len() >= 2 {
                let start_p = screen_pts[0];
                let dist = (mouse_pos - start_p).length();
                if dist < 24.0 {
                    painter.circle_stroke(
                        start_p,
                        12.0,
                        egui::Stroke::new(2.0_f32, egui::Color32::YELLOW),
                    );
                    painter.text(
                        egui::pos2(start_p.x, start_p.y - 18.0),
                        egui::Align2::CENTER_CENTER,
                        "Close Loop",
                        egui::FontId::proportional(11.0),
                        egui::Color32::YELLOW,
                    );
                }
            }
        }

        // Curve Pen HUD banner
        let hud_text = "Curve Pen: Click to place anchor | Drag for smooth tangent | C/Click Start to close | Enter to commit | Esc to cancel";
        let banner_rect = egui::Rect::from_center_size(
            egui::pos2(width * 0.5, 38.0),
            egui::vec2(hud_text.len() as f32 * 6.5 + 24.0, 26.0),
        );
        painter.rect_filled(banner_rect, 6.0, egui::Color32::from_black_alpha(220));
        painter.rect_stroke(banner_rect, 6.0, egui::Stroke::new(1.0_f32, pen_color));
        painter.text(
            banner_rect.center(),
            egui::Align2::CENTER_CENTER,
            hud_text,
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        );
    }

    // 6. Render Active Workplane Visual Indicator
    if state.workplane.is_active {
        let width = state.surface_config.width as f32;
        let height = state.surface_config.height as f32;
        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("workplane_overlay"),
        ));

        let o = state.workplane.origin;
        let u = o + state.workplane.tangent_u * 0.8;
        let v = o + state.workplane.tangent_v * 0.8;
        let n = o + state.workplane.normal * 0.8;

        if let (Some(so), Some(su), Some(sv), Some(sn)) = (
            state.camera.world_to_screen(o, width, height),
            state.camera.world_to_screen(u, width, height),
            state.camera.world_to_screen(v, width, height),
            state.camera.world_to_screen(n, width, height),
        ) {
            let po = egui::pos2(so.x, so.y);
            painter.line_segment(
                [po, egui::pos2(su.x, su.y)],
                egui::Stroke::new(2.0_f32, egui::Color32::RED),
            );
            painter.line_segment(
                [po, egui::pos2(sv.x, sv.y)],
                egui::Stroke::new(2.0_f32, egui::Color32::GREEN),
            );
            painter.line_segment(
                [po, egui::pos2(sn.x, sn.y)],
                egui::Stroke::new(2.0_f32, egui::Color32::BLUE),
            );

            painter.circle_filled(po, 3.5, egui::Color32::WHITE);
            let pill_pos = egui::pos2(po.x + 30.0, po.y);
            painter.text(
                pill_pos,
                egui::Align2::LEFT_CENTER,
                "CAD Workplane",
                egui::FontId::proportional(11.0),
                egui::Color32::from_rgb(0, 220, 255),
            );
        }
    }

    // 8. Left Vertical Viewport Tool Strip (Plasticity / Blender T-Shelf Style & Sculpt Palette)
    super::tool_strip::render_tool_strip(state);
}
