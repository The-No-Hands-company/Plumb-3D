use crate::state::AppState;
use crate::types::*;
use core_math::Vec3;
use geo_kernel::VertexKey;
use graph_engine::NodeData;
use render_viewport::{GizmoAxis, TransformGizmo};
use std::collections::HashSet;

pub(super) fn handle_gizmo_scale(
    state: &mut AppState,
    sel_id: graph_engine::NodeId,
    axis: GizmoAxis,
    dx: f32,
    dy: f32,
) {
            let delta_scale = TransformGizmo::calculate_scale_delta(axis, dx, dy);
            let total_scale = Vec3::ONE + delta_scale;
            state.set_status_message(format!(
                "⤢ Scale: [{:.3}, {:.3}, {:.3}] ({:?})",
                total_scale.x, total_scale.y, total_scale.z, axis
            ));
            if state.interaction_mode == InteractionMode::Object
                || state.interaction_mode == InteractionMode::Pose
            {
                if state.selected_nodes.len() > 1 {
                    let pivot = state.get_gizmo_world_position().unwrap_or(Vec3::ZERO);
                    let scale_factor = Vec3::ONE + delta_scale;
                    for &nid in &state.selected_nodes {
                        if let Some(node) = state.scene.nodes.get_mut(nid) {
                            let pos = node.world_matrix.transform_point3(Vec3::ZERO);
                            let new_pos = pivot + (pos - pivot) * scale_factor;
                            node.local_transform.translation += new_pos - pos;
                            node.local_transform.scale =
                                (node.local_transform.scale * scale_factor).max(Vec3::splat(0.01));
                            state.scene.mark_dirty(nid);
                        }
                    }
                } else if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                    node.local_transform.scale =
                        (node.local_transform.scale + delta_scale).max(Vec3::splat(0.01));
                    state.scene.mark_dirty(sel_id);
                }
            } else if state.interaction_mode == InteractionMode::Sculpt && state.sculpt_transpose_active {
                let scale_vec = (Vec3::ONE + delta_scale).max(Vec3::splat(0.01));
                apply_sculpt_transpose(state, sel_id, |pivot, pos, w| {
                    let scaled = pivot + (pos - pivot) * scale_vec;
                    pos.lerp(scaled, w)
                });
            } else if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    let mut direct_verts: HashSet<VertexKey> = HashSet::new();
                    match state.sub_element_level {
                        SubElementLevel::Vertex => {
                            direct_verts = state.selected_vertices.clone();
                        }
                        SubElementLevel::Edge => {
                            for &ek in &state.selected_edges {
                                if let Some(edge) = base_mesh.edges.get(ek) {
                                    let he = &base_mesh.half_edges[edge.half_edge];
                                    direct_verts.insert(he.origin);
                                    direct_verts.insert(he.target);
                                }
                            }
                        }
                        SubElementLevel::Face => {
                            for &fk in &state.selected_faces {
                                for vk in base_mesh.face_vertices(fk) {
                                    direct_verts.insert(vk);
                                }
                            }
                        }
                    }

                    if !direct_verts.is_empty() {
                        let mut centroid = Vec3::ZERO;
                        for &vk in &direct_verts {
                            if let Some(v) = base_mesh.vertices.get(vk) {
                                centroid += v.position;
                            }
                        }
                        centroid /= direct_verts.len() as f32;

                        let factor = Vec3::ONE + delta_scale;
                        let r_prop = state.proportional_radius;
                        let use_prop = state.proportional_editing && r_prop > 1e-4;
                        let cursor_local = node.world_matrix.inverse().transform_point3(state.cursor_3d);
                        let fallback_pivot = if state.transform_pivot_mode == TransformPivotMode::Cursor3D {
                            cursor_local
                        } else {
                            centroid
                        };
                        let island_pivots = build_island_pivot_map(
                            base_mesh,
                            &direct_verts,
                            state.transform_pivot_mode,
                        );

                        let mut moved_keys = Vec::with_capacity(direct_verts.len());
                        if !use_prop {
                            for &vk in &direct_verts {
                                if let Some(v) = base_mesh.vertices.get_mut(vk) {
                                    let pivot =
                                        island_pivots.get(&vk).copied().unwrap_or(fallback_pivot);
                                    v.position = pivot + (v.position - pivot) * factor;
                                    moved_keys.push(vk);
                                }
                            }
                        } else {
                            for (vk, v) in &mut base_mesh.vertices {
                                let is_direct = direct_verts.contains(&vk);
                                let weight = if is_direct {
                                    1.0f32
                                } else {
                                    let d = (v.position - fallback_pivot).length();
                                    if d <= r_prop {
                                        let t = 1.0 - (d / r_prop);
                                        t * t * (3.0 - 2.0 * t)
                                    } else {
                                        0.0
                                    }
                                };

                                if weight > 0.0 {
                                    let pivot =
                                        island_pivots.get(&vk).copied().unwrap_or(fallback_pivot);
                                    let s = Vec3::ONE.lerp(factor, weight);
                                    v.position = pivot + (v.position - pivot) * s;
                                    moved_keys.push(vk);
                                }
                            }
                        }
                        base_mesh.update_normals_for_vertices(&moved_keys);
                        state.scene.mark_dirty(sel_id);
                    }
                }
            }
        }

pub(super) fn build_island_pivot_map(
    base_mesh: &geo_kernel::Mesh,
    direct_verts: &HashSet<VertexKey>,
    pivot_mode: TransformPivotMode,
) -> std::collections::HashMap<VertexKey, Vec3> {
    let mut result = std::collections::HashMap::new();
    if pivot_mode != TransformPivotMode::IndividualOrigins || direct_verts.is_empty() {
        return result;
    }

    let mut adj: std::collections::HashMap<VertexKey, Vec<VertexKey>> =
        std::collections::HashMap::new();
    for he in base_mesh.half_edges.values() {
        if direct_verts.contains(&he.origin) && direct_verts.contains(&he.target) {
            adj.entry(he.origin).or_default().push(he.target);
        }
    }

    let mut visited = HashSet::with_capacity(direct_verts.len());
    for &start in direct_verts {
        if !visited.insert(start) {
            continue;
        }
        let mut island = vec![start];
        let mut head = 0;
        while head < island.len() {
            let cur = island[head];
            head += 1;
            if let Some(nbrs) = adj.get(&cur) {
                for &nbr in nbrs {
                    if visited.insert(nbr) {
                        island.push(nbr);
                    }
                }
            }
        }
        let mut sum = Vec3::ZERO;
        let mut count = 0_usize;
        for &vk in &island {
            if let Some(v) = base_mesh.vertices.get(vk) {
                sum += v.position;
                count += 1;
            }
        }
        if count > 0 {
            let island_centroid = sum / (count as f32);
            for vk in island {
                result.insert(vk, island_centroid);
            }
        }
    }
    result
}

pub fn apply_sculpt_transpose(
    state: &mut AppState,
    sel_id: graph_engine::NodeId,
    transform_fn: impl Fn(Vec3, Vec3, f32) -> Vec3,
) {
    let pivot_world = state.get_gizmo_world_position().unwrap_or(Vec3::ZERO);
    let Some(node) = state.scene.nodes.get_mut(sel_id) else {
        return;
    };
    let inv_mat = node.world_matrix.inverse();
    let pivot_local = inv_mat.transform_point3(pivot_world);
    if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
        for v in base_mesh.vertices.values_mut() {
            let w = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if w > 1e-4 {
                v.position = transform_fn(pivot_local, v.position, w);
            }
        }
        base_mesh.update_normals();
    }
    state.scene.mark_dirty(sel_id);
}

