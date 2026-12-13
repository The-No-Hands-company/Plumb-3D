//! Interactive 2D UV Paint Canvas with wireframe overlay and direct alpha-stamp painting.

use app::state::AppState;
use graph_engine::NodeData;

use crate::brush_alphas::stamp_brush_2d_with_custom;
use crate::material_brush::stamp_material_dab_2d;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::tile_history::TileTarget;

/// Draws the toggleable 2D UV Paint Canvas floating window.
pub(super) fn draw_uv_canvas_window(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let show = with_session(|s| s.show_uv_canvas);
    if !show {
        return;
    }

    let active_channel = state.texture_paint_brush.channel;
    let brush_color = [
        (state.texture_paint_brush.color[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (state.texture_paint_brush.color[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (state.texture_paint_brush.color[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ];
    let brush_radius_uv = (state.texture_paint_brush.radius * 0.08).clamp(0.005, 0.25);
    let brush_strength = state.texture_paint_brush.strength;
    let brush_blend = state.texture_paint_brush.blend_mode;

    // Gather UV wireframe segments from active mesh
    let uv_edges: Vec<([f32; 2], [f32; 2])> = state
        .selected_node
        .and_then(|id| state.scene.nodes.get(id))
        .and_then(|node| {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                let mut edges = Vec::with_capacity(base_mesh.half_edges.len() / 2);
                for he in base_mesh.half_edges.values() {
                    let Some(next) = base_mesh.half_edges.get(he.next) else {
                        continue;
                    };
                    let uv0 = he.loop_uv.or_else(|| {
                        base_mesh
                            .vertices
                            .get(he.origin)
                            .map(|v| core_math::vec2(v.uv.x, v.uv.y))
                    });
                    let uv1 = next.loop_uv.or_else(|| {
                        base_mesh
                            .vertices
                            .get(next.origin)
                            .map(|v| core_math::vec2(v.uv.x, v.uv.y))
                    });
                    if let (Some(a), Some(b)) = (uv0, uv1) {
                        edges.push((
                            [a.x.rem_euclid(1.0), a.y.rem_euclid(1.0)],
                            [b.x.rem_euclid(1.0), b.y.rem_euclid(1.0)],
                        ));
                    }
                }
                Some(edges)
            } else {
                None
            }
        })
        .unwrap_or_default();

    let mut open = show;
    let mut painted_changed = false;

    egui::Window::new("2D UV Paint Canvas")
        .open(&mut open)
        .default_size([380.0, 420.0])
        .resizable(true)
        .show(&ctx, |ui| {
            with_session(|session| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut session.show_uv_wireframe, "UV Wireframe");
                    if ui.small_button("Fill").clicked() {
                        session.history.record(&session.stack);
                        let editing_mask = session.editing_mask;
                        if let Some(layer) = session.stack.active_layer_mut() {
                            let target = if editing_mask {
                                layer.mask.as_mut()
                            } else {
                                Some(layer.channel_mut(active_channel))
                            };
                            if let Some(canvas) = target {
                                canvas.clear(brush_color);
                                session.stack.mark_dirty();
                                painted_changed = true;
                            }
                        }
                    }
                    if ui.small_button("Clear").clicked() {
                        session.history.record(&session.stack);
                        let editing_mask = session.editing_mask;
                        if let Some(layer) = session.stack.active_layer_mut() {
                            let target = if editing_mask {
                                layer.mask.as_mut()
                            } else {
                                Some(layer.channel_mut(active_channel))
                            };
                            if let Some(canvas) = target {
                                canvas.clear([0, 0, 0, 0]);
                                session.stack.mark_dirty();
                                painted_changed = true;
                            }
                        }
                    }
                    ui.label(
                        egui::RichText::new(format!("Stamp: {}", session.active_stamp.label()))
                            .small(),
                    );
                });

                let side = ui.available_width().min(ui.available_height() - 10.0).max(200.0);
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click_and_drag());

                if let Some(tex) = &session.preview_texture {
                    ui.painter().image(
                        tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                } else {
                    ui.painter()
                        .rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(28, 30, 36));
                }

                // Draw crisp UV wireframe overlay
                if session.show_uv_wireframe {
                    let stroke = egui::Stroke::new(
                        0.8_f32,
                        egui::Color32::from_rgba_unmultiplied(255, 220, 140, 120),
                    );
                    for (a, b) in &uv_edges {
                        let p0 = egui::pos2(rect.left() + a[0] * rect.width(), rect.top() + a[1] * rect.height());
                        let p1 = egui::pos2(rect.left() + b[0] * rect.width(), rect.top() + b[1] * rect.height());
                        ui.painter().line_segment([p0, p1], stroke);
                    }
                }

                ui.painter().rect_stroke(
                    rect,
                    egui::Rounding::ZERO,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(70, 78, 96)),
                );

                // Direct 2D stamping on drag/click with lazy-mouse stabilizer & sparse tile undo
                if (resp.dragged() || resp.clicked()) && rect.width() > 1.0 && rect.height() > 1.0 {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let raw_u = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let raw_v = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                        if resp.drag_started() || resp.clicked() {
                            session.stabilizer.reset();
                        }
                        if let Some([u, v]) = session.stabilizer.update([raw_u, raw_v]) {
                            // Draw stabilizer leash when active
                            if session.stabilizer.enabled {
                                let p_anchor = egui::pos2(
                                    rect.left() + u * rect.width(),
                                    rect.top() + v * rect.height(),
                                );
                                ui.painter().line_segment(
                                    [p_anchor, pos],
                                    egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 190, 90)),
                                );
                            }
                            let editing_mask = session.editing_mask;
                            let layer_idx = session.stack.active_index;
                            let stamp = session.active_stamp;
                            let custom_alpha = session.custom_alpha.clone();
                            let mat_brush = session.active_material_brush;
                            let target_kind = if editing_mask {
                                TileTarget::Mask
                            } else {
                                match active_channel {
                                    geo_kernel::PaintChannel::Albedo => TileTarget::Albedo,
                                    geo_kernel::PaintChannel::Roughness => TileTarget::Roughness,
                                    geo_kernel::PaintChannel::Metallic => TileTarget::Metallic,
                                    geo_kernel::PaintChannel::Height => TileTarget::Height,
                                }
                            };
                            let before_snap = session.stack.active_layer_mut().and_then(|l| {
                                if editing_mask {
                                    l.mask.clone()
                                } else {
                                    Some(l.channel(active_channel).clone())
                                }
                            });

                            if let Some(layer) = session.stack.active_layer_mut() {
                                if !editing_mask {
                                    if let Some(preset) = mat_brush {
                                        let (albedo, rough, metal, height) = preset.channels();
                                        stamp_material_dab_2d(
                                            layer,
                                            u,
                                            v,
                                            brush_radius_uv,
                                            brush_strength,
                                            albedo,
                                            rough,
                                            metal,
                                            height,
                                            brush_blend,
                                            stamp,
                                            custom_alpha.as_ref(),
                                        );
                                        session.stack.mark_dirty();
                                        painted_changed = true;
                                    } else {
                                        let canvas = layer.channel_mut(active_channel);
                                        stamp_brush_2d_with_custom(
                                            canvas,
                                            u,
                                            v,
                                            brush_radius_uv,
                                            brush_strength,
                                            brush_color,
                                            brush_blend,
                                            stamp,
                                            custom_alpha.as_ref(),
                                        );
                                        session.stack.mark_dirty();
                                        painted_changed = true;
                                    }
                                } else if let Some(canvas) = layer.mask.as_mut() {
                                    stamp_brush_2d_with_custom(
                                        canvas,
                                        u,
                                        v,
                                        brush_radius_uv,
                                        brush_strength,
                                        brush_color,
                                        brush_blend,
                                        stamp,
                                        custom_alpha.as_ref(),
                                    );
                                    session.stack.mark_dirty();
                                    painted_changed = true;
                                }
                            }

                            if painted_changed {
                                if let Some(ref before) = before_snap {
                                    if let Some(after) = session.stack.layers.get(layer_idx).and_then(|l| {
                                        if editing_mask {
                                            l.mask.as_ref()
                                        } else {
                                            Some(l.channel(active_channel))
                                        }
                                    }) {
                                        session.tile_history.record_diff(
                                            layer_idx,
                                            target_kind,
                                            before,
                                            after,
                                        );
                                    }
                                }
                            }
                        } else if let Some([au, av]) = session.stabilizer.anchor() {
                            let p_anchor = egui::pos2(
                                rect.left() + au * rect.width(),
                                rect.top() + av * rect.height(),
                            );
                            ui.painter().line_segment(
                                [p_anchor, pos],
                                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 190, 90)),
                            );
                        }
                    }
                } else if resp.drag_stopped() {
                    session.stabilizer.reset();
                }
            });
        });

    with_session(|session| {
        session.show_uv_canvas = open;
        if painted_changed {
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, active_channel);
            sync_full_pbr_to_viewport(state, session);
        }
    });
}
