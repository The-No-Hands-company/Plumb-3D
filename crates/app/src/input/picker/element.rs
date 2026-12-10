use crate::state::AppState;
use crate::types::*;
use core_math::Vec3;
use geo_kernel::{CatmullClarkModifier, FaceKey, Mesh, ModifierStack};
use graph_engine::{NodeData, NodeId};
use std::borrow::Cow;

/// Returns `true` when `modifier_stack` contains an enabled `Catmull-Clark` modifier.
pub(crate) fn has_active_catmull_clark(modifier_stack: &ModifierStack) -> bool {
    modifier_stack
        .modifiers()
        .iter()
        .any(|m| m.is_enabled() && m.name() == "Catmull-Clark")
}

/// Returns `base_mesh` projected onto its active Catmull-Clark surface (matching `iterations`
/// and `evaluate_limit`) when `on_cage_subd` is active (`<= 25k` cage vertices).
pub(crate) fn effective_edit_mesh<'a>(
    on_cage_subd: bool,
    base_mesh: &'a Mesh,
    modifier_stack: &ModifierStack,
) -> Cow<'a, Mesh> {
    if !on_cage_subd || base_mesh.vertices.len() > 25_000 {
        return Cow::Borrowed(base_mesh);
    }
    let mut total_iters = 0u32;
    let mut eval_limit = false;
    let mut has_cc = false;
    for m in modifier_stack.modifiers() {
        if !m.is_enabled() {
            continue;
        }
        if let Some(cc) = m.downcast_ref::<CatmullClarkModifier>() {
            has_cc = true;
            total_iters = total_iters.saturating_add(cc.iterations);
            eval_limit |= cc.evaluate_limit;
        } else if m.name() == "Subdivide" {
            has_cc = true;
            eval_limit = true;
        }
    }
    if has_cc {
        Cow::Owned(base_mesh.to_on_cage_mesh(total_iters, eval_limit))
    } else {
        Cow::Borrowed(base_mesh)
    }
}

impl AppState {
    pub fn pick_at_screen_pos(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);

        let now = std::time::Instant::now();
        let is_double_click = if let (Some(last_time), Some((lx, ly))) =
            (self.last_click_instant, self.last_click_pos)
        {
            now.duration_since(last_time).as_millis() < 350
                && ((lx - x).powi(2) + (ly - y).powi(2)) < 64.0
        } else {
            false
        };
        self.last_click_instant = Some(now);
        self.last_click_pos = Some((x, y));

        if self.interaction_mode == InteractionMode::CurveEdit {
            if let Some(sel_id) = self.selected_node {
                if let Some(node) = self.scene.nodes.get(sel_id) {
                    if let NodeData::Curve { spline, .. } = &node.data {
                        let mut best_hit = None;
                        let mut min_dist = 0.35_f32;

                        for (idx, pt) in spline.points.iter().enumerate() {
                            let p_world = node.world_matrix.transform_point3(pt.position);
                            let d = (p_world - ray.origin).cross(ray.direction).length()
                                / ray.direction.length();
                            if d < min_dist {
                                min_dist = d;
                                best_hit = Some((idx, CurveHandleSelection::Knot));
                            }

                            if pt.handle_in.length_squared() > 1e-6 {
                                let p_hin = node
                                    .world_matrix
                                    .transform_point3(pt.position + pt.handle_in);
                                let d = (p_hin - ray.origin).cross(ray.direction).length()
                                    / ray.direction.length();
                                if d < min_dist {
                                    min_dist = d;
                                    best_hit = Some((idx, CurveHandleSelection::HandleIn));
                                }
                            }

                            if pt.handle_out.length_squared() > 1e-6 {
                                let p_hout = node
                                    .world_matrix
                                    .transform_point3(pt.position + pt.handle_out);
                                let d = (p_hout - ray.origin).cross(ray.direction).length()
                                    / ray.direction.length();
                                if d < min_dist {
                                    min_dist = d;
                                    best_hit = Some((idx, CurveHandleSelection::HandleOut));
                                }
                            }
                        }

                        if let Some((k_idx, handle_sel)) = best_hit {
                            self.selected_curve_knot = Some(k_idx);
                            self.selected_curve_handle = Some(handle_sel);
                            return;
                        }
                    }
                }
            }
        }

        if self.interaction_mode == InteractionMode::Edit {
            if let Some(sel_id) = self.selected_node {
                if let Some(node) = self.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh {
                        base_mesh,
                        modifier_stack,
                        ..
                    } = &node.data
                    {
                        let edit_mesh = effective_edit_mesh(self.on_cage_subd, base_mesh, modifier_stack);
                        let base_mesh = edit_mesh.as_ref();
                        let occlude = !self.show_wireframe && !self.select_through;
                        match self.sub_element_level {
                            SubElementLevel::Vertex => {
                                if let Some(vk) = base_mesh.pick_vertex_occluded(
                                    &ray,
                                    &node.world_matrix,
                                    0.25,
                                    occlude,
                                ) {
                                    self.active_sub_element = Some(ActiveSubElement::Vertex(vk));
                                    if self.ctrl_pressed && self.selected_vertices.len() == 1 {
                                        // Blender Ctrl+Click: Topological shortest path
                                        if let Some(&start) = self.selected_vertices.iter().next() {
                                            if let Some(path) = base_mesh.shortest_path(start, vk) {
                                                for p in path {
                                                    self.selected_vertices.insert(p);
                                                }
                                                return;
                                            }
                                        }
                                    }
                                    if self.shift_pressed {
                                        if !self.selected_vertices.remove(&vk) {
                                            self.selected_vertices.insert(vk);
                                        }
                                    } else {
                                        self.selected_vertices.clear();
                                        self.selected_vertices.insert(vk);
                                    }
                                    return;
                                }
                            }
                            SubElementLevel::Edge => {
                                if let Some(ek) = base_mesh.pick_edge_occluded(
                                    &ray,
                                    &node.world_matrix,
                                    0.2,
                                    occlude,
                                ) {
                                    self.active_sub_element = Some(ActiveSubElement::Edge(ek));
                                    if self.alt_pressed && self.ctrl_pressed {
                                        // Blender / Maya Ctrl+Alt+Click: Edge Ring selection
                                        let ring_edges = base_mesh.select_edge_ring(ek);
                                        if !self.shift_pressed {
                                            self.selected_edges.clear();
                                        }
                                        for e in ring_edges {
                                            self.selected_edges.insert(e);
                                        }
                                    } else if is_double_click || self.alt_pressed {
                                        // Double-Click or Alt+Click: Edge Loop selection
                                        let loop_edges = base_mesh.select_edge_loop(ek);
                                        if !self.shift_pressed {
                                            self.selected_edges.clear();
                                        }
                                        for e in loop_edges {
                                            self.selected_edges.insert(e);
                                        }
                                    } else if self.shift_pressed {
                                        if !self.selected_edges.remove(&ek) {
                                            self.selected_edges.insert(ek);
                                        }
                                    } else {
                                        self.selected_edges.clear();
                                        self.selected_edges.insert(ek);
                                    }
                                    return;
                                }
                            }
                            SubElementLevel::Face => {
                                if let Some(hit) = base_mesh.raycast_backface_culled(
                                    &ray,
                                    &node.world_matrix,
                                    occlude,
                                ) {
                                    let fk = hit.face_key;
                                    self.active_sub_element = Some(ActiveSubElement::Face(fk));
                                    if self.alt_pressed && self.ctrl_pressed {
                                        // CAD / Blender Ctrl+Alt+Click: Coplanar faces
                                        let coplanar = base_mesh.select_coplanar_faces(fk, 1.5);
                                        if !self.shift_pressed {
                                            self.selected_faces.clear();
                                        }
                                        for f in coplanar {
                                            self.selected_faces.insert(f);
                                        }
                                    } else if is_double_click || self.alt_pressed {
                                        // Double-Click or Alt+Click: Face Loop / Ring selection
                                        let loop_faces = base_mesh.select_face_loop(fk);
                                        if !self.shift_pressed {
                                            self.selected_faces.clear();
                                        }
                                        for f in loop_faces {
                                            self.selected_faces.insert(f);
                                        }
                                    } else if self.shift_pressed {
                                        if !self.selected_faces.remove(&fk) {
                                            self.selected_faces.insert(fk);
                                        }
                                    } else {
                                        self.selected_faces.clear();
                                        self.selected_faces.insert(fk);
                                    }
                                    return;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Object picking (GPU ID-buffer for cached meshes, CPU raycast for lights/cameras/curves/fallback)
        let mut gpu_node_ids: Vec<NodeId> = Vec::new();
        let mut gpu_calls: Vec<render_viewport::MeshDrawCall<'_>> = Vec::new();
        let mut all_meshes_cached = self.interaction_mode == InteractionMode::Object
            && !self.quad_view
            && x >= 0.0
            && y >= 0.0;
        if all_meshes_cached {
            for (node_id, node) in &self.scene.nodes {
                if !node.visible || !matches!(node.data, NodeData::Mesh { .. }) {
                    continue;
                }
                if let Some(gpu_mesh) = self.gpu_mesh_cache.get(&node_id) {
                    gpu_node_ids.push(node_id);
                    gpu_calls.push(render_viewport::MeshDrawCall {
                        mesh: gpu_mesh,
                        model_matrix: node.world_matrix,
                        color: [1.0; 4],
                        material: [0.0; 4],
                        show_wireframe: false,
                        submesh_materials: &[],
                        texture_bind_group: None,
                    });
                } else {
                    all_meshes_cached = false;
                    break;
                }
            }
        }
        let gpu_picked_node = if all_meshes_cached && !gpu_calls.is_empty() {
            let items: Vec<(render_viewport::PickTargetId, &render_viewport::MeshDrawCall<'_>)> =
                gpu_calls
                    .iter()
                    .enumerate()
                    .filter_map(|(i, call)| {
                        render_viewport::PickTargetId::from_raw((i + 1) as u32)
                            .map(|id| (id, call))
                    })
                    .collect();
            self.renderer
                .pick_object_at(
                    self.surface_config.width,
                    self.surface_config.height,
                    x as u32,
                    y as u32,
                    self.camera.view_projection_matrix(),
                    &items,
                )
                .and_then(|id| gpu_node_ids.get(id.raw().saturating_sub(1) as usize).copied())
        } else {
            None
        };
        let used_gpu_mesh_pick = all_meshes_cached && !gpu_calls.is_empty();

        let mut closest_hit: Option<(NodeId, Option<FaceKey>, f32)> = None;
        for (node_id, node) in &self.scene.nodes {
            if !node.visible {
                continue;
            }
            if self.interaction_mode == InteractionMode::Pose
                && !matches!(node.data, NodeData::Joint { .. })
            {
                continue;
            }
            match &node.data {
                NodeData::Mesh { base_mesh, .. } => {
                    if used_gpu_mesh_pick {
                        if Some(node_id) == gpu_picked_node {
                            let hit_opt = base_mesh.raycast(&ray, &node.world_matrix);
                            let (fk, dist) = hit_opt
                                .map_or((None, f32::MAX * 0.5), |h| (Some(h.face_key), h.distance));
                            if closest_hit.is_none_or(|(_, _, d)| dist < d) {
                                closest_hit = Some((node_id, fk, dist));
                            }
                        }
                    } else if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                        if closest_hit.is_none_or(|(_, _, dist)| hit.distance < dist) {
                            closest_hit = Some((node_id, Some(hit.face_key), hit.distance));
                        }
                    }
                }
                NodeData::Light { .. } | NodeData::Camera { .. } => {
                    let pos = node.world_matrix.transform_point3(Vec3::ZERO);
                    let to_pos = pos - ray.origin;
                    let proj = to_pos.dot(ray.direction);
                    if proj > 0.0 {
                        let perp_dist_sq = to_pos.length_squared() - proj * proj;
                        if perp_dist_sq <= 0.45 * 0.45
                            && closest_hit.is_none_or(|(_, _, dist)| proj < dist)
                        {
                            closest_hit = Some((node_id, None, proj));
                        }
                    }
                }
                NodeData::Joint { length, radius } => {
                    let p_base = node.world_matrix.transform_point3(Vec3::ZERO);
                    let p_tip = node
                        .world_matrix
                        .transform_point3(Vec3::new(0.0, *length, 0.0));
                    for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
                        let pt = p_base * (1.0 - frac) + p_tip * frac;
                        let to_pt = pt - ray.origin;
                        let proj = to_pt.dot(ray.direction);
                        if proj > 0.0 {
                            let perp_dist_sq = to_pt.length_squared() - proj * proj;
                            let threshold = (radius * 1.5).max(0.25);
                            if perp_dist_sq <= threshold * threshold
                                && closest_hit.is_none_or(|(_, _, dist)| proj < dist)
                            {
                                closest_hit = Some((node_id, None, proj));
                            }
                        }
                    }
                }
                NodeData::Curve { spline, .. } => {
                    for pt in spline.sample(12) {
                        let world_pt = node.world_matrix.transform_point3(pt);
                        let to_pt = world_pt - ray.origin;
                        let proj = to_pt.dot(ray.direction);
                        if proj > 0.0 {
                            let perp_dist_sq = to_pt.length_squared() - proj * proj;
                            if perp_dist_sq <= 0.3 * 0.3
                                && closest_hit.is_none_or(|(_, _, dist)| proj < dist)
                            {
                                closest_hit = Some((node_id, None, proj));
                            }
                        }
                    }
                }
                NodeData::Transform => {
                    if let Some(handle) = &node.shared_geometry {
                        let (local_c, local_r) = handle.payload().bounding_sphere();
                        let center = node.world_matrix.transform_point3(local_c);
                        let radius = local_r * node.local_transform.scale.max_element().max(0.1);
                        let oc = ray.origin - center;
                        let b = oc.dot(ray.direction);
                        let c = oc.dot(oc) - radius * radius;
                        let disc = b * b - c;
                        if disc >= 0.0 {
                            let t = (-b - disc.sqrt()).max(0.0);
                            if t > 0.0 && closest_hit.is_none_or(|(_, _, dist)| t < dist) {
                                closest_hit = Some((node_id, None, t));
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some((node_id, face_key, _)) = closest_hit {
            if is_double_click && self.interaction_mode == InteractionMode::Object {
                self.selected_nodes.clear();
                self.selected_nodes.insert(node_id);
                self.selected_node = Some(node_id);
                self.interaction_mode = InteractionMode::Edit;
                self.selected_faces.clear();
                if let Some(fk) = face_key {
                    self.selected_faces.insert(fk);
                }
                return;
            }
            if self.shift_pressed {
                if self.selected_nodes.contains(&node_id) {
                    self.selected_nodes.remove(&node_id);
                    if self.selected_node == Some(node_id) {
                        self.selected_node = self.selected_nodes.iter().copied().next();
                    }
                } else {
                    self.selected_nodes.insert(node_id);
                    self.previous_selected_node = self.selected_node;
                    self.selected_node = Some(node_id);
                }
            } else {
                self.selected_nodes.clear();
                self.selected_nodes.insert(node_id);
                self.previous_selected_node = self.selected_node;
                self.selected_node = Some(node_id);
            }
            self.selected_faces.clear();
            if let Some(fk) = face_key {
                self.selected_faces.insert(fk);
            }
        }
    }
}
