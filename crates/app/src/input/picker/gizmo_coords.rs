use crate::state::AppState;
use crate::types::*;
use core_math::{vec2, EulerRot, Quat, Vec3};
use graph_engine::NodeData;

impl AppState {
    pub fn get_screen_ray(&self, x: f64, y: f64) -> core_math::Ray {
        let screen_uv = vec2(
            x as f32 / self.surface_config.width as f32,
            y as f32 / self.surface_config.height as f32,
        );
        self.camera.screen_to_ray(screen_uv)
    }

    /// Returns the local-space centre of the active (last picked) element when it is still selected.
    #[must_use]
    fn get_active_element_local_position(&self, mesh: &geo_kernel::Mesh) -> Option<Vec3> {
        match self.active_sub_element? {
            ActiveSubElement::Vertex(vk) if self.selected_vertices.contains(&vk) => {
                mesh.vertices.get(vk).map(|v| v.position)
            }
            ActiveSubElement::Edge(ek) if self.selected_edges.contains(&ek) => {
                let he = mesh.half_edges.get(mesh.edges.get(ek)?.half_edge)?;
                let p0 = mesh.vertices.get(he.origin)?.position;
                let p1 = mesh.vertices.get(he.target)?.position;
                Some((p0 + p1) * 0.5)
            }
            ActiveSubElement::Face(fk) if self.selected_faces.contains(&fk) => {
                let pts: Vec<Vec3> = mesh
                    .face_vertices(fk)
                    .into_iter()
                    .filter_map(|vk| mesh.vertices.get(vk).map(|v| v.position))
                    .collect();
                if pts.is_empty() {
                    return None;
                }
                Some(pts.iter().copied().sum::<Vec3>() / pts.len() as f32)
            }
            _ => None,
        }
    }

    pub fn get_gizmo_world_position(&self) -> Option<Vec3> {
        if self.interaction_mode == InteractionMode::Sculpt {
            if !self.sculpt_transpose_active {
                return None;
            }
            let sel_id = self.selected_node?;
            let node = self.scene.nodes.get(sel_id)?;
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                let mut sum = Vec3::ZERO;
                let mut weight_sum = 0.0_f32;
                for v in base_mesh.vertices.values() {
                    let w = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                    if w > 1e-4 {
                        sum += v.position * w;
                        weight_sum += w;
                    }
                }
                if weight_sum > 1e-4 {
                    return Some(node.world_matrix.transform_point3(sum / weight_sum));
                }
            }
            return None;
        }
        if self.transform_pivot_mode == TransformPivotMode::Cursor3D {
            return Some(self.cursor_3d);
        }

        let sel_id = self.selected_node?;
        let node = self.scene.nodes.get(sel_id)?;

        if self.interaction_mode == InteractionMode::Edit {
            if let NodeData::Mesh {
                base_mesh,
                modifier_stack,
                ..
            } = &node.data
            {
                let edit_mesh = super::element::effective_edit_mesh(
                    self.on_cage_subd,
                    base_mesh,
                    modifier_stack,
                );
                let base_mesh = edit_mesh.as_ref();
                if self.transform_pivot_mode == TransformPivotMode::ActiveElement {
                    if let Some(local) = self.get_active_element_local_position(base_mesh) {
                        return Some(node.world_matrix.transform_point3(local));
                    }
                }
                match self.sub_element_level {
                    SubElementLevel::Vertex => {
                        if !self.selected_vertices.is_empty() {
                            let mut sum = Vec3::ZERO;
                            let mut count = 0;
                            for &vk in &self.selected_vertices {
                                if let Some(v) = base_mesh.vertices.get(vk) {
                                    sum += v.position;
                                    count += 1;
                                }
                            }
                            if count > 0 {
                                return Some(
                                    node.world_matrix.transform_point3(sum / count as f32),
                                );
                            }
                        }
                    }
                    SubElementLevel::Edge => {
                        if !self.selected_edges.is_empty() {
                            let mut sum = Vec3::ZERO;
                            let mut count = 0;
                            for &ek in &self.selected_edges {
                                if let Some(edge) = base_mesh.edges.get(ek) {
                                    let he = &base_mesh.half_edges[edge.half_edge];
                                    if let (Some(v0), Some(v1)) = (
                                        base_mesh.vertices.get(he.origin),
                                        base_mesh.vertices.get(he.target),
                                    ) {
                                        sum += (v0.position + v1.position) * 0.5;
                                        count += 1;
                                    }
                                }
                            }
                            if count > 0 {
                                return Some(
                                    node.world_matrix.transform_point3(sum / count as f32),
                                );
                            }
                        }
                    }
                    SubElementLevel::Face => {
                        if !self.selected_faces.is_empty() {
                            let mut sum = Vec3::ZERO;
                            let mut count = 0;
                            for &fk in &self.selected_faces {
                                if let Some(face) = base_mesh.faces.get(fk) {
                                    let mut f_sum = Vec3::ZERO;
                                    let mut f_cnt = 0usize;
                                    let start = face.half_edge;
                                    let mut curr = start;
                                    let mut guard = 0usize;
                                    while let Some(he) = base_mesh.half_edges.get(curr) {
                                        if let Some(v) = base_mesh.vertices.get(he.origin) {
                                            f_sum += v.position;
                                            f_cnt += 1;
                                        }
                                        curr = he.next;
                                        guard += 1;
                                        if curr == start || guard > 1024 {
                                            break;
                                        }
                                    }
                                    if f_cnt > 0 {
                                        sum += f_sum / f_cnt as f32;
                                        count += 1;
                                    }
                                }
                            }
                            if count > 0 {
                                return Some(
                                    node.world_matrix.transform_point3(sum / count as f32),
                                );
                            }
                        }
                    }
                }
            }
        }

        if self.interaction_mode == InteractionMode::CurveEdit {
            if let NodeData::Curve { spline, .. } = &node.data {
                if let Some(k_idx) = self.selected_curve_knot {
                    if let Some(pt) = spline.points.get(k_idx) {
                        let local_pos = match self.selected_curve_handle {
                            None | Some(CurveHandleSelection::Knot) => pt.position,
                            Some(CurveHandleSelection::HandleIn) => pt.position + pt.handle_in,
                            Some(CurveHandleSelection::HandleOut) => pt.position + pt.handle_out,
                        };
                        return Some(node.world_matrix.transform_point3(local_pos));
                    }
                }
            }
        }

        if (self.interaction_mode == InteractionMode::Object
            || self.interaction_mode == InteractionMode::Pose)
            && self.selected_nodes.len() > 1
        {
            let mut sum = Vec3::ZERO;
            let mut count = 0;
            for &nid in &self.selected_nodes {
                if let Some(n) = self.scene.nodes.get(nid) {
                    sum += n.world_matrix.transform_point3(Vec3::ZERO);
                    count += 1;
                }
            }
            if count > 0 {
                return Some(sum / count as f32);
            }
        }

        Some(node.world_matrix.transform_point3(Vec3::ZERO))
    }

    pub fn get_gizmo_orientation(&self) -> Quat {
        if let Some(idx) = self.active_custom_orientation {
            if let Some(custom) = self.custom_orientations.get(idx) {
                return custom.rotation;
            }
        }
        match self.transform_orientation {
            TransformOrientation::Global => Quat::IDENTITY,
            TransformOrientation::Local => {
                if let Some(sel_id) = self.selected_node {
                    if let Some(node) = self.scene.nodes.get(sel_id) {
                        return node.local_transform.rotation;
                    }
                }
                Quat::IDENTITY
            }
            TransformOrientation::View => {
                Quat::from_euler(EulerRot::YXZ, self.camera.yaw, self.camera.pitch, 0.0)
            }
            TransformOrientation::Normal => {
                if self.interaction_mode == InteractionMode::Edit {
                    if let Some(sel_id) = self.selected_node {
                        if let Some(node) = self.scene.nodes.get(sel_id) {
                            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                let mut normal_sum = Vec3::ZERO;
                                let mut count = 0.0f32;

                                if !self.selected_faces.is_empty() {
                                    for &fk in &self.selected_faces {
                                        let verts = base_mesh.face_vertices(fk);
                                        let n = base_mesh.compute_face_normal_newell(&verts);
                                        if n.length_squared() > 1e-5 {
                                            normal_sum += n;
                                            count += 1.0;
                                        }
                                    }
                                } else if !self.selected_vertices.is_empty() {
                                    for &vk in &self.selected_vertices {
                                        if let Some(v) = base_mesh.vertices.get(vk) {
                                            if v.normal.length_squared() > 1e-5 {
                                                normal_sum += v.normal;
                                                count += 1.0;
                                            }
                                        }
                                    }
                                } else if !self.selected_edges.is_empty() {
                                    for &ek in &self.selected_edges {
                                        if let Some(edge) = base_mesh.edges.get(ek) {
                                            let he = &base_mesh.half_edges[edge.half_edge];
                                            if let (Some(v0), Some(v1)) = (
                                                base_mesh.vertices.get(he.origin),
                                                base_mesh.vertices.get(he.target),
                                            ) {
                                                let n = (v0.normal + v1.normal).normalize_or_zero();
                                                if n.length_squared() > 1e-5 {
                                                    normal_sum += n;
                                                    count += 1.0;
                                                }
                                            }
                                        }
                                    }
                                }

                                if count > 0.0 && normal_sum.length_squared() > 1e-5 {
                                    let local_norm = normal_sum.normalize();
                                    let world_norm =
                                        (node.local_transform.rotation * local_norm).normalize();
                                    let dot = Vec3::Z.dot(world_norm);
                                    let rot = if dot < -0.9999 {
                                        Quat::from_axis_angle(Vec3::Y, std::f32::consts::PI)
                                    } else if dot > 0.9999 {
                                        Quat::IDENTITY
                                    } else {
                                        Quat::from_rotation_arc(Vec3::Z, world_norm)
                                    };
                                    if rot.is_finite() {
                                        return rot;
                                    }
                                }
                            }
                        }
                    }
                }

                // Fallback to local orientation if not edit mode or no sub-element selected
                if let Some(sel_id) = self.selected_node {
                    if let Some(node) = self.scene.nodes.get(sel_id) {
                        return node.local_transform.rotation;
                    }
                }
                Quat::IDENTITY
            }
        }
    }
}
