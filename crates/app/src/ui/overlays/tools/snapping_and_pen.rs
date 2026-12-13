
use crate::state::AppState;


pub(super) fn render_snapping_and_pen(state: &mut AppState) {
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
    super::super::tool_strip::render_tool_strip(state);
}
