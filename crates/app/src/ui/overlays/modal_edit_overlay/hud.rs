//! Interactive Modal Viewport Drag HUD for Bevel, Inset, and Solidify.
//!
//! Renders a live floating parameter bar with drag-value, scroll-wheel segment adjustment,
//! real-time mesh preview, and undoable Commit / Cancel.

use graph_engine::NodeData;

use crate::commands::SculptStrokeCommand;
use crate::state::{AppState, ModalEditKind};


/// Renders the Modal Bevel / Inset / Solidify viewport HUD and updates live preview.
/// Evaluates the live preview mesh for the active modal operation.
use super::numeric_transform::render_numeric_transform;
use super::preview::evaluate_modal_preview;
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
            state.execute_command(cmd);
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

