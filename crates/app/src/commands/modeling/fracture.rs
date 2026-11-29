use crate::state::AppState;
use geo_kernel::{VoronoiFractureConfig, VoronoiFractureEngine};
use graph_engine::{NodeData, NodeId, SceneNode};

/// Command that fractures a 3D solid mesh into Voronoi polyhedral shards with full undo/redo
pub struct VoronoiFractureCommand {
    target_node: NodeId,
    config: VoronoiFractureConfig,
    spawned_shard_ids: Vec<NodeId>,
    previous_visible: bool,
}

impl VoronoiFractureCommand {
    pub fn new(target_node: NodeId, config: VoronoiFractureConfig) -> Self {
        Self {
            target_node,
            config,
            spawned_shard_ids: Vec::new(),
            previous_visible: true,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let (base_mesh, node_name, transform) = {
            let node = state
                .scene
                .nodes
                .get(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;

            let mesh = match &node.data {
                NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
                _ => return Err("Selected node is not a polygon mesh".to_string()),
            };

            (mesh, node.name.clone(), node.local_transform)
        };

        let shards = VoronoiFractureEngine::fracture_to_shards(&base_mesh, self.config);
        if shards.is_empty() {
            return Err("Voronoi fracture produced 0 shards".to_string());
        }

        // Hide original node
        if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
            self.previous_visible = node.visible;
            node.visible = false;
        }

        // Spawn shard nodes into scene
        self.spawned_shard_ids.clear();
        for (i, shard_bmesh) in shards.into_iter().enumerate() {
            let shard_name = format!("{}_shard_{:02}", node_name, i + 1);
            let shard_node = SceneNode::new_mesh(shard_name, transform, shard_bmesh);
            let shard_id = state.scene.add_node(shard_node);
            self.spawned_shard_ids.push(shard_id);
        }

        if let Some(&first_shard) = self.spawned_shard_ids.first() {
            state.selected_node = Some(first_shard);
        }

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        for &shard_id in &self.spawned_shard_ids {
            state.scene.remove_node(shard_id);
        }
        self.spawned_shard_ids.clear();

        if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
            node.visible = self.previous_visible;
        }

        state.selected_node = Some(self.target_node);
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "3D Voronoi Solid Fracture"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::{Primitives, SeedDistribution};

    #[test]
    fn test_voronoi_fracture_command_lifecycle() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node = SceneNode::new_mesh("FractureCube", Transform::IDENTITY, cube);
        let target_node = scene.add_node(node);

        let config = VoronoiFractureConfig {
            cell_count: 4,
            distribution: SeedDistribution::Uniform,
            random_seed: 42,
            explosion_distance: 0.2,
        };

        let cmd = VoronoiFractureCommand::new(target_node, config);
        assert_eq!(cmd.name(), "3D Voronoi Solid Fracture");
        assert_eq!(cmd.config.cell_count, 4);
    }
}
