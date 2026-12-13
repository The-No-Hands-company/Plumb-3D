use core_math::Vec3;
use graph_engine::InterpolationMode;

use crate::state::AppState;


pub(super) fn draw_fcurve_editor(state: &mut AppState, ui: &mut egui::Ui) {
            // Channel filters row:
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Channels:").strong());
                ui.checkbox(
                    &mut state.fcurve_show_tx,
                    egui::RichText::new("Loc X").color(egui::Color32::from_rgb(255, 80, 80)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_ty,
                    egui::RichText::new("Loc Y").color(egui::Color32::from_rgb(80, 255, 80)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_tz,
                    egui::RichText::new("Loc Z").color(egui::Color32::from_rgb(80, 160, 255)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_sx,
                    egui::RichText::new("Scale X").color(egui::Color32::from_rgb(255, 180, 60)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_sy,
                    egui::RichText::new("Scale Y").color(egui::Color32::from_rgb(180, 255, 60)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_sz,
                    egui::RichText::new("Scale Z").color(egui::Color32::from_rgb(60, 240, 220)),
                );
                ui.checkbox(
                    &mut state.fcurve_show_rot,
                    egui::RichText::new("Rot").color(egui::Color32::from_rgb(220, 120, 255)),
                );
                ui.separator();
                ui.label("Range:");
                ui.add(
                    egui::DragValue::new(&mut state.fcurve_val_min)
                        .speed(0.2)
                        .prefix("Min: "),
                );
                ui.add(
                    egui::DragValue::new(&mut state.fcurve_val_max)
                        .speed(0.2)
                        .prefix("Max: "),
                );
                if ui
                    .small_button("Auto-Fit")
                    .on_hover_text("Auto-fit vertical value range to keyframes")
                    .clicked()
                {
                    if let Some(sel_id) = state.selected_node {
                        if let Some(track) = state.animation.tracks.get(&sel_id) {
                            let mut min_v = f32::INFINITY;
                            let mut max_v = f32::NEG_INFINITY;
                            for k in &track.translation.keyframes {
                                min_v = min_v.min(k.value.x).min(k.value.y).min(k.value.z);
                                max_v = max_v.max(k.value.x).max(k.value.y).max(k.value.z);
                            }
                            for k in &track.scale.keyframes {
                                min_v = min_v.min(k.value.x).min(k.value.y).min(k.value.z);
                                max_v = max_v.max(k.value.x).max(k.value.y).max(k.value.z);
                            }
                            if min_v.is_finite() && max_v.is_finite() {
                                let pad = ((max_v - min_v) * 0.2).max(1.0);
                                state.fcurve_val_min = min_v - pad;
                                state.fcurve_val_max = max_v + pad;
                            }
                        }
                    }
                }
            });

            let (resp, painter) = ui.allocate_painter(
                egui::Vec2::new(ui.available_width(), 130.0),
                egui::Sense::click_and_drag(),
            );
            let rect = resp.rect;
            painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(22, 24, 28));
            painter.rect_stroke(
                rect,
                4.0,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 60, 70)),
            );

            let anim_start_f = state.animation.start_frame;
            let anim_end_f = state.animation.end_frame;
            let anim_cur_f = state.animation.current_frame;
            let val_min = state.fcurve_val_min;
            let val_max = state.fcurve_val_max;
            let total_f = (anim_end_f - anim_start_f).max(1.0_f32);
            let val_span = (val_max - val_min).max(0.1_f32);

            let frame_to_x = move |f: f32| -> f32 {
                rect.left() + ((f - anim_start_f) / total_f).clamp(0.0_f32, 1.0_f32) * rect.width()
            };
            let val_to_y = move |v: f32| -> f32 {
                rect.bottom() - ((v - val_min) / val_span).clamp(0.0_f32, 1.0_f32) * rect.height()
            };

            // Draw horizontal zero line
            if (val_min..=val_max).contains(&0.0) {
                let y0 = val_to_y(0.0);
                painter.line_segment(
                    [egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y0)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 95, 110)),
                );
            }

            // Draw vertical frame divisions (every 10 frames)
            let mut step = 10.0;
            if total_f > 150.0 {
                step = 25.0;
            }
            let first_grid = (anim_start_f / step).ceil() * step;
            let mut gf = first_grid;
            while gf <= anim_end_f {
                let gx = frame_to_x(gf);
                painter.line_segment(
                    [egui::pos2(gx, rect.top()), egui::pos2(gx, rect.bottom())],
                    egui::Stroke::new(0.5_f32, egui::Color32::from_rgb(45, 50, 60)),
                );
                painter.text(
                    egui::pos2(gx + 2.0, rect.bottom() - 12.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{:.0}", gf),
                    egui::FontId::monospace(9.0),
                    egui::Color32::from_rgb(110, 115, 130),
                );
                gf += step;
            }

            // Handle click / drag scrub on graph
            let mut scrubbed_f = None;
            if resp.dragged() || resp.clicked() {
                if let Some(mpos) = resp.interact_pointer_pos() {
                    let norm = ((mpos.x - rect.left()) / rect.width()).clamp(0.0_f32, 1.0_f32);
                    scrubbed_f = Some((anim_start_f + norm * total_f).round());
                }
            }

            // Plot curves for selected node
            if let Some(sel_id) = state.selected_node {
                if let Some(track) = state.animation.tracks.get(&sel_id) {
                    let samples = 80;
                    let plot_channel =
                        |keyframes: &[graph_engine::Keyframe<Vec3>],
                         get_val: fn(Vec3) -> f32,
                         color: egui::Color32| {
                            if keyframes.is_empty() {
                                return;
                            }
                            let anim_track = graph_engine::AnimationTrack {
                                keyframes: keyframes.to_vec(),
                            };
                            let mut prev_pt: Option<egui::Pos2> = None;
                            for s in 0..=samples {
                                let f = anim_start_f + (s as f32 / samples as f32) * total_f;
                                if let Some(val3) = anim_track.evaluate(f) {
                                    let y_val = get_val(val3);
                                    let pt = egui::pos2(frame_to_x(f), val_to_y(y_val));
                                    if let Some(p0) = prev_pt {
                                        painter.line_segment(
                                            [p0, pt],
                                            egui::Stroke::new(1.8_f32, color),
                                        );
                                    }
                                    prev_pt = Some(pt);
                                }
                            }
                            // Draw keyframe diamonds
                            for k in keyframes {
                                let k_val = get_val(k.value);
                                let pt = egui::pos2(frame_to_x(k.frame), val_to_y(k_val));
                                painter.circle_filled(pt, 3.5, color);
                                painter.circle_stroke(
                                    pt,
                                    3.5,
                                    egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                                );
                            }
                        };

                    if state.fcurve_show_tx {
                        plot_channel(
                            &track.translation.keyframes,
                            |v| v.x,
                            egui::Color32::from_rgb(255, 80, 80),
                        );
                    }
                    if state.fcurve_show_ty {
                        plot_channel(
                            &track.translation.keyframes,
                            |v| v.y,
                            egui::Color32::from_rgb(80, 255, 80),
                        );
                    }
                    if state.fcurve_show_tz {
                        plot_channel(
                            &track.translation.keyframes,
                            |v| v.z,
                            egui::Color32::from_rgb(80, 160, 255),
                        );
                    }
                    if state.fcurve_show_sx {
                        plot_channel(
                            &track.scale.keyframes,
                            |v| v.x,
                            egui::Color32::from_rgb(255, 180, 60),
                        );
                    }
                    if state.fcurve_show_sy {
                        plot_channel(
                            &track.scale.keyframes,
                            |v| v.y,
                            egui::Color32::from_rgb(180, 255, 60),
                        );
                    }
                    if state.fcurve_show_sz {
                        plot_channel(
                            &track.scale.keyframes,
                            |v| v.z,
                            egui::Color32::from_rgb(60, 240, 220),
                        );
                    }
                    if state.fcurve_show_rot {
                        let keyframes = &track.rotation.keyframes;
                        if !keyframes.is_empty() {
                            let anim_track = graph_engine::AnimationTrack {
                                keyframes: keyframes.to_vec(),
                            };
                            let mut prev_pt: Option<egui::Pos2> = None;
                            let rot_color = egui::Color32::from_rgb(220, 120, 255);
                            for s in 0..=samples {
                                let f = anim_start_f + (s as f32 / samples as f32) * total_f;
                                if let Some(rot) = anim_track.evaluate(f) {
                                    let angle_deg = rot.to_axis_angle().1.to_degrees();
                                    let pt = egui::pos2(frame_to_x(f), val_to_y(angle_deg * 0.1));
                                    if let Some(p0) = prev_pt {
                                        painter.line_segment(
                                            [p0, pt],
                                            egui::Stroke::new(1.8_f32, rot_color),
                                        );
                                    }
                                    prev_pt = Some(pt);
                                }
                            }
                            for k in keyframes {
                                let angle_deg = k.value.to_axis_angle().1.to_degrees();
                                let pt = egui::pos2(frame_to_x(k.frame), val_to_y(angle_deg * 0.1));
                                painter.circle_filled(pt, 3.5, rot_color);
                                painter.circle_stroke(
                                    pt,
                                    3.5,
                                    egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                                );
                            }
                        }
                    }
                }
            }

            // Current playhead vertical line
            let cur_x = frame_to_x(anim_cur_f);
            painter.line_segment(
                [
                    egui::pos2(cur_x, rect.top()),
                    egui::pos2(cur_x, rect.bottom()),
                ],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 175, 0)),
            );

            if let Some(f) = scrubbed_f {
                state.animation.scrub_to_frame(f, &mut state.scene);
            }
}

pub(super) fn interp_label(mode: InterpolationMode) -> &'static str {
    match mode {
        InterpolationMode::Linear => "Linear",
        InterpolationMode::Cubic => "Cubic",
        InterpolationMode::Step => "Step (Constant)",
        InterpolationMode::EaseIn => "Ease In",
        InterpolationMode::EaseOut => "Ease Out",
        InterpolationMode::EaseInOut => "Ease In/Out",
        InterpolationMode::Bounce => "Bounce",
    }
}

pub(super) const ALL_INTERP_MODES: [InterpolationMode; 7] = [
    InterpolationMode::Linear,
    InterpolationMode::Cubic,
    InterpolationMode::Step,
    InterpolationMode::EaseIn,
    InterpolationMode::EaseOut,
    InterpolationMode::EaseInOut,
    InterpolationMode::Bounce,
];
