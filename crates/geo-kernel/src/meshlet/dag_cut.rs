use super::dag_types::{MeshletDag, MeshletDagCut};
use core_math::Vec3;
use std::collections::{HashMap, HashSet};

/// Camera view parameters needed for screen-space LOD evaluation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletViewParams {
    /// World-space camera eye position
    pub eye_pos: Vec3,
    /// Vertical field of view in radians (default: 45 degrees / ~0.785 rad)
    pub fov_y_rad: f32,
    /// Viewport render height in pixels
    pub viewport_height_px: f32,
    /// Target screen-space error threshold in pixels (default: 1.0 px; lower = sharper, higher = coarser)
    pub target_error_px: f32,
}

impl Default for MeshletViewParams {
    fn default() -> Self {
        Self {
            eye_pos: Vec3::new(0.0, 0.0, 5.0),
            fov_y_rad: 45.0f32.to_radians(),
            viewport_height_px: 1080.0,
            target_error_px: 1.0,
        }
    }
}

/// Evaluator that traverses the Hierarchical Meshlet DAG to select an optimal, crack-free cut
pub struct MeshletDagCutEvaluator;

impl MeshletDagCutEvaluator {
    /// Evaluates an active cut across the DAG for the given camera view parameters
    pub fn evaluate_cut(dag: &MeshletDag, view: &MeshletViewParams) -> MeshletDagCut {
        if dag.nodes.is_empty() {
            return MeshletDagCut::default();
        }

        let tan_half_fov = (view.fov_y_rad * 0.5).tan().max(1e-4);
        let tau = view.target_error_px.max(0.1);

        // Compute projected screen-space error for all nodes
        let mut screen_errors = Vec::with_capacity(dag.nodes.len());
        let mut parent_screen_errors = Vec::with_capacity(dag.nodes.len());

        for node in &dag.nodes {
            let err = Self::project_error(
                node.cluster_error,
                node.sphere_center(),
                node.sphere_radius(),
                view.eye_pos,
                view.viewport_height_px,
                tan_half_fov,
            );
            screen_errors.push(err);

            let p_err = if node.parents.is_empty() {
                f32::INFINITY
            } else {
                Self::project_error(
                    node.parent_error,
                    node.parent_sphere_center(),
                    node.parent_sphere_radius(),
                    view.eye_pos,
                    view.viewport_height_px,
                    tan_half_fov,
                )
            };
            parent_screen_errors.push(p_err);
        }

        // Top-down traversal starting from roots
        let mut selected_node_ids = Vec::new();
        let mut visited = HashSet::new();
        let mut queue = dag.root_nodes.clone();

        while let Some(nid) = queue.pop() {
            if visited.contains(&nid) {
                continue;
            }
            visited.insert(nid);

            let node = &dag.nodes[nid as usize];
            let self_err = screen_errors[nid as usize];
            let parent_err = parent_screen_errors[nid as usize];

            // If this node satisfies the LOD criterion (parent error > tau and self error <= tau),
            // OR if it is a leaf (level 0) and cannot be refined further, select it!
            if (parent_err > tau && self_err <= tau) || node.children.is_empty() {
                selected_node_ids.push(nid);
            } else {
                // Otherwise refine: traverse children into finer LOD levels
                for &child_id in &node.children {
                    queue.push(child_id);
                }
            }
        }

        // Deduplicate selected nodes and extract active clusters
        selected_node_ids.sort_unstable();
        selected_node_ids.dedup();

        let mut active_clusters = Vec::with_capacity(selected_node_ids.len());
        let mut active_triangles = 0;
        let mut active_vertices = 0;
        let mut level_map: HashMap<usize, usize> = HashMap::new();

        for &nid in &selected_node_ids {
            let node = &dag.nodes[nid as usize];
            active_clusters.push(node.meshlet.clone());
            active_triangles += node.triangle_count();
            active_vertices += node.vertex_count();
            *level_map.entry(node.level).or_default() += 1;
        }

        let mut level_distribution: Vec<(usize, usize)> = level_map.into_iter().collect();
        level_distribution.sort_by_key(|(lvl, _)| *lvl);

        let base_tri = dag.base_triangles.max(1);
        let reduction = if active_triangles < base_tri {
            (1.0 - (active_triangles as f32 / base_tri as f32)) * 100.0
        } else {
            0.0
        };

        MeshletDagCut {
            selected_node_ids,
            active_clusters,
            active_triangles,
            active_vertices,
            base_triangles: dag.base_triangles,
            reduction_percentage: reduction,
            level_distribution,
        }
    }

    /// Projects geometric object-space error (meters) to screen-space pixel error
    #[inline]
    pub fn project_error(
        geometric_error: f32,
        center: Vec3,
        radius: f32,
        eye: Vec3,
        viewport_height: f32,
        tan_half_fov: f32,
    ) -> f32 {
        if geometric_error == 0.0 {
            return 0.0;
        }
        if geometric_error.is_infinite() {
            return f32::INFINITY;
        }

        let dist = (center - eye).length() - radius;
        let d = dist.max(0.001);

        (geometric_error * viewport_height) / (2.0 * d * tan_half_fov)
    }
}
