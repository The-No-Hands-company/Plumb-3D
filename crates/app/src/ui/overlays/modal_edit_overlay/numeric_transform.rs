//! Interactive Modal Viewport Drag HUD for Bevel, Inset, and Solidify.
//!
//! Renders a live floating parameter bar with drag-value, scroll-wheel segment adjustment,
//! real-time mesh preview, and undoable Commit / Cancel.


use crate::state::AppState;

/// Evaluates the live preview mesh for the active modal operation.
pub(super) fn render_numeric_transform(state: &mut AppState) {
    let Some(mut nt) = state.numeric_transform.take() else {
        return;
    };
    let ctx = state.egui_ctx.clone();
    let width = state.surface_config.width as f32;
    let mut commit = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if ctx.input(|i| i.key_pressed(egui::Key::X)) {
        nt.axis = Some(0);
    } else if ctx.input(|i| i.key_pressed(egui::Key::Y)) {
        nt.axis = Some(1);
    } else if ctx.input(|i| i.key_pressed(egui::Key::Z)) {
        nt.axis = Some(2);
    }

    egui::Area::new(egui::Id::new("numeric_transform_hud_area"))
        .fixed_pos(egui::pos2((width * 0.5 - 200.0).max(16.0), 102.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            egui::Frame::window(&ctx.style())
                .fill(egui::Color32::from_rgba_premultiplied(24, 28, 36, 240))
                .stroke(egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(226, 179, 87)))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let move_lbl = format!("Move ({})", state.unit_suffix());
                        ui.selectable_value(&mut nt.mode, render_viewport::GizmoMode::Translate, move_lbl);
                        ui.selectable_value(&mut nt.mode, render_viewport::GizmoMode::Rotate, "Rot°");
                        ui.selectable_value(&mut nt.mode, render_viewport::GizmoMode::Scale, "Scale");
                        ui.separator();
                        for (lbl, ax) in [("All", None), ("X", Some(0)), ("Y", Some(1)), ("Z", Some(2))] {
                            ui.selectable_value(&mut nt.axis, ax, lbl);
                        }
                        let te = ui.add(
                            egui::TextEdit::singleline(&mut nt.buffer)
                                .desired_width(64.0)
                                .hint_text("value"),
                        );
                        te.request_focus();
                        if ui.button("Apply").clicked() {
                            commit = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
        });

    if cancel {
        return;
    }
    if commit {
        if let (Ok(val), Some(sel_id)) = (nt.buffer.trim().parse::<f32>(), state.selected_node) {
            if val.is_finite() {
                apply_numeric_transform(state, sel_id, &nt, val);
            } else {
                state.set_status_message("Numeric transform value must be finite");
            }
        } else if !nt.buffer.trim().is_empty() {
            state.set_status_message(format!("Invalid numeric transform value: '{}'", nt.buffer.trim()));
        }
        return;
    }

    state.numeric_transform = Some(nt);
}

fn apply_numeric_transform(
    state: &mut AppState,
    sel_id: graph_engine::NodeId,
    nt: &crate::state::NumericTransformState,
    val: f32,
) {
    let unit_scale = state.unit_scale().max(1e-5);
    let mask = match nt.axis {
        Some(0) => core_math::Vec3::X,
        Some(1) => core_math::Vec3::Y,
        Some(2) => core_math::Vec3::Z,
        _ => core_math::Vec3::ONE,
    };

    if state.interaction_mode == crate::types::InteractionMode::Edit {
        let mut target_verts: std::collections::HashSet<geo_kernel::VertexKey> =
            state.selected_vertices.iter().copied().collect();
        let pivot_world = state.get_gizmo_world_position().unwrap_or(core_math::Vec3::ZERO);
        let mut deltas = Vec::new();
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                for &ek in &state.selected_edges {
                    if let Some(edge) = base_mesh.edges.get(ek) {
                        let he = &base_mesh.half_edges[edge.half_edge];
                        target_verts.insert(he.origin);
                        target_verts.insert(he.target);
                    }
                }
                for &fk in &state.selected_faces {
                    for vk in base_mesh.face_vertices(fk) {
                        target_verts.insert(vk);
                    }
                }
                let pivot_local = node.world_matrix.inverse().transform_point3(pivot_world);
                for vk in target_verts {
                    let Some(v) = base_mesh.vertices.get(vk) else {
                        continue;
                    };
                    let old_pos = v.position;
                    let new_pos = match nt.mode {
                        render_viewport::GizmoMode::Translate => old_pos + mask * (val / unit_scale),
                        render_viewport::GizmoMode::Rotate => {
                            let rad = val.to_radians();
                            let q = match nt.axis {
                                Some(0) => core_math::Quat::from_rotation_x(rad),
                                Some(1) => core_math::Quat::from_rotation_y(rad),
                                _ => core_math::Quat::from_rotation_z(rad),
                            };
                            pivot_local + q * (old_pos - pivot_local)
                        }
                        render_viewport::GizmoMode::Scale => {
                            let safe_val = if val.abs() < 1e-4 { 1e-4 } else { val };
                            let s = match nt.axis {
                                Some(0) => core_math::Vec3::new(safe_val, 1.0, 1.0),
                                Some(1) => core_math::Vec3::new(1.0, safe_val, 1.0),
                                Some(2) => core_math::Vec3::new(1.0, 1.0, safe_val),
                                _ => core_math::Vec3::splat(safe_val),
                            };
                            pivot_local + (old_pos - pivot_local) * s
                        }
                    };
                    deltas.push((vk, old_pos, new_pos));
                }
            }
        }
        if !deltas.is_empty() {
            let cmd = Box::new(crate::commands::DeltaVertexCommand::new(
                sel_id,
                "Numeric Edit Transform",
                deltas,
            ));
            if state.execute_command(cmd) {
                state.sync_gpu_meshes();
                state.set_status_message(format!("Applied Edit numeric transform ({val})"));
            }
        }
        return;
    }

    let Some(old_transform) = state.scene.nodes.get(sel_id).map(|n| n.local_transform) else {
        return;
    };
    let mut new_transform = old_transform;
    match nt.mode {
        render_viewport::GizmoMode::Translate => {
            new_transform.translation += mask * (val / unit_scale);
        }
        render_viewport::GizmoMode::Rotate => {
            let rad = val.to_radians();
            let q = match nt.axis {
                Some(0) => core_math::Quat::from_rotation_x(rad),
                Some(1) => core_math::Quat::from_rotation_y(rad),
                _ => core_math::Quat::from_rotation_z(rad),
            };
            new_transform.rotation = (q * new_transform.rotation).normalize();
        }
        render_viewport::GizmoMode::Scale => {
            let safe_val = if val.abs() < 1e-4 { 1e-4 } else { val };
            let s = match nt.axis {
                Some(0) => core_math::Vec3::new(safe_val, 1.0, 1.0),
                Some(1) => core_math::Vec3::new(1.0, safe_val, 1.0),
                Some(2) => core_math::Vec3::new(1.0, 1.0, safe_val),
                _ => core_math::Vec3::splat(safe_val),
            };
            new_transform.scale *= s;
        }
    }
    let cmd = Box::new(crate::commands::TransformCommand {
        node_id: sel_id,
        old_transform,
        new_transform,
    });
    if state.execute_command(cmd) {
        state.sync_gpu_meshes();
        state.set_status_message(format!("Applied numeric transform ({val})"));
    }
}
