use app::state::AppState;
use app::types::*;
use app::ui::actions::UiActions;
use core_math::Vec3;
use graph_engine::{NodeData, NodeId};

fn world_aabb(state: &AppState, id: NodeId) -> Option<(Vec3, Vec3)> {
    let node = state.scene.nodes.get(id)?;
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return None;
    };
    if base_mesh.vertices.is_empty() {
        return None;
    }
    let mut mn = Vec3::splat(f32::INFINITY);
    let mut mx = Vec3::splat(f32::NEG_INFINITY);
    for (_, v) in &base_mesh.vertices {
        let wp = node.world_matrix.transform_point3(v.position);
        mn = mn.min(wp);
        mx = mx.max(wp);
    }
    Some((mn, mx))
}

fn nearest_world_vertex(state: &AppState, id: NodeId, target: Vec3) -> Option<Vec3> {
    let node = state.scene.nodes.get(id)?;
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return None;
    };
    base_mesh
        .vertices
        .iter()
        .map(|(_, v)| node.world_matrix.transform_point3(v.position))
        .min_by(|a, b| {
            a.distance_squared(target)
                .partial_cmp(&b.distance_squared(target))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

fn translate_node_by(state: &mut AppState, id: NodeId, delta: Vec3, label: &str) {
    if !delta.is_finite() {
        return;
    }
    if let Some(old_t) = state.scene.nodes.get(id).map(|n| n.local_transform) {
        let mut new_t = old_t;
        new_t.translation += delta;
        let cmd = Box::new(app::commands::TransformCommand {
            node_id: id,
            old_transform: old_t,
            new_transform: new_t,
        });
        let _ = state.history.execute(cmd, &mut state.scene);
        state.sync_gpu_meshes();
        state.set_status_message(label);
    }
}

pub fn draw_align_dialog(state: &mut AppState, actions: &mut UiActions) {
    // Render Align Objects Dialog (Maya Align / 3ds Max Align Tool)
    if state.show_align_dialog {
        let mut open = state.show_align_dialog;
        let ctx = state.egui_ctx.clone();
        let mut close_dialog = false;
        let can_align = state.selected_node.is_some() && state.previous_selected_node.is_some();

        egui::Window::new("Align Objects (3ds Max / Maya)")
            .open(&mut open)
            .resizable(false)
            .show(&ctx, |ui| {
                if !can_align {
                    ui.label("Select a source object, then a target object to align.");
                    return;
                }

                let src_name = state
                    .selected_node
                    .and_then(|id| state.scene.nodes.get(id))
                    .map(|n| n.name.as_str())
                    .unwrap_or("Current");
                let tgt_name = state
                    .previous_selected_node
                    .and_then(|id| state.scene.nodes.get(id))
                    .map(|n| n.name.as_str())
                    .unwrap_or("Target");

                ui.label(format!("Source: {} -> Target: {}", src_name, tgt_name));
                ui.separator();

                ui.heading("Align Position");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.align_pos_x, "X");
                    ui.checkbox(&mut state.align_pos_y, "Y");
                    ui.checkbox(&mut state.align_pos_z, "Z");
                });
                ui.horizontal(|ui| {
                    ui.label("Align Mode:");
                    ui.selectable_value(&mut state.align_pos_mode, AlignPosMode::Center, "Center");
                    ui.selectable_value(&mut state.align_pos_mode, AlignPosMode::Pivot, "Pivot");
                    ui.selectable_value(&mut state.align_pos_mode, AlignPosMode::Minimum, "Min");
                    ui.selectable_value(&mut state.align_pos_mode, AlignPosMode::Maximum, "Max");
                });

                ui.separator();
                ui.heading("Align Orientation (Rotation)");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.align_rot_x, "X");
                    ui.checkbox(&mut state.align_rot_y, "Y");
                    ui.checkbox(&mut state.align_rot_z, "Z");
                });

                ui.separator();
                ui.heading("Align Scale");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.align_scale_x, "X");
                    ui.checkbox(&mut state.align_scale_y, "Y");
                    ui.checkbox(&mut state.align_scale_z, "Z");
                });

                ui.separator();
                ui.heading("Face-to-Face Mate & Vertex Snap");
                ui.horizontal_wrapped(|ui| {
                    let mut mate_axis = |axis: usize, src_min: bool, label: &str| {
                        if ui.small_button(label).clicked() {
                            if let (Some(sid), Some(tid)) =
                                (state.selected_node, state.previous_selected_node)
                            {
                                if let (Some((smn, smx)), Some((tmn, tmx))) = (
                                    world_aabb(state, sid),
                                    world_aabb(state, tid),
                                ) {
                                    let mut delta = Vec3::ZERO;
                                    delta[axis] = if src_min {
                                        tmx[axis] - smn[axis]
                                    } else {
                                        tmn[axis] - smx[axis]
                                    };
                                    translate_node_by(state, sid, delta, &format!("Mated {}", label));
                                }
                            }
                        }
                    };
                    mate_axis(1, true, "Bottom->Top (+Y)");
                    mate_axis(1, false, "Top->Bottom (-Y)");
                    mate_axis(0, true, "Left->Right (+X)");
                    mate_axis(0, false, "Right->Left (-X)");
                    mate_axis(2, true, "Front->Back (+Z)");
                    mate_axis(2, false, "Back->Front (-Z)");
                    if ui.small_button("Snap Nearest Vertex").clicked() {
                        if let (Some(sid), Some(tid)) =
                            (state.selected_node, state.previous_selected_node)
                        {
                            if let Some((smn, smx)) = world_aabb(state, sid) {
                                let sc = (smn + smx) * 0.5;
                                if let Some(best) = nearest_world_vertex(state, tid, sc) {
                                    translate_node_by(state, sid, best - sc, "Snapped to nearest target vertex");
                                }
                            }
                        }
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Apply Alignment").clicked() {
                        actions.trigger_apply_align = true;
                        close_dialog = true;
                    }
                    if ui.button("Close").clicked() {
                        close_dialog = true;
                    }
                });
            });

        state.show_align_dialog = if close_dialog { false } else { open };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;
    use graph_engine::{SceneGraph, SceneNode};

    #[test]
    fn test_face_mate_aabb_offset() {
        let mut scene = SceneGraph::new();
        let src_id = scene.add_node(SceneNode::new_mesh(
            "Src",
            Transform::IDENTITY,
            Primitives::create_cube(2.0),
        ));
        let mut t_tgt = Transform::IDENTITY;
        t_tgt.translation = Vec3::new(0.0, 5.0, 0.0);
        let tgt_id = scene.add_node(SceneNode::new_mesh(
            "Tgt",
            t_tgt,
            Primitives::create_cube(2.0),
        ));

        let src_node = &scene.nodes[src_id];
        let tgt_node = &scene.nodes[tgt_id];
        let NodeData::Mesh { base_mesh: sm, .. } = &src_node.data else {
            panic!("expected mesh");
        };
        let NodeData::Mesh { base_mesh: tm, .. } = &tgt_node.data else {
            panic!("expected mesh");
        };
        let (s_mn, _) = sm.bounding_box();
        let (_, t_mx) = tm.bounding_box();
        let s_min_y = src_node.local_transform.to_matrix().transform_point3(s_mn).y;
        let t_max_y = tgt_node.local_transform.to_matrix().transform_point3(t_mx).y;
        assert!((t_max_y - s_min_y - 7.0).abs() < 1e-3);
    }
}
