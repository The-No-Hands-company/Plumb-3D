use crate::state::AppState;
use geo_kernel::{MeshletConfig, MeshletDag, MeshletDagBuilder, MeshletDagConfig};
use graph_engine::{NodeData, NodeId};
use render_viewport::GpuMeshletMesh;

/// Command that builds a Hierarchical Meshlet DAG (Nanite-style virtualized LOD) for a scene node
pub struct BuildMeshletDagCommand {
    node_id: NodeId,
    max_levels: usize,
    target_error_px: f32,
    previous_dag: Option<MeshletDag>,
    previous_gpu_mesh: Option<GpuMeshletMesh>,
    previous_enabled: bool,
}

impl BuildMeshletDagCommand {
    pub fn new(node_id: NodeId, max_levels: usize, target_error_px: f32) -> Self {
        Self {
            node_id,
            max_levels,
            target_error_px,
            previous_dag: None,
            previous_gpu_mesh: None,
            previous_enabled: false,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let node = state
            .scene
            .nodes
            .get(self.node_id)
            .ok_or_else(|| "Target node not found".to_string())?;

        let base_mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => return Err("Selected node is not a polygon mesh".to_string()),
        };

        let render_mesh = base_mesh.to_render_mesh(geo_kernel::ShadingMode::Flat);

        let config = MeshletDagConfig {
            meshlet_config: MeshletConfig {
                max_vertices: 64,
                max_triangles: 128,
            },
            max_levels: self.max_levels.clamp(2, 8),
            group_size: 4,
        };

        let dag = MeshletDagBuilder::build_from_mesh(&base_mesh, config);
        if dag.nodes.is_empty() {
            return Err("Failed to generate meshlet DAG: geometry has 0 clusters".into());
        }

        // Build GPU meshlet cache using level 0 base clusters
        let base_cluster_mesh = geo_kernel::MeshletClusterMesh {
            meshlets: dag
                .leaf_nodes
                .iter()
                .filter_map(|&lid| dag.get_node(lid).map(|n| n.meshlet.clone()))
                .collect(),
            total_triangles: dag.base_triangles,
            total_vertices: dag.base_vertices,
        };
        let gpu_mesh =
            GpuMeshletMesh::new(&state.renderer.device, &render_mesh, &base_cluster_mesh);

        self.previous_dag = state.meshlet_dag_cache.insert(self.node_id, dag);
        self.previous_gpu_mesh = state.meshlet_cache.insert(self.node_id, gpu_mesh);
        self.previous_enabled = state.enable_meshlet_pipeline;

        state.enable_meshlet_pipeline = true;
        state.meshlet_max_levels = self.max_levels;
        state.meshlet_target_error_px = self.target_error_px;

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev_dag) = self.previous_dag.take() {
            state.meshlet_dag_cache.insert(self.node_id, prev_dag);
        } else {
            state.meshlet_dag_cache.remove(&self.node_id);
        }

        if let Some(prev_gpu) = self.previous_gpu_mesh.take() {
            state.meshlet_cache.insert(self.node_id, prev_gpu);
        } else {
            state.meshlet_cache.remove(&self.node_id);
        }

        state.enable_meshlet_pipeline = self.previous_enabled;
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "Build Hierarchical Meshlet DAG"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::Primitives;

    #[test]
    fn test_meshlet_dag_builder_sphere_levels() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let config = MeshletDagConfig {
            meshlet_config: MeshletConfig {
                max_vertices: 32,
                max_triangles: 32,
            },
            max_levels: 4,
            group_size: 2,
        };
        let dag = MeshletDagBuilder::build_from_mesh(&sphere, config);
        assert!(!dag.nodes.is_empty());
        assert!(dag.level_count() >= 1);
        assert!(!dag.root_nodes.is_empty());
        assert!(!dag.leaf_nodes.is_empty());
    }

    #[test]
    fn test_meshlet_dag_command_metadata() {
        let cmd = BuildMeshletDagCommand::new(Default::default(), 5, 1.0);
        assert_eq!(cmd.name(), "Build Hierarchical Meshlet DAG");
        assert_eq!(cmd.max_levels, 5);
        assert_eq!(cmd.target_error_px, 1.0);
    }
}
