//! Inspector panel for the Pose Library — capture, browse, apply, and blend poses.

use graph_engine::PoseSnapshot;

use crate::state::AppState;

pub fn draw_pose_library_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Pose Library");
    ui.separator();

    // Capture current pose (stub — in production would read armature bone transforms)
    if ui
        .add_sized([ui.available_width(), 24.0], egui::Button::new("Capture Current Pose"))
        .on_hover_text("Save the active armature's current bone transforms as a new library pose")
        .clicked()
    {
        capture_current_pose(state);
    }

    ui.separator();
    if state.pose_library.poses.is_empty() {
        ui.label(egui::RichText::new("No poses captured yet.").italics());
        return;
    }

    ui.label(egui::RichText::new(format!("{} poses", state.pose_library.poses.len())).small());

    let mut to_remove: Option<usize> = None;
    let active = state.pose_library.active;
    let pose_count = state.pose_library.poses.len();

    // Pose grid — 2 columns
    egui::Grid::new("pose_grid")
        .num_columns(2)
        .spacing([4.0, 4.0])
        .show(ui, |ui| {
            for i in 0..pose_count {
                let is_active = active == Some(i);
                let name = state.pose_library.poses[i].name.clone();
                let color = state.pose_library.poses[i].thumbnail_color;
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(80.0, 56.0),
                    egui::Sense::click(),
                );
                if ui.is_rect_visible(rect) {
                    let bg = egui::Color32::from_rgba_unmultiplied(
                        (color[0] * 255.0) as u8,
                        (color[1] * 255.0) as u8,
                        (color[2] * 255.0) as u8,
                        60,
                    );
                    let border = if is_active {
                        ui.visuals().selection.stroke.color
                    } else {
                        egui::Color32::from_gray(60)
                    };
                    ui.painter().rect(rect, egui::Rounding::same(4.0_f32), bg, egui::Stroke::new(1.5_f32, border));
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        &name,
                        egui::TextStyle::Small.resolve(ui.style()),
                        ui.visuals().text_color(),
                    );
                }
                if resp.clicked() {
                    state.pose_library.active = Some(i);
                }
                if i % 2 == 1 || i == pose_count - 1 {
                    ui.end_row();
                }
            }
        });

    ui.separator();

    // Active pose controls
    if let Some(active_idx) = state.pose_library.active {
        let pose_name = state.pose_library.poses[active_idx].name.clone();
        ui.label(egui::RichText::new(&pose_name).strong());

        // Rename
        ui.horizontal(|ui| {
            let mut name_edit = pose_name.clone();
            if ui.text_edit_singleline(&mut name_edit).changed() {
                state.pose_library.poses[active_idx].name = name_edit;
            }
            if ui.small_button("✕ Delete").clicked() {
                to_remove = Some(active_idx);
            }
        });

        // Apply button
        if ui
            .add_sized([ui.available_width(), 22.0], egui::Button::new("Apply Pose"))
            .on_hover_text("Apply this pose to the active armature")
            .clicked()
        {
            let snapshot = state.pose_library.poses[active_idx].clone();
            let applied = apply_pose_snapshot(state, &snapshot);
            state.set_status_message(format!("Applied pose '{}' ({applied} joints)", pose_name));
        }

        // Blend controls
        ui.separator();
        ui.label("Blend with another pose:");
        ui.horizontal(|ui| {
            let other_names: Vec<String> = state.pose_library.poses.iter()
                .enumerate()
                .filter(|(i, _)| *i != active_idx)
                .map(|(_, p)| p.name.clone())
                .collect();
            if !other_names.is_empty() {
                egui::ComboBox::from_id_salt("pose_blend_target")
                    .selected_text(&state.pose_blend_target)
                    .show_ui(ui, |ui| {
                        for n in &other_names {
                            if ui.selectable_label(&state.pose_blend_target == n, n).clicked() {
                                state.pose_blend_target = n.clone();
                            }
                        }
                    });
            }
        });
        ui.add(egui::Slider::new(&mut state.pose_blend_factor, 0.0..=1.0).text("Blend factor"));
        if ui.button("Apply Blend").on_hover_text("Apply a blended pose at the given factor").clicked() {
            let target_name = state.pose_blend_target.clone();
            let result = state.pose_library.blend_poses(&pose_name, &target_name, state.pose_blend_factor);
            if let Some(blended) = result {
                let applied = apply_pose_snapshot(state, &blended);
                state.set_status_message(format!(
                    "Applied blend: {} ↔ {} @ {:.0}% ({applied} joints)",
                    pose_name, target_name, state.pose_blend_factor * 100.0
                ));
            }
        }
    }

    if let Some(idx) = to_remove {
        state.pose_library.remove_pose(idx);
    }
}

fn capture_current_pose(state: &mut AppState) {
    let mut snapshot = PoseSnapshot::new(format!("Pose {}", state.pose_library.poses.len() + 1));
    for (_, node) in &state.scene.nodes {
        if matches!(node.data, graph_engine::NodeData::Joint { .. }) {
            let t = node.local_transform;
            snapshot.set_bone(
                node.name.clone(),
                graph_engine::PoseTransform {
                    location: t.translation.to_array(),
                    rotation: t.rotation.to_array(),
                    scale: t.scale.to_array(),
                },
            );
        }
    }
    snapshot.thumbnail_color = generate_thumbnail_color(state.pose_library.poses.len());
    let bone_count = snapshot.bone_transforms.len();
    let idx = state.pose_library.add_pose(snapshot);
    state.set_status_message(format!("Captured pose {} ({bone_count} joints)", idx + 1));
}

fn apply_pose_snapshot(state: &mut AppState, snapshot: &PoseSnapshot) -> usize {
    let mut applied = 0usize;
    let joint_ids: Vec<graph_engine::NodeId> = state
        .scene
        .nodes
        .iter()
        .filter_map(|(id, node)| {
            (matches!(node.data, graph_engine::NodeData::Joint { .. })
                && snapshot.bone_transforms.contains_key(&node.name))
            .then_some(id)
        })
        .collect();
    for id in joint_ids {
        if let Some(node) = state.scene.nodes.get_mut(id) {
            if let Some(tf) = snapshot.bone_transforms.get(&node.name) {
                node.local_transform.translation = core_math::Vec3::from_array(tf.location);
                node.local_transform.rotation = core_math::Quat::from_array(tf.rotation).normalize();
                node.local_transform.scale = core_math::Vec3::from_array(tf.scale);
                state.scene.mark_dirty(id);
                applied += 1;
            }
        }
    }
    if applied > 0 {
        state.sync_gpu_meshes();
        state.window.request_redraw();
    }
    applied
}

fn generate_thumbnail_color(idx: usize) -> [f32; 4] {
    let hue = (idx as f32 * 0.618_034) % 1.0;
    let (r, g, b) = hsv_to_rgb(hue, 0.6, 0.8);
    [r, g, b, 1.0]
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0) as u32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i % 6 {
        0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t),
        3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q),
    }
}
