use core_math::{Quat, Vec3};
use geo_kernel::{EdgeKey, VertexKey};
use render_viewport::GizmoMode;
use winit::keyboard::KeyCode;

use crate::commands::{SlideEdgesCommand, TransformCommand};
use crate::state::AppState;
use crate::types::InteractionMode;

enum TransformResetKind {
    Translation,
    Rotation,
    Scale,
}

fn reset_selected_transform(state: &mut AppState, kind: TransformResetKind) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(old_transform) = state.scene.nodes.get(sel_id).map(|n| n.local_transform) else {
        return;
    };
    let mut new_transform = old_transform;
    let label = match kind {
        TransformResetKind::Translation => {
            new_transform.translation = Vec3::ZERO;
            "Reset Position (Ctrl+Z to Undo)"
        }
        TransformResetKind::Rotation => {
            new_transform.rotation = Quat::IDENTITY;
            "Reset Rotation (Ctrl+Z to Undo)"
        }
        TransformResetKind::Scale => {
            new_transform.scale = Vec3::ONE;
            "Reset Scale (Ctrl+Z to Undo)"
        }
    };
    let cmd = Box::new(TransformCommand {
        node_id: sel_id,
        old_transform,
        new_transform,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
        state.set_status_message(label);
    }
}

pub fn handle_transform_gizmo_key(state: &mut AppState, key_code: KeyCode) -> bool {
    match key_code {
        KeyCode::KeyW => {
            if state.alt_pressed {
                crate::commands::workplane::toggle_workplane_align(state);
                return true;
            }
            state.gizmo.mode = GizmoMode::Translate;
            state.window.request_redraw();
            true
        }
        KeyCode::KeyX if state.alt_pressed => {
            crate::commands::workplane::symmetrize_active(state);
            true
        }
        KeyCode::KeyE
            if state.interaction_mode == InteractionMode::Object
                || state.interaction_mode == InteractionMode::Pose =>
        {
            state.gizmo.mode = GizmoMode::Rotate;
            state.window.request_redraw();
            true
        }
        KeyCode::KeyR => {
            if state.alt_pressed
                && matches!(
                    state.interaction_mode,
                    InteractionMode::Object | InteractionMode::Pose
                )
            {
                reset_selected_transform(state, TransformResetKind::Rotation);
            } else if !state.ctrl_pressed {
                state.gizmo.mode = GizmoMode::Rotate;
                if matches!(
                    state.interaction_mode,
                    InteractionMode::Object | InteractionMode::Edit
                ) && state.selected_node.is_some()
                {
                    state.numeric_transform = Some(crate::state::NumericTransformState {
                        mode: GizmoMode::Rotate,
                        axis: None,
                        buffer: String::new(),
                    });
                }
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyS if state.alt_pressed => {
            if matches!(
                state.interaction_mode,
                InteractionMode::Object | InteractionMode::Pose
            ) {
                reset_selected_transform(state, TransformResetKind::Scale);
            } else if state.interaction_mode == InteractionMode::Edit {
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                            state.modal_edit = Some(crate::state::ModalEditState {
                                kind: crate::state::ModalEditKind::ShrinkFatten,
                                node_id: sel_id,
                                old_mesh: base_mesh.clone(),
                                amount: 0.05,
                                segments: 1,
                            });
                            state.set_status_message("Shrink/Fatten: drag Amt, Enter to Apply, Esc to Cancel");
                        }
                    }
                }
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyS
            if !state.ctrl_pressed
                && !state.alt_pressed
                && matches!(
                    state.interaction_mode,
                    InteractionMode::Object | InteractionMode::Edit
                )
                && state.selected_node.is_some() =>
        {
            state.gizmo.mode = GizmoMode::Scale;
            state.numeric_transform = Some(crate::state::NumericTransformState {
                mode: GizmoMode::Scale,
                axis: None,
                buffer: String::new(),
            });
            state.window.request_redraw();
            true
        }
        KeyCode::KeyG => {
            if state.alt_pressed
                && matches!(
                    state.interaction_mode,
                    InteractionMode::Object | InteractionMode::Pose
                )
            {
                reset_selected_transform(state, TransformResetKind::Translation);
            } else if state.interaction_mode == InteractionMode::Object
                && state.selected_node.is_some()
                && !state.ctrl_pressed
            {
                state.numeric_transform = Some(crate::state::NumericTransformState {
                    mode: GizmoMode::Translate,
                    axis: None,
                    buffer: String::new(),
                });
            } else if state.interaction_mode == InteractionMode::Edit {
                if let Some(sel_id) = state.selected_node {
                    let target_edges: Vec<EdgeKey> = state.selected_edges.iter().copied().collect();
                    let target_verts: Vec<VertexKey> =
                        state.selected_vertices.iter().copied().collect();
                    if !target_edges.is_empty() || !target_verts.is_empty() {
                        let cmd = Box::new(SlideEdgesCommand {
                            node_id: sel_id,
                            edges: target_edges,
                            vertices: target_verts,
                            factor: state.edge_slide_factor,
                            old_mesh: None,
                        });
                        let _ = state.history.execute(cmd, &mut state.scene);
                        state.window.request_redraw();
                    }
                }
            }
            state.window.request_redraw();
            true
        }
        _ => false,
    }
}
