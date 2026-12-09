//! Interactive Modal Viewport Drag HUD for Bevel, Inset, and Solidify.
//!
//! Renders a live floating parameter bar with drag-value, scroll-wheel segment adjustment,
//! real-time mesh preview, and undoable Commit / Cancel.

use geo_kernel::{BevelModifier, Modifier, SolidifyModifier};
use graph_engine::NodeData;

use crate::commands::SculptStrokeCommand;
use crate::state::{AppState, ModalEditKind};

/// Evaluates the live preview mesh for the active modal operation.
fn evaluate_modal_preview(
    old_mesh: &geo_kernel::Mesh,
    kind: ModalEditKind,
    amount: f32,
    segments: usize,
    even: bool,
    clamp: bool,
    selected_faces: &[geo_kernel::FaceKey],
    selected_edges: &[geo_kernel::EdgeKey],
    selected_vertices: &[geo_kernel::VertexKey],
) -> geo_kernel::Mesh {
    match kind {
        ModalEditKind::Bevel => {
            let m = BevelModifier::new(amount.max(0.002));
            let mut res = m.apply(old_mesh).unwrap_or_else(|_| old_mesh.clone());
            for _ in 1..segments.clamp(1, 3) {
                if let Ok(next) = BevelModifier::new((amount * 0.45).max(0.002)).apply(&res) {
                    res = next;
                }
            }
            res
        }
        ModalEditKind::Inset => {
            let mut m = old_mesh.clone();
            let faces: Vec<_> = if selected_faces.is_empty() {
                m.faces.keys().collect()
            } else {
                selected_faces.to_vec()
            };
            let _ = m.inset_faces(&faces, amount.max(0.002), false);
            m
        }
        ModalEditKind::Solidify => {
            let safe_amt = if amount.is_finite() { amount } else { 0.0 };
            let m = SolidifyModifier::new(safe_amt);
            m.apply(old_mesh).unwrap_or_else(|_| old_mesh.clone())
        }
        ModalEditKind::LoopCut => {
            let mut m = old_mesh.clone();
            if let Some(ek) = selected_edges.first().copied().or_else(|| m.edges.keys().next()) {
                let _ = m.loop_cut_multi(ek, segments.clamp(1, 8), amount.clamp(0.05, 0.95));
            }
            m
        }
        ModalEditKind::EdgeSlide => {
            let mut m = old_mesh.clone();
            let edges: Vec<_> = if selected_edges.is_empty() {
                m.edges.keys().take(1).collect()
            } else {
                selected_edges.to_vec()
            };
            let f = if clamp { amount.clamp(-0.95, 0.95) } else { amount };
            let f = if even { (f * 10.0).round() * 0.1 } else { f };
            let _ = m.slide_edges(&edges, f);
            m
        }
        ModalEditKind::VertexSlide => {
            let mut m = old_mesh.clone();
            let verts: Vec<_> = if selected_vertices.is_empty() {
                m.vertices.keys().take(1).collect()
            } else {
                selected_vertices.to_vec()
            };
            let f = if even { (amount * 10.0).round() * 0.1 } else { amount };
            let dir = if f >= 0.0 {
                core_math::Vec3::X + core_math::Vec3::Y * 0.5
            } else {
                -core_math::Vec3::X - core_math::Vec3::Y * 0.5
            };
            for vk in verts {
                let _ = m.slide_vertex(vk, dir, f.abs(), clamp);
            }
            m
        }
        ModalEditKind::Bridge => {
            let mut m = old_mesh.clone();
            let loops = m.extract_loops_from_edges(selected_edges);
            if loops.len() >= 2 {
                let twist = amount.round() as i32;
                let cuts = segments.clamp(0, 8);
                let _ = m.bridge_edge_loops_advanced(&loops[0], &loops[1], twist, cuts);
            }
            m
        }
        ModalEditKind::GridFill => {
            let mut m = old_mesh.clone();
            if let Some(boundary) = m.boundary_loops().into_iter().next() {
                let spans = segments.max(1);
                let _ = m.grid_fill(&boundary, spans);
            }
            m
        }
        ModalEditKind::ShrinkFatten => {
            let mut m = old_mesh.clone();
            let verts = collect_target_vertices(&m, selected_vertices, selected_edges, selected_faces);
            let safe_amt = if amount.is_finite() { amount } else { 0.0 };
            let _ = m.shrink_fatten(&verts, safe_amt);
            m
        }
    }
}

fn collect_target_vertices(
    mesh: &geo_kernel::Mesh,
    selected_vertices: &[geo_kernel::VertexKey],
    selected_edges: &[geo_kernel::EdgeKey],
    selected_faces: &[geo_kernel::FaceKey],
) -> Vec<geo_kernel::VertexKey> {
    if !selected_vertices.is_empty() {
        return selected_vertices.to_vec();
    }
    let mut set = std::collections::HashSet::new();
    for &ek in selected_edges {
        if let Some(edge) = mesh.edges.get(ek) {
            if let Some(he) = mesh.half_edges.get(edge.half_edge) {
                set.insert(he.origin);
                set.insert(he.target);
            }
        }
    }
    for &fk in selected_faces {
        for vk in mesh.face_vertices(fk) {
            set.insert(vk);
        }
    }
    if set.is_empty() {
        mesh.vertices.keys().collect()
    } else {
        set.into_iter().collect()
    }
}

/// Renders the Modal Bevel / Inset / Solidify viewport HUD and updates live preview.
pub fn render(state: &mut AppState) {
    render_numeric_transform(state);
    let Some(mut modal) = state.modal_edit.take() else {
        return;
    };

    let width = state.surface_config.width as f32;
    let mut commit = false;
    let mut cancel = false;
    let mut changed = false;

    let title = match modal.kind {
        ModalEditKind::Bevel => "Modal Bevel",
        ModalEditKind::Inset => "Modal Inset",
        ModalEditKind::Solidify => "Modal Solidify",
        ModalEditKind::LoopCut => "Modal Loop Cut",
        ModalEditKind::EdgeSlide => "Modal Edge Slide (G)",
        ModalEditKind::VertexSlide => "Modal Vertex Slide (G)",
        ModalEditKind::Bridge => "Modal Bridge Loops",
        ModalEditKind::GridFill => "Modal Grid Fill",
        ModalEditKind::ShrinkFatten => "Shrink / Fatten (Alt+S)",
    };

    let has_segments = matches!(
        modal.kind,
        ModalEditKind::Bevel | ModalEditKind::LoopCut | ModalEditKind::Bridge | ModalEditKind::GridFill
    );
    let is_slide = matches!(modal.kind, ModalEditKind::EdgeSlide | ModalEditKind::VertexSlide);
    let scroll_y = state.egui_ctx.input(|i| i.raw_scroll_delta.y);
    if has_segments && scroll_y.abs() > 0.5 {
        if scroll_y > 0.0 {
            modal.segments = (modal.segments + 1).min(8);
        } else {
            modal.segments = modal.segments.saturating_sub(1).max(1);
        }
        changed = true;
    }

    if is_slide && state.egui_ctx.input(|i| i.key_pressed(egui::Key::E)) {
        modal.even = !modal.even;
        changed = true;
    }
    if is_slide && state.egui_ctx.input(|i| i.key_pressed(egui::Key::C)) {
        modal.clamp = !modal.clamp;
        changed = true;
    }

    if state.egui_ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        commit = true;
    } else if state.egui_ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }

    let ctx = state.egui_ctx.clone();
    egui::Area::new(egui::Id::new("modal_edit_hud_area"))
        .fixed_pos(egui::pos2((width * 0.5 - 210.0).max(16.0), 64.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            egui::Frame::window(&ctx.style())
                .fill(egui::Color32::from_rgba_premultiplied(24, 28, 36, 240))
                .stroke(egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(100, 185, 255)))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(title).strong().color(egui::Color32::from_rgb(100, 185, 255)));
                        ui.separator();
                        let range = match modal.kind {
                            ModalEditKind::Solidify | ModalEditKind::ShrinkFatten => -1.5..=1.5,
                            ModalEditKind::LoopCut => 0.05..=0.95,
                            ModalEditKind::EdgeSlide | ModalEditKind::VertexSlide => {
                                if modal.clamp { -0.95..=0.95 } else { -2.5..=2.5 }
                            }
                            ModalEditKind::Bridge => -8.0..=8.0,
                            _ => 0.002..=1.5,
                        };
                        let prefix = if modal.kind == ModalEditKind::Bridge {
                            "Twist: "
                        } else {
                            "Amt: "
                        };
                        if modal.kind != ModalEditKind::GridFill
                            && ui
                                .add(
                                    egui::DragValue::new(&mut modal.amount)
                                        .speed(if modal.kind == ModalEditKind::Bridge { 0.25 } else { 0.005 })
                                        .range(range)
                                        .prefix(prefix),
                                )
                                .changed()
                        {
                            changed = true;
                        }
                        if is_slide {
                            if ui.checkbox(&mut modal.even, "Even (E)").changed() {
                                changed = true;
                            }
                            if ui.checkbox(&mut modal.clamp, "Clamp (C)").changed() {
                                changed = true;
                            }
                        }
                        if has_segments {
                            let seg_label = match modal.kind {
                                ModalEditKind::GridFill => format!("Spans: {}", modal.segments),
                                _ => format!("Cuts/Seg: {}", modal.segments),
                            };
                            ui.label(seg_label);
                            if ui.small_button("-").clicked() && modal.segments > 1 {
                                modal.segments -= 1;
                                changed = true;
                            }
                            if ui.small_button("+").clicked() && modal.segments < 8 {
                                modal.segments += 1;
                                changed = true;
                            }
                        }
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
        if let Some(node) = state.scene.nodes.get_mut(modal.node_id) {
            if let NodeData::Mesh { base_mesh, cached_render_mesh, .. } = &mut node.data {
                *base_mesh = modal.old_mesh;
                *cached_render_mesh = None;
            }
        }
        state.scene.mark_dirty(modal.node_id);
        state.sync_gpu_meshes();
        state.set_status_message(format!("Cancelled {}", title));
        return;
    }

    let sel_faces: Vec<_> = state.selected_faces.iter().copied().collect();
    let sel_edges: Vec<_> = state.selected_edges.iter().copied().collect();
    let sel_verts: Vec<_> = state.selected_vertices.iter().copied().collect();
    if changed || commit {
        let preview = evaluate_modal_preview(
            &modal.old_mesh,
            modal.kind,
            modal.amount,
            modal.segments,
            modal.even,
            modal.clamp,
            &sel_faces,
            &sel_edges,
            &sel_verts,
        );
        if commit {
            if let Some(node) = state.scene.nodes.get_mut(modal.node_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    *base_mesh = modal.old_mesh.clone();
                }
            }
            let cmd = Box::new(SculptStrokeCommand {
                node_id: modal.node_id,
                brush_name: title.to_string(),
                old_mesh: modal.old_mesh,
                new_mesh: preview,
            });
            let _ = state.history.execute(cmd, &mut state.scene);
            state.sync_gpu_meshes();
            state.set_status_message(format!("Applied {}", title));
            return;
        }
        if let Some(node) = state.scene.nodes.get_mut(modal.node_id) {
            if let NodeData::Mesh { base_mesh, cached_render_mesh, .. } = &mut node.data {
                *base_mesh = preview;
                *cached_render_mesh = None;
            }
        }
        state.scene.mark_dirty(modal.node_id);
        state.sync_gpu_meshes();
    }

    state.modal_edit = Some(modal);
}

fn render_numeric_transform(state: &mut AppState) {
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
