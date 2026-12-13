use geo_kernel::{EdgeKey, FaceKey, VertexKey};
use graph_engine::{InterpolationMode, NodeData};
use std::collections::HashSet;
use winit::keyboard::KeyCode;

use crate::commands::*;
use crate::state::AppState;
use crate::types::{
    InteractionMode, SnapTarget, SubElementLevel,
};

pub(super) fn handle_mesh_and_curve_key(state: &mut AppState, key_code: KeyCode) -> bool {
    match key_code {
        KeyCode::KeyT if state.ctrl_pressed && state.interaction_mode == InteractionMode::Edit => {
            if let Some(sel_id) = state.selected_node {
                let target_faces: Vec<FaceKey> = if !state.selected_faces.is_empty() {
                    state.selected_faces.iter().copied().collect()
                } else if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        base_mesh.faces.keys().collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };

                let cmd = Box::new(TriangulateCommand {
                    node_id: sel_id,
                    faces: target_faces,
                    quad_method: state.triangulate_quad_method,
                    ngon_method: state.triangulate_ngon_method,
                    min_vertices: state.triangulate_min_vertices,
                    old_mesh: None,
                });
                state.execute_command(cmd);
                state.selected_faces.clear();
                state.window.request_redraw();
            }
            true
        }
        KeyCode::KeyV => {
            if state.shift_pressed
                && state.interaction_mode == InteractionMode::Edit
                && !state.selected_vertices.is_empty()
            {
                // Blender Shift+V: Interactive Vertex Crease Modal (OpenSubdiv Semi-Sharp Corners)
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let verts: Vec<VertexKey> =
                                state.selected_vertices.iter().copied().collect();
                            if !verts.is_empty() {
                                state.vertex_crease_modal_vertices = verts.clone();
                                state.vertex_crease_modal_original_weights = verts
                                    .iter()
                                    .map(|&vk| (vk, base_mesh.get_vertex_crease(vk)))
                                    .collect();
                                state.vertex_crease_modal_weight = state
                                    .vertex_crease_modal_original_weights
                                    .first()
                                    .map(|&(_, w)| w)
                                    .unwrap_or(0.0);
                                state.vertex_crease_modal_start_mouse =
                                    state.last_mouse_pos.unwrap_or((0.0, 0.0));
                                state.vertex_crease_modal_active = true;
                                state.window.request_redraw();
                            }
                        }
                    }
                }
            } else if state.interaction_mode == InteractionMode::Edit
                && !state.selected_vertices.is_empty()
            {
                if let Some(sel_id) = state.selected_node {
                    let verts: Vec<VertexKey> = state.selected_vertices.iter().copied().collect();
                    let cmd = Box::new(RipVerticesCommand {
                        node_id: sel_id,
                        vertices: verts,
                        old_mesh: None,
                        created_vertices: Vec::new(),
                    });
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.window.request_redraw();
                    }
                }
            } else {
                state.snap_enabled = !state.snap_enabled || state.snap_target != SnapTarget::Vertex;
                state.snap_target = SnapTarget::Vertex;
                let msg = if state.snap_enabled {
                    "🧲 Precision Vertex Snapping (V): ON"
                } else {
                    "🧲 Precision Snapping: OFF"
                };
                state.set_status_message(msg);
                state.window.request_redraw();
            }
            true
        }
        KeyCode::KeyK
            if state.shift_pressed || state.interaction_mode == InteractionMode::Object =>
        {
            if state.kitbash_modal.is_some() {
                state.kitbash_modal = None;
                state.set_status_message("Exited Kitbash Tool");
            } else {
                crate::modals::kitbash::start(state);
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyK if state.interaction_mode == InteractionMode::Edit => {
            state.knife_active = !state.knife_active;
            if !state.knife_active {
                state.knife_points.clear();
                state.knife_hovered_hit = None;
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyM if state.interaction_mode == InteractionMode::Edit => {
            if let Some(sel_id) = state.selected_node {
                let target_verts: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                    state.selected_vertices.iter().copied().collect()
                } else if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        base_mesh.vertices.keys().collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };

                if target_verts.len() >= 2 {
                    let cmd = Box::new(MergeVerticesCommand {
                        node_id: sel_id,
                        vertices: target_verts,
                        old_mesh: None,
                    });
                    state.execute_command(cmd);
                    state.selected_vertices.clear();
                    state.selected_edges.clear();
                    state.selected_faces.clear();
                    state.window.request_redraw();
                }
            }
            true
        }
        KeyCode::KeyS if state.alt_pressed && state.interaction_mode == InteractionMode::Edit => {
            if let Some(sel_id) = state.selected_node {
                let verts: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                    state.selected_vertices.iter().copied().collect()
                } else if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        base_mesh.vertices.keys().collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };

                if !verts.is_empty() {
                    let cmd = Box::new(ShrinkFattenCommand {
                        node_id: sel_id,
                        vertices: verts,
                        offset: state.shrink_fatten_offset,
                        old_mesh: None,
                    });
                    state.execute_command(cmd);
                    state.window.request_redraw();
                }
            }
            true
        }
        KeyCode::KeyI => {
            if state.ctrl_pressed && state.interaction_mode == InteractionMode::Edit {
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            match state.sub_element_level {
                                SubElementLevel::Vertex => {
                                    let all_v: HashSet<VertexKey> =
                                        base_mesh.vertices.keys().collect();
                                    state.selected_vertices = all_v
                                        .difference(&state.selected_vertices)
                                        .copied()
                                        .collect();
                                }
                                SubElementLevel::Edge => {
                                    let all_e: HashSet<EdgeKey> = base_mesh.edges.keys().collect();
                                    state.selected_edges =
                                        all_e.difference(&state.selected_edges).copied().collect();
                                }
                                SubElementLevel::Face => {
                                    let all_f: HashSet<FaceKey> = base_mesh.faces.keys().collect();
                                    state.selected_faces =
                                        all_f.difference(&state.selected_faces).copied().collect();
                                }
                            }
                        }
                    }
                }
            } else if state.interaction_mode == InteractionMode::Edit {
                state.inset_modal_active = !state.inset_modal_active;
                if state.inset_modal_active {
                    state.modal_numeric_buffer.clear();
                    state.inset_modal_factor = 0.8;
                    state.inset_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
                    state.inset_modal_faces = if !state.selected_faces.is_empty() {
                        state.selected_faces.iter().copied().collect()
                    } else if let Some(sel_id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get(sel_id) {
                            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                base_mesh.faces.keys().take(1).collect()
                            } else {
                                Vec::new()
                            }
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };

                    let mut avg_r = 1.0_f32;
                    if let Some(sel_id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get(sel_id) {
                            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                let mut total_r = 0.0_f32;
                                let mut count = 0;
                                for &fk in &state.inset_modal_faces {
                                    let c = base_mesh.face_centroid(fk);
                                    for &vk in &base_mesh.face_vertices(fk) {
                                        total_r += (base_mesh.vertices[vk].position - c).length();
                                        count += 1;
                                    }
                                }
                                if count > 0 && total_r > 1e-4 {
                                    avg_r = total_r / count as f32;
                                }
                            }
                        }
                    }
                    state.inset_modal_initial_radius = avg_r;
                    state.inset_modal_thickness = (1.0 - state.inset_modal_factor) * avg_r;
                }
            } else if let Some(sel_id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    let frame = state.animation.current_frame.round();
                    state.animation.insert_keyframe(
                        sel_id,
                        frame,
                        node.local_transform,
                        InterpolationMode::Linear,
                    );
                }
            }
            state.window.request_redraw();
            true
        }
        _ => false,
    }
}
