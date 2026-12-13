use core_math::Vec3;
use geo_kernel::{FaceKey, VertexKey};
use graph_engine::NodeData;

use crate::commands::*;
use crate::state::AppState;
use crate::ui::actions::UiActions;


pub(super) fn handle_dissolve_and_shape_actions(state: &mut AppState, actions: &mut UiActions) {
    if actions.trigger_bevel_vertex {
        if let Some(sel_id) = state.selected_node {
            let verts: Vec<VertexKey> = state.selected_vertices.iter().copied().collect();
            if !verts.is_empty() {
                let cmd = Box::new(BevelVertexCommand {
                    node_id: sel_id,
                    vertices: verts,
                    offset: state.vertex_bevel_offset,
                    old_mesh: None,
                });
                if let Err(e) = state.history.execute(cmd, &mut state.scene) {
                    eprintln!("Bevel vertex failed: {}", e);
                } else {
                    state.selected_vertices.clear();
                }
            }
        }
    }

    // Handle Merge Vertices at Center
    if actions.trigger_merge_vertices {
        if let Some(sel_id) = state.selected_node {
            let verts: Vec<VertexKey> = state.selected_vertices.iter().copied().collect();
            if verts.len() >= 2 {
                let cmd = Box::new(MergeVerticesCommand {
                    node_id: sel_id,
                    vertices: verts,
                    old_mesh: None,
                });
                if let Err(e) = state.history.execute(cmd, &mut state.scene) {
                    eprintln!("Merge vertices failed: {}", e);
                } else {
                    state.selected_vertices.clear();
                }
            }
        }
    }

    // Handle Rip Vertices (Blender V)
    if actions.trigger_rip_vertices {
        if let Some(sel_id) = state.selected_node {
            let verts: Vec<VertexKey> = state.selected_vertices.iter().copied().collect();
            if !verts.is_empty() {
                let cmd = Box::new(RipVerticesCommand {
                    node_id: sel_id,
                    vertices: verts,
                    old_mesh: None,
                    created_vertices: Vec::new(),
                });
                if let Err(e) = state.history.execute(cmd, &mut state.scene) { state.set_status_message(format!("Topology action failed: {e}")); }
            }
        }
    }

    // Handle Un-Bevel Faces (MeshMachine / HardOps Alt+Shift+B)
    if actions.trigger_un_bevel {
        if let Some(sel_id) = state.selected_node {
            let target_faces: Vec<FaceKey> = state.selected_faces.iter().copied().collect();
            if !target_faces.is_empty() {
                let cmd = Box::new(UnBevelFacesCommand {
                    node_id: sel_id,
                    faces: target_faces.clone(),
                    old_mesh: None,
                });
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message(format!(
                        "Un-Beveled {} chamfer face(s) back to crisp edge! (Ctrl+Z to Undo)",
                        target_faces.len()
                    ));
                    state.selected_faces.clear();
                }
            } else {
                state.set_status_message("Select bevel/chamfer face(s) to un-bevel (Alt+Shift+B)");
            }
        }
    }

    // Handle Dissolve Faces (Blender Dissolve Faces)
    if actions.trigger_dissolve_faces {
        if let Some(sel_id) = state.selected_node {
            let target_faces: Vec<FaceKey> = state.selected_faces.iter().copied().collect();
            if target_faces.len() >= 2 {
                let cmd = Box::new(DissolveFacesCommand {
                    node_id: sel_id,
                    faces: target_faces.clone(),
                    old_mesh: None,
                });
                match state.history.execute(cmd, &mut state.scene) {
                    Ok(()) => {
                        state.sync_gpu_meshes();
                        state.set_status_message(format!(
                            "Dissolved {} faces into single n-gon (Ctrl+Z to Undo)",
                            target_faces.len()
                        ));
                        state.selected_faces.clear();
                    }
                    Err(e) => {
                        state.set_status_message(format!("Dissolve faces failed: {}", e));
                    }
                }
            } else {
                state.set_status_message("Select at least 2 adjacent faces to dissolve");
            }
        }
    }

    // ── To Sphere (cast verts outward to sphere) ──────────────────────────────
    if actions.trigger_to_sphere {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    let vks: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                        state.selected_vertices.iter().copied().collect()
                    } else {
                        base_mesh.vertices.keys().collect()
                    };
                    if !vks.is_empty() {
                        let center: Vec3 = vks.iter()
                            .filter_map(|&vk| base_mesh.vertices.get(vk))
                            .map(|v| v.position)
                            .fold(Vec3::ZERO, |a, b| a + b)
                            / vks.len() as f32;
                        let avg_radius: f32 = vks.iter()
                            .filter_map(|&vk| base_mesh.vertices.get(vk))
                            .map(|v| (v.position - center).length())
                            .sum::<f32>()
                            / vks.len() as f32;
                        let r = avg_radius.max(1e-4);
                        for &vk in &vks {
                            if let Some(v) = base_mesh.vertices.get_mut(vk) {
                                let dir = (v.position - center).normalize_or_zero();
                                v.position = center + dir * r;
                            }
                        }
                        base_mesh.update_normals();
                        state.scene.mark_dirty(sel_id);
                        state.sync_gpu_meshes();
                        state.set_status_message("To Sphere: cast vertices to sphere");
                    }
                }
            }
        }
    }

    // ── Flatten Vertices ──────────────────────────────────────────────────────
    if actions.trigger_flatten_verts {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    let vks: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                        state.selected_vertices.iter().copied().collect()
                    } else {
                        base_mesh.vertices.keys().collect()
                    };
                    if !vks.is_empty() {
                        let avg_y = vks.iter()
                            .filter_map(|&vk| base_mesh.vertices.get(vk))
                            .map(|v| v.position.y)
                            .sum::<f32>()
                            / vks.len() as f32;
                        for &vk in &vks {
                            if let Some(v) = base_mesh.vertices.get_mut(vk) {
                                v.position.y = avg_y;
                            }
                        }
                        base_mesh.update_normals();
                        state.scene.mark_dirty(sel_id);
                        state.sync_gpu_meshes();
                        state.set_status_message("Flatten: projected vertices to average Y plane");
                    }
                }
            }
        }
    }

    // ── Align Vertices to X/Y/Z axis ─────────────────────────────────────────
    for axis in [
        (actions.trigger_align_verts_x, 0usize, "X"),
        (actions.trigger_align_verts_y, 1, "Y"),
        (actions.trigger_align_verts_z, 2, "Z"),
    ] {
        if !axis.0 { continue; }
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    let vks: Vec<VertexKey> = if !state.selected_vertices.is_empty() {
                        state.selected_vertices.iter().copied().collect()
                    } else {
                        base_mesh.vertices.keys().collect()
                    };
                    if !vks.is_empty() {
                        let vals: Vec<f32> = vks.iter()
                            .filter_map(|&vk| base_mesh.vertices.get(vk))
                            .map(|v| match axis.1 { 0 => v.position.x, 1 => v.position.y, _ => v.position.z })
                            .collect();
                        let median = vals.iter().sum::<f32>() / vals.len() as f32;
                        for &vk in &vks {
                            if let Some(v) = base_mesh.vertices.get_mut(vk) {
                                match axis.1 {
                                    0 => v.position.x = median,
                                    1 => v.position.y = median,
                                    _ => v.position.z = median,
                                }
                            }
                        }
                        base_mesh.update_normals();
                        state.scene.mark_dirty(sel_id);
                        state.sync_gpu_meshes();
                        state.set_status_message(format!("Align: snapped vertices to median {}", axis.2));
                    }
                }
            }
        }
    }
}
