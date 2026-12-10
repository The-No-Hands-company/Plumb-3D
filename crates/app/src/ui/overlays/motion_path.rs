//! 3D Viewport Motion Path Overlay for keyframed animation trajectories.

use crate::state::AppState;
use core_math::Vec3;
use graph_engine::NodeId;

/// Sampled world-space point along a node's animation trajectory.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionPathSample {
    pub frame: f32,
    pub position: Vec3,
    pub is_keyframe: bool,
}

/// Evaluates world-space motion path samples for `node_id` across `[start_frame, end_frame]`.
#[must_use]
pub fn sample_node_motion_path(state: &AppState, node_id: NodeId) -> Vec<MotionPathSample> {
    let Some(track) = state.animation.tracks.get(&node_id) else {
        return Vec::new();
    };
    if track.is_empty() {
        return Vec::new();
    }
    let Some(node) = state.scene.nodes.get(node_id) else {
        return Vec::new();
    };
    let parent_world = node
        .parent
        .and_then(|pid| state.scene.nodes.get(pid))
        .map_or(core_math::Mat4::IDENTITY, |p| p.world_matrix);

    let start = state.animation.start_frame.floor() as i32;
    let end = state.animation.end_frame.ceil() as i32;
    let total_frames = (end - start).clamp(1, 300);
    let step = ((total_frames as f32) / 120.0).ceil().max(1.0) as i32;

    let mut samples = Vec::with_capacity((total_frames / step + 2) as usize);
    let mut f = start;
    while f <= end {
        let frame = f as f32;
        let local_tf = track.evaluate(frame, node.local_transform);
        let world_pos = parent_world.transform_point3(local_tf.translation);
        let is_keyframe = track
            .translation
            .keyframes
            .iter()
            .any(|k| (k.frame - frame).abs() < 0.25);
        samples.push(MotionPathSample {
            frame,
            position: world_pos,
            is_keyframe,
        });
        f += step;
    }
    samples
}

/// Renders the 3D Motion Path trajectory overlay for the currently selected node.
pub fn render(state: &AppState) {
    if !state.show_motion_paths {
        return;
    }
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let samples = sample_node_motion_path(state, sel_id);
    if samples.len() < 2 {
        return;
    }

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("motion_path_overlay"),
    ));

    let cur_frame = state.animation.current_frame;
    let mut prev_screen: Option<(egui::Pos2, f32)> = None;
    for s in &samples {
        let Some(sp) = state.camera.world_to_screen(s.position, width, height) else {
            prev_screen = None;
            continue;
        };
        let pos = egui::pos2(sp.x, sp.y);
        if let Some((prev, prev_f)) = prev_screen {
            let color = if prev_f <= cur_frame && s.frame <= cur_frame {
                egui::Color32::from_rgb(80, 210, 255)
            } else {
                egui::Color32::from_rgb(255, 140, 60)
            };
            painter.line_segment([prev, pos], egui::Stroke::new(2.0_f32, color));
        }
        if s.is_keyframe {
            painter.circle_filled(pos, 4.0, egui::Color32::from_rgb(255, 225, 65));
            painter.circle_stroke(pos, 4.0, egui::Stroke::new(1.0_f32, egui::Color32::BLACK));
        } else {
            painter.circle_filled(pos, 1.8, egui::Color32::from_rgba_unmultiplied(220, 235, 255, 180));
        }
        prev_screen = Some((pos, s.frame));
    }
}
