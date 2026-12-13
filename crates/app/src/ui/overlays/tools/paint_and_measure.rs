use core_math::Vec3;
use geo_kernel::Mesh;

use crate::state::AppState;
use crate::types::*;

use super::snapping_and_pen::render_snapping_and_pen;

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


    render_snapping_and_pen(state);
}
