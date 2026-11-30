//! Discrete Differential Geometry & Keenan Crane Geodesic Heat Commands
//!
//! Provides undoable command executions for exact surface geodesic distance evaluation,
//! heatmap visualization, and mean curvature flow surface smoothing.

use crate::state::AppState;
use geo_kernel::{GeodesicHeatSolver, MeanCurvatureFlow, Mesh, VertexKey};
use graph_engine::{NodeData, NodeId};

/// Command that computes exact surface geodesic distances from a set of source vertices
/// and visualizes the distance field as a DCC heatmap.
pub struct GeodesicHeatCommand {
    target_node: NodeId,
    source_keys: Vec<VertexKey>,
    time_step_multiplier: f32,
    previous_mesh: Option<Mesh>,
}

impl GeodesicHeatCommand {
    pub fn new(
        target_node: NodeId,
        source_keys: Vec<VertexKey>,
        time_step_multiplier: f32,
    ) -> Self {
        Self {
            target_node,
            source_keys,
            time_step_multiplier,
            previous_mesh: None,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let node = state
            .scene
            .nodes
            .get_mut(self.target_node)
            .ok_or_else(|| "Target node not found".to_string())?;

        let mesh = match &mut node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err("Target node is not a polygon mesh".to_string()),
        };

        if self.previous_mesh.is_none() {
            self.previous_mesh = Some(mesh.clone());
        }

        // If no explicit source keys were passed, pick the first vertex or currently selected vertices
        let sources = if !self.source_keys.is_empty() {
            self.source_keys.clone()
        } else if let Some(first_vk) = mesh.vertices.keys().next() {
            vec![first_vk]
        } else {
            return Err("Mesh has no vertices to compute geodesic distances".to_string());
        };

        let result =
            GeodesicHeatSolver::compute_distances(mesh, &sources, self.time_step_multiplier)?;
        let max_d = result.max_distance.max(1e-5);

        let weights = geo_kernel::CotangentWeights::build(mesh)?;
        for (vk, &idx) in &weights.key_to_idx {
            let dist = result.distances[idx];
            let norm_weight = (dist / max_d).clamp(0.0, 1.0);
            if let Some(v) = mesh.vertices.get_mut(*vk) {
                v.color = Mesh::weight_to_heatmap_rgb(norm_weight);
            }
        }

        mesh.update_normals();
        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = &self.previous_mesh {
            let node = state
                .scene
                .nodes
                .get_mut(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;

            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                *base_mesh = prev.clone();
            }
        }
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "Compute Geodesic Distances (Heat Method)"
    }
}

/// Command that applies iterative Mean Curvature Flow smoothing to a mesh.
pub struct MeanCurvatureSmoothCommand {
    target_node: NodeId,
    iterations: usize,
    step_lambda: f32,
    preserve_volume: bool,
    previous_mesh: Option<Mesh>,
}

impl MeanCurvatureSmoothCommand {
    pub fn new(
        target_node: NodeId,
        iterations: usize,
        step_lambda: f32,
        preserve_volume: bool,
    ) -> Self {
        Self {
            target_node,
            iterations,
            step_lambda,
            preserve_volume,
            previous_mesh: None,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let node = state
            .scene
            .nodes
            .get_mut(self.target_node)
            .ok_or_else(|| "Target node not found".to_string())?;

        let mesh = match &mut node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err("Target node is not a polygon mesh".to_string()),
        };

        if self.previous_mesh.is_none() {
            self.previous_mesh = Some(mesh.clone());
        }

        MeanCurvatureFlow::smooth(
            mesh,
            self.iterations,
            self.step_lambda,
            self.preserve_volume,
        )?;
        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = &self.previous_mesh {
            let node = state
                .scene
                .nodes
                .get_mut(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;

            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                *base_mesh = prev.clone();
            }
        }
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "Mean Curvature Flow Smoothing"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::primitives::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_geodesic_heat_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let node_id = scene.add_node(SceneNode::new_mesh("Sphere", Transform::IDENTITY, sphere));

        let cmd = GeodesicHeatCommand::new(node_id, Vec::new(), 1.0);
        assert_eq!(cmd.name(), "Compute Geodesic Distances (Heat Method)");
    }

    #[test]
    fn test_mean_curvature_smooth_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node_id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, cube));

        let cmd = MeanCurvatureSmoothCommand::new(node_id, 2, 0.05, true);
        assert_eq!(cmd.name(), "Mean Curvature Flow Smoothing");
    }
}
