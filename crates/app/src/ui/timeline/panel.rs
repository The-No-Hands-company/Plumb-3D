use graph_engine::Constraint;

use crate::state::AppState;
use crate::types::*;
use crate::ui::actions::UiActions;
use crate::ui::workspaces::WorkspaceTemplate;


use super::fcurve_editor::{draw_fcurve_editor, interp_label, ALL_INTERP_MODES};

pub fn draw_timeline(state: &mut AppState, actions: &mut UiActions) {
    if state.timeline_expanded && state.current_workspace == WorkspaceTemplate::Animation {
        let timeline_height = match state.timeline_mode {
            TimelineViewMode::DopeSheet => 68.0,
            TimelineViewMode::FCurve => 210.0,
            TimelineViewMode::NlaEditor => 160.0,
        };
        let egui_ctx = state.egui_ctx.clone();
        egui::TopBottomPanel::bottom("timeline_panel")
            .resizable(false)
            .default_height(timeline_height)
            .show(&egui_ctx, |ui| {
                draw_timeline_inner(state, actions, ui);
            });
    }
}

pub fn draw_timeline_inner(state: &mut AppState, _actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut state.timeline_mode,
            TimelineViewMode::DopeSheet,
            "Dope Sheet",
        );
        ui.selectable_value(
            &mut state.timeline_mode,
            TimelineViewMode::FCurve,
            "F-Curve Editor",
        );
        ui.selectable_value(
            &mut state.timeline_mode,
            TimelineViewMode::NlaEditor,
            "NLA Editor",
        );
        ui.separator();

        let play_text = if state.animation.is_playing {
            egui::RichText::new("Pause (Space)")
                .strong()
                .color(egui::Color32::from_rgb(255, 180, 50))
        } else {
            egui::RichText::new("Play (Space)")
                .strong()
                .color(egui::Color32::from_rgb(100, 220, 100))
        };
        if ui.button(play_text).clicked() {
            state.animation.is_playing = !state.animation.is_playing;
        }
        if ui.button("|< Start").clicked() {
            state
                .animation
                .scrub_to_frame(state.animation.start_frame, &mut state.scene);
        }
        if ui.button(">| End").clicked() {
            state
                .animation
                .scrub_to_frame(state.animation.end_frame, &mut state.scene);
        }
        ui.checkbox(&mut state.animation.loop_playback, "Loop");
        let auto_key_color = if state.animation.auto_key {
            egui::Color32::from_rgb(220, 60, 60)
        } else {
            egui::Color32::GRAY
        };
        ui.colored_label(auto_key_color, "⏺");
        ui.checkbox(&mut state.animation.auto_key, "Auto Key")
            .on_hover_text("Automatically insert keyframes when transforms change");

        egui::ComboBox::from_id_salt("timeline_interp")
            .selected_text(interp_label(state.animation.default_interp))
            .show_ui(ui, |ui| {
                for mode in ALL_INTERP_MODES {
                    ui.selectable_value(&mut state.animation.default_interp, mode, interp_label(mode));
                }
            });

        ui.separator();
        let key_btn = ui.button(
            egui::RichText::new("Key (I)")
                .strong()
                .color(egui::Color32::from_rgb(255, 215, 0)),
        );
        if key_btn.clicked() {
            if let Some(sel_id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    let frame = state.animation.current_frame.round();
                    let interp = state.animation.default_interp;
                    state.animation.insert_keyframe(
                        sel_id,
                        frame,
                        node.local_transform,
                        interp,
                    );
                }
            }
        }

        ui.separator();
        ui.label(
            egui::RichText::new(format!("Frame: {:03.0}", state.animation.current_frame)).strong(),
        );
        ui.add(
            egui::DragValue::new(&mut state.animation.fps)
                .prefix("FPS: ")
                .range(1.0..=120.0),
        );
        ui.add(egui::DragValue::new(&mut state.animation.start_frame).prefix("Start: "));
        ui.add(egui::DragValue::new(&mut state.animation.end_frame).prefix("End: "));
    });

    match state.timeline_mode {
        TimelineViewMode::DopeSheet => {
            // Scrubber slider with keyframe diamond indicators
            let total_frames = (state.animation.end_frame - state.animation.start_frame).max(1.0);
            let mut current_frame = state.animation.current_frame;
            let slider_resp = ui.add(
                egui::Slider::new(
                    &mut current_frame,
                    state.animation.start_frame..=state.animation.end_frame,
                )
                .show_value(false)
                .step_by(1.0),
            );
            if slider_resp.changed() {
                state
                    .animation
                    .scrub_to_frame(current_frame, &mut state.scene);
                let total = (state.animation.end_frame - state.animation.start_frame).max(1.0);
                let u = ((current_frame - state.animation.start_frame) / total).rem_euclid(1.0);
                for c in &mut state.constraints.constraints {
                    if let Constraint::Path(p) = c {
                        p.u = u;
                    }
                }
                state.constraints.evaluate(&mut state.scene);
            }

            if let Some(sel_id) = state.selected_node {
                if let Some(track) = state.animation.tracks.get(&sel_id) {
                    let frames = track.keyframe_frames();
                    let rect = slider_resp.rect;
                    let painter = ui.painter();
                    for f in frames {
                        let norm = (f - state.animation.start_frame) / total_frames;
                        if (0.0..=1.0).contains(&norm) {
                            let x = rect.left() + norm * rect.width();
                            let y = rect.center().y;
                            let size = 4.5_f32;
                            let diamond = vec![
                                egui::pos2(x, y - size),
                                egui::pos2(x + size, y),
                                egui::pos2(x, y + size),
                                egui::pos2(x - size, y),
                            ];
                            painter.add(egui::epaint::PathShape::convex_polygon(
                                diamond,
                                egui::Color32::from_rgb(255, 215, 0),
                                egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                            ));
                        }
                    }
                }
            }

            // Time markers bar: right-click to add, click to jump, right-click existing to remove
            {
                let (marker_resp, marker_painter) = ui.allocate_painter(
                    egui::Vec2::new(ui.available_width(), 18.0),
                    egui::Sense::click(),
                );
                let mrect = marker_resp.rect;
                marker_painter.rect_filled(mrect, 0.0, egui::Color32::from_rgb(28, 30, 36));
                marker_painter.rect_stroke(mrect, 0.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(50, 55, 65)));

                let ptr_pos = marker_resp.interact_pointer_pos();
                let clicked = marker_resp.clicked();
                let right_clicked = marker_resp.secondary_clicked();

                let mut remove_idx: Option<usize> = None;
                let mut jump_frame: Option<f32> = None;
                let mut hit_any = false;

                for (i, marker) in state.animation.markers.iter().enumerate() {
                    let norm = ((marker.frame - state.animation.start_frame) / total_frames).clamp(0.0, 1.0);
                    let mx = mrect.left() + norm * mrect.width();
                    let tri = vec![
                        egui::pos2(mx, mrect.top() + 2.0),
                        egui::pos2(mx - 5.0, mrect.bottom() - 2.0),
                        egui::pos2(mx + 5.0, mrect.bottom() - 2.0),
                    ];
                    marker_painter.add(egui::epaint::PathShape::convex_polygon(
                        tri,
                        egui::Color32::from_rgb(220, 160, 40),
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 200, 80)),
                    ));
                    marker_painter.text(egui::pos2(mx + 6.0, mrect.top() + 2.0), egui::Align2::LEFT_TOP, &marker.name, egui::FontId::proportional(9.0), egui::Color32::from_rgb(220, 160, 40));

                    if let Some(ptr) = ptr_pos {
                        if (ptr.x - mx).abs() < 8.0 {
                            hit_any = true;
                            if right_clicked { remove_idx = Some(i); }
                            if clicked { jump_frame = Some(marker.frame); }
                        }
                    }
                }
                if let Some(idx) = remove_idx {
                    state.animation.markers.remove(idx);
                }
                if let Some(f) = jump_frame {
                    state.animation.scrub_to_frame(f, &mut state.scene);
                }
                // Left-click on empty space → add marker at that frame
                if clicked && !hit_any {
                    if let Some(ptr) = ptr_pos {
                        let norm = ((ptr.x - mrect.left()) / mrect.width()).clamp(0.0, 1.0);
                        let frame = (state.animation.start_frame + norm * total_frames).round();
                        let name = format!("M{}", state.animation.markers.len() + 1);
                        state.animation.markers.push(graph_engine::TimeMarker { frame, name });
                    }
                }
            }

            // Audio scrub waveform visualization
            if let Some(ref audio) = state.animation.audio_track {
                let bins = audio.waveform_slice(
                    state.animation.start_frame,
                    state.animation.end_frame,
                    state.animation.fps,
                    48,
                );
                let rect = slider_resp.rect;
                let painter = ui.painter();
                for (i, &amp) in bins.iter().enumerate() {
                    let x = rect.left() + (i as f32 / bins.len() as f32) * rect.width();
                    let h = (amp * (rect.height() * 0.45)).max(1.0);
                    let y_mid = rect.center().y;
                    painter.line_segment(
                        [egui::pos2(x, y_mid - h), egui::pos2(x, y_mid + h)],
                        egui::Stroke::new(
                            1.5_f32,
                            egui::Color32::from_rgba_unmultiplied(60, 200, 255, 120),
                        ),
                    );
                }
            }
        }
        TimelineViewMode::FCurve => draw_fcurve_editor(state, ui),
        TimelineViewMode::NlaEditor => {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("NLA Track Stacks:").strong());
                if ui.button("+ Add Track").clicked() {
                    let idx = state.animation.nla_mixer.tracks.len() + 1;
                    state
                        .animation
                        .nla_mixer
                        .add_track(graph_engine::NlaTrack::new(format!("NlaTrack.{:03}", idx)));
                }
                if ui
                    .button("Push Action to NLA")
                    .on_hover_text("Bakes active keyframed action into an NLA clip")
                    .clicked()
                {
                    if let Some(sel_id) = state.selected_node {
                        if let Some(track) = state.animation.tracks.get(&sel_id) {
                            let mut clip = graph_engine::NlaClip::new(
                                "Clip.Action",
                                state.animation.start_frame,
                                state.animation.end_frame,
                            );
                            clip.blend_in = 5.0;
                            clip.blend_out = 5.0;
                            clip.node_tracks.insert(sel_id, track.clone());
                            if state.animation.nla_mixer.tracks.is_empty() {
                                state
                                    .animation
                                    .nla_mixer
                                    .add_track(graph_engine::NlaTrack::new("NlaTrack.001"));
                            }
                            state.animation.nla_mixer.tracks[0].add_clip(clip);
                            state.set_status_message("Pushed keyframe action to NLA clip.");
                        }
                    }
                }
                if state.animation.audio_track.is_none() {
                    if ui
                        .small_button("Add Audio Track")
                        .on_hover_text("Adds 440Hz reference audio track for scrubbing")
                        .clicked()
                    {
                        state.animation.audio_track =
                            Some(graph_engine::AudioScrubTrack::synthetic_sine_tone(
                                "BeepTrack",
                                44100,
                                5.0,
                                440.0,
                            ));
                    }
                }
            });

            let (resp, painter) = ui.allocate_painter(
                egui::Vec2::new(ui.available_width(), 90.0),
                egui::Sense::click_and_drag(),
            );
            let rect = resp.rect;
            painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(22, 24, 28));
            painter.rect_stroke(
                rect,
                4.0,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 60, 70)),
            );

            let total_f = (state.animation.end_frame - state.animation.start_frame).max(1.0);
            let row_h = 24.0_f32;
            for (t_idx, track) in state.animation.nla_mixer.tracks.iter_mut().enumerate() {
                let row_y = rect.top() + 6.0 + (t_idx as f32) * (row_h + 4.0);
                // Mute (M) button
                let mute_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + 2.0, row_y + 2.0), egui::Vec2::new(18.0, 18.0));
                let mute_color = if track.is_muted { egui::Color32::from_rgb(200, 80, 80) } else { egui::Color32::from_rgb(60, 70, 85) };
                if resp.clicked() {
                    let lp = resp.interact_pointer_pos().unwrap_or_default();
                    if mute_rect.contains(lp) { track.is_muted = !track.is_muted; }
                    let solo_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + 22.0, row_y + 2.0), egui::Vec2::new(18.0, 18.0));
                    if solo_rect.contains(lp) { track.is_solo = !track.is_solo; }
                }
                painter.rect_filled(mute_rect, 3.0, mute_color);
                painter.text(mute_rect.center(), egui::Align2::CENTER_CENTER, "M", egui::FontId::proportional(9.0), egui::Color32::WHITE);
                let solo_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + 22.0, row_y + 2.0), egui::Vec2::new(18.0, 18.0));
                let solo_color = if track.is_solo { egui::Color32::from_rgb(220, 180, 40) } else { egui::Color32::from_rgb(60, 70, 85) };
                painter.rect_filled(solo_rect, 3.0, solo_color);
                painter.text(solo_rect.center(), egui::Align2::CENTER_CENTER, "S", egui::FontId::proportional(9.0), egui::Color32::WHITE);
                painter.text(
                    egui::pos2(rect.left() + 44.0, row_y + 4.0),
                    egui::Align2::LEFT_TOP,
                    &track.name,
                    egui::FontId::proportional(11.0),
                    if track.is_muted { egui::Color32::from_rgb(90, 90, 90) } else { egui::Color32::from_rgb(180, 200, 220) },
                );

                for clip in &track.clips {
                    let x0 = rect.left()
                        + 90.0
                        + ((clip.start_frame - state.animation.start_frame) / total_f)
                            .clamp(0.0, 1.0)
                            * (rect.width() - 95.0);
                    let x1 = rect.left()
                        + 90.0
                        + ((clip.end_frame - state.animation.start_frame) / total_f)
                            .clamp(0.0, 1.0)
                            * (rect.width() - 95.0);
                    let clip_rect = egui::Rect::from_min_max(
                        egui::pos2(x0, row_y),
                        egui::pos2(x1.max(x0 + 15.0), row_y + row_h),
                    );
                    painter.rect_filled(clip_rect, 3.0, egui::Color32::from_rgb(45, 115, 195));
                    painter.rect_stroke(
                        clip_rect,
                        3.0,
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 170, 245)),
                    );
                    painter.text(
                        clip_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        &clip.name,
                        egui::FontId::proportional(10.0),
                        egui::Color32::WHITE,
                    );
                }
            }
        }
    }
}

