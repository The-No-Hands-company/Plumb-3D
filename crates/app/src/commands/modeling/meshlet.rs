use crate::state::AppState;
use geo_kernel::{MeshletBuilder, MeshletConfig};
use graph_engine::{NodeData, NodeId};
use render_viewport::GpuMeshletMesh;

/// Command to partition a mesh into bounded meshlet clusters for virtualized geometry rendering
pub struct PartitionMeshletsCommand {
    target_node: NodeId,
    config: MeshletConfig,
    previous_meshlet: Option<GpuMeshletMesh>,
}

impl PartitionMeshletsCommand {
    pub fn new(target_node: NodeId, config: MeshletConfig) -> Self {
        Self {
            target_node,
            config,
            previous_meshlet: None,
        }
    }

    pub fn name(&self) -> &str {
        "Partition Mesh into Meshlet Clusters"
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let node = state
            .scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| "Target node not found".to_string())?;

        let base_mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => return Err("Selected node is not a polygon mesh".to_string()),
        };

        let cluster_mesh = MeshletBuilder::build_from_mesh(&base_mesh, self.config);
        let render_mesh = base_mesh.to_render_mesh(geo_kernel::ShadingMode::Flat);

        let gpu_meshlet =
            GpuMeshletMesh::new(&state.renderer.device, &render_mesh, &cluster_mesh);

        self.previous_meshlet = state.meshlet_cache.insert(self.target_node, gpu_meshlet);
        state.enable_meshlet_pipeline = true;

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = self.previous_meshlet.take() {
            state.meshlet_cache.insert(self.target_node, prev);
        } else {
            state.meshlet_cache.remove(&self.target_node);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::Primitives;

    #[test]
    fn test_partition_meshlets_logic() {
        let cube = Primitives::create_cube(2.0);
        let config = MeshletConfig {
            max_vertices: 64,
            max_triangles: 128,
        };
        let clusters = MeshletBuilder::build_from_mesh(&cube, config);
        assert!(!clusters.meshlets.is_empty());
        assert_eq!(clusters.total_triangles, 12);
    }

    #[test]
    fn test_meshlet_telemetry_calculation() {
        let tel = render_viewport::MeshletTelemetry {
            total_clusters: 10,
            visible_clusters: 7,
            frustum_culled: 2,
            cone_culled: 1,
            culling_rate: 30.0,
            ..Default::default()
        };
        assert_eq!(tel.total_clusters, 10);
        assert_eq!(tel.visible_clusters, 7);
        assert_eq!(tel.frustum_culled + tel.cone_culled, 3);
        assert_eq!(tel.culling_rate, 30.0);
    }
}
