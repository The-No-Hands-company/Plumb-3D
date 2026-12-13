use core_math::Vec3;
use geo_kernel::{BezierPoint, EdgeKey, FaceKey, VertexKey};
use graph_engine::NodeData;
use winit::keyboard::KeyCode;

use crate::commands::*;
use crate::state::AppState;
use crate::types::{
    CurveHandleSelection, InteractionMode, SelectionToolMode, SubElementLevel,
};

pub(super) fn handle_extrude_and_bevel_key(state: &mut AppState, key_code: KeyCode) -> Option<bool> {
    let handled = match key_code {
        KeyCode::KeyE => {
            if state.interaction_mode == InteractionMode::CurveEdit {
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                        if let NodeData::Curve {
                            spline,
                            cached_render_mesh,
                            ..
                        } = &mut node.data
                        {
                            let cur_idx = state
                                .selected_curve_knot
                                .unwrap_or_else(|| spline.points.len().saturating_sub(1));
                            if let Some(cur_pt) = spline.points.get(cur_idx).copied() {
                                let dir = if cur_pt.handle_out.length_squared() > 1e-4 {
                                    cur_pt.handle_out.normalize()
                                } else {
                                    Vec3::X
                                };
                                let new_pos = cur_pt.position + dir * 1.5;
                                let new_pt = BezierPoint::smooth(new_pos, dir * 0.5);
                                let ins_idx = (cur_idx + 1).min(spline.points.len());
                                spline.points.insert(ins_idx, new_pt);
                                state.selected_curve_knot = Some(ins_idx);
                                state.selected_curve_handle = Some(CurveHandleSelection::Knot);
                                *cached_render_mesh = None;
                                state.scene.mark_dirty(sel_id);
                            }
                        }
                    }
                }
            } else if state.ctrl_pressed && state.sub_element_level == SubElementLevel::Edge {
                // Blender Ctrl+E: Mark Sharp
                if let Some(sel_id) = state.selected_node {
                    let target_edges: Vec<EdgeKey> = state.selected_edges.iter().copied().collect();
                    if !target_edges.is_empty() {
                        let cmd = Box::new(MarkSharpCommand {
                            node_id: sel_id,
                            edges: target_edges,
                            sharp: true,
                            old_mesh: None,
                        });
                        state.execute_command(cmd);
                        state.window.request_redraw();
                    }
                }
            } else if state.shift_pressed && state.sub_element_level == SubElementLevel::Edge {
                // Blender Shift+E: Interactive Edge Crease Modal
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let edges: Vec<EdgeKey> =
                                state.selected_edges.iter().copied().collect();
                            if !edges.is_empty() {
                                state.edge_crease_modal_edges = edges.clone();
                                state.edge_crease_modal_original_weights = edges
                                    .iter()
                                    .map(|&ek| (ek, base_mesh.get_edge_crease(ek)))
                                    .collect();
                                state.edge_crease_modal_weight = state
                                    .edge_crease_modal_original_weights
                                    .first()
                                    .map(|&(_, w)| w)
                                    .unwrap_or(0.0);
                                state.edge_crease_modal_start_mouse =
                                    state.last_mouse_pos.unwrap_or((0.0, 0.0));
                                state.edge_crease_modal_active = true;
                                state.window.request_redraw();
                            }
                        }
                    }
                }
            } else if state.shift_pressed {
                state.push_pull_tool = !state.push_pull_tool;
                state.set_status_message(if state.push_pull_tool {
                    "Direct Push-Pull Active: Click and drag any face to extrude along normal"
                } else {
                    "Direct Push-Pull Disabled"
                });
                state.window.request_redraw();
                return Some(true);
            } else if state.interaction_mode == InteractionMode::Edit {
                state.extrude_modal_active = !state.extrude_modal_active;
                if state.extrude_modal_active {
                    state.extrude_modal_distance = 0.0;
                    state.extrude_modal_axis_constraint = None;
                    state.extrude_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
                    state.extrude_modal_faces = if !state.selected_faces.is_empty() {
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
                }
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyR
            if state.ctrl_pressed
                && state.shift_pressed
                && state.interaction_mode == InteractionMode::Edit =>
        {
            if let Some(sel_id) = state.selected_node {
                let target_edge = state.selected_edges.iter().copied().next().or_else(|| {
                    state.scene.nodes.get(sel_id).and_then(|n| match &n.data {
                        NodeData::Mesh { base_mesh, .. } => base_mesh.edges.keys().next(),
                        _ => None,
                    })
                });
                if let Some(ek) = target_edge {
                    let cmd = Box::new(OffsetEdgeLoopCutCommand {
                        node_id: sel_id,
                        edge: ek,
                        offset: 0.25,
                        old_mesh: None,
                    });
                    if state.execute_command(cmd) {
                        state.sync_gpu_meshes();
                        state.set_status_message("Inserted Offset Edge Loop Cut (Ctrl+Shift+R)");
                    }
                }
            }
            state.window.request_redraw();
            true
        }
        KeyCode::KeyR if state.ctrl_pressed && state.interaction_mode == InteractionMode::Edit => {
            state.loop_cut_active = !state.loop_cut_active;
            state.loop_cut_sliding = false;
            state.loop_cut_factor = 0.5;
            state.loop_cut_num_cuts = 1;
            state.loop_cut_hovered_edge = state.selected_edges.iter().copied().next();
            state.window.request_redraw();
            true
        }
        KeyCode::KeyB => {
            if state.alt_pressed && !state.shift_pressed && !state.ctrl_pressed {
                if state.renderer.clip_region.is_some() {
                    state.renderer.clip_region = None;
                    state.set_status_message("Viewport Clipping Region cleared (Alt+B)");
                } else {
                    let c = state.camera.target;
                    let half = (state.camera.distance * 0.35).max(0.5);
                    state.renderer.clip_region = Some((
                        [c.x - half, c.y - half, c.z - half],
                        [c.x + half, c.y + half, c.z + half],
                    ));
                    state.set_status_message(format!(
                        "Viewport Clipping Region active (±{half:.2}m around focus — Alt+B to clear)"
                    ));
                }
                state.window.request_redraw();
                return Some(true);
            }
            if state.alt_pressed
                && state.shift_pressed
                && state.interaction_mode == InteractionMode::Edit
            {
                // MeshMachine Alt+Shift+B: Un-Bevel & Dissolve Chamfer Strip
                if let Some(sel_id) = state.selected_node {
                    let target_faces: Vec<FaceKey> = state.selected_faces.iter().copied().collect();
                    if !target_faces.is_empty() {
                        let cmd = Box::new(UnBevelFacesCommand {
                            node_id: sel_id,
                            faces: target_faces.clone(),
                            old_mesh: None,
                        });
                        match state.history.execute(cmd, &mut state.scene) {
                            Ok(()) => {
                                state.sync_gpu_meshes();
                                state.set_status_message(format!("Un-Beveled {} chamfer face(s) back to crisp edge! (Ctrl+Z to Undo)", target_faces.len()));
                                state.selected_faces.clear();
                            }
                            Err(e) => {
                                state.set_status_message(format!("Un-Bevel failed: {}", e));
                            }
                        }
                    } else {
                        state.set_status_message(
                            "Select bevel/chamfer face(s) to un-bevel (Alt+Shift+B)",
                        );
                    }
                }
                state.window.request_redraw();
                return Some(true);
            } else if state.ctrl_pressed
                && state.shift_pressed
                && state.interaction_mode == InteractionMode::Edit
            {
                if let Some(sel_id) = state.selected_node {
                    let target_verts: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                        state.selected_vertices.iter().copied().collect()
                    } else if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            base_mesh.vertices.keys().take(1).collect()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };

                    if !target_verts.is_empty() {
                        let cmd = Box::new(BevelVertexCommand {
                            node_id: sel_id,
                            vertices: target_verts,
                            offset: state.vertex_bevel_offset,
                            old_mesh: None,
                        });
                        state.execute_command(cmd);
                        state.selected_vertices.clear();
                        state.window.request_redraw();
                    }
                }
            } else if state.ctrl_pressed && state.interaction_mode == InteractionMode::Edit {
                state.bevel_modal_active = !state.bevel_modal_active;
                if state.bevel_modal_active {
                    state.bevel_modal_width = 0.15;
                    state.bevel_modal_segments = 1;
                    state.bevel_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
                    state.bevel_modal_edges = if !state.selected_edges.is_empty() {
                        state.selected_edges.iter().copied().collect()
                    } else if let Some(sel_id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get(sel_id) {
                            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                base_mesh.edges.keys().take(1).collect()
                            } else {
                                Vec::new()
                            }
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };
                    state.bevel_modal_faces = state.selected_faces.iter().copied().collect();
                }
            } else if state.alt_pressed {
                state.selection_tool_mode = SelectionToolMode::Lasso;
                state.is_box_selecting = !state.is_box_selecting;
                state.set_status_message(if state.is_box_selecting {
                    "Lasso Select Activated (Drag to outline)"
                } else {
                    "Selection Deactivated"
                });
            } else if state.shift_pressed
                || state.interaction_mode == InteractionMode::Object
                || (state.selected_faces.is_empty() && state.selected_edges.is_empty())
            {
                state.selection_tool_mode = SelectionToolMode::Box;
                state.is_box_selecting = !state.is_box_selecting;
                state.set_status_message(if state.is_box_selecting {
                    "Box Select Activated (Drag rectangle)"
                } else {
                    "Selection Deactivated"
                });
            } else if state.interaction_mode == InteractionMode::Edit {
                if let Some(sel_id) = state.selected_node {
                    let target_faces: Vec<FaceKey> = state.selected_faces.iter().copied().collect();
                    if !target_faces.is_empty() {
                        let cmd = Box::new(BevelCommand {
                            node_id: sel_id,
                            faces: target_faces,
                            offset: state.bevel_offset,
                            inset: state.bevel_inset,
                            old_mesh: None,
                        });
                        state.execute_command(cmd);
                        state.window.request_redraw();
                    }
                }
            }
            state.window.request_redraw();
            true
        }
        _ => return None,
    };
    Some(handled)
}
