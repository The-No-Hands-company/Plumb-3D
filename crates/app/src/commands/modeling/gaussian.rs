use crate::state::AppState;
use geo_kernel::GaussianCloud;
use graph_engine::{NodeData, NodeId};
use render_viewport::GpuGaussianCloud;

/// Command to synthesize a 3D Gaussian Radiance Cloud from the active surface mesh
pub struct SynthesizeGaussianFromMeshCommand {
    target_node: NodeId,
    default_splat_radius: f32,
    previous_cloud: Option<GaussianCloud>,
}

impl SynthesizeGaussianFromMeshCommand {
    pub fn new(target_node: NodeId, default_splat_radius: f32) -> Self {
        Self {
            target_node,
            default_splat_radius,
            previous_cloud: None,
        }
    }

    pub fn name(&self) -> &str {
        "Synthesize 3D Gaussian Splats from Mesh"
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

        let new_cloud = GaussianCloud::from_mesh(&base_mesh, self.default_splat_radius);
        self.previous_cloud = state
            .active_gaussian_cloud
            .as_ref()
            .map(|c| c.cloud.clone());

        let mut gpu_cloud = GpuGaussianCloud::new(&state.renderer.device, new_cloud);
        gpu_cloud.upload(&state.renderer.device, &state.renderer.queue);
        state.active_gaussian_cloud = Some(gpu_cloud);
        state.show_gaussian_splats = true;

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = self.previous_cloud.take() {
            let mut gpu_cloud = GpuGaussianCloud::new(&state.renderer.device, prev);
            gpu_cloud.upload(&state.renderer.device, &state.renderer.queue);
            state.active_gaussian_cloud = Some(gpu_cloud);
        } else {
            state.active_gaussian_cloud = None;
        }
        Ok(())
    }
}

/// Command to import a 3D Gaussian Splat cloud from standard ASCII/binary PLY
pub struct ImportGaussianPlyCommand {
    ply_text: String,
    previous_cloud: Option<GaussianCloud>,
}

impl ImportGaussianPlyCommand {
    pub fn new(ply_text: String) -> Self {
        Self {
            ply_text,
            previous_cloud: None,
        }
    }

    pub fn name(&self) -> &str {
        "Import 3D Gaussian Splat PLY"
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let cloud = GaussianCloud::from_ply(&self.ply_text)?;
        self.previous_cloud = state
            .active_gaussian_cloud
            .as_ref()
            .map(|c| c.cloud.clone());

        let mut gpu_cloud = GpuGaussianCloud::new(&state.renderer.device, cloud);
        gpu_cloud.upload(&state.renderer.device, &state.renderer.queue);
        state.active_gaussian_cloud = Some(gpu_cloud);
        state.show_gaussian_splats = true;

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = self.previous_cloud.take() {
            let mut gpu_cloud = GpuGaussianCloud::new(&state.renderer.device, prev);
            gpu_cloud.upload(&state.renderer.device, &state.renderer.queue);
            state.active_gaussian_cloud = Some(gpu_cloud);
        } else {
            state.active_gaussian_cloud = None;
        }
        Ok(())
    }
}

/// Command to clear the active Gaussian Splat cloud
pub struct ClearGaussianCloudCommand {
    previous_cloud: Option<GaussianCloud>,
}

impl ClearGaussianCloudCommand {
    pub fn new() -> Self {
        Self {
            previous_cloud: None,
        }
    }

    pub fn name(&self) -> &str {
        "Clear 3D Gaussian Cloud"
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        self.previous_cloud = state
            .active_gaussian_cloud
            .as_ref()
            .map(|c| c.cloud.clone());
        state.active_gaussian_cloud = None;
        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = self.previous_cloud.take() {
            let mut gpu_cloud = GpuGaussianCloud::new(&state.renderer.device, prev);
            gpu_cloud.upload(&state.renderer.device, &state.renderer.queue);
            state.active_gaussian_cloud = Some(gpu_cloud);
        }
        Ok(())
    }
}

impl Default for ClearGaussianCloudCommand {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::vec3;
    use geo_kernel::GaussianSplat;

    #[test]
    fn test_gaussian_cloud_ply_import_command() {
        let mut cloud = GaussianCloud::new();
        cloud.splats.push(GaussianSplat {
            position: vec3(0.0, 1.0, 2.0),
            scale: vec3(0.05, 0.05, 0.05),
            rotation: [1.0, 0.0, 0.0, 0.0],
            opacity: 0.95,
            color: [0.9, 0.8, 0.7],
        });

        let ply = cloud.to_ply();
        assert!(ply.contains("element vertex 1"));
        let parsed = GaussianCloud::from_ply(&ply).expect("PLY parse failed");
        assert_eq!(parsed.splats.len(), 1);
        assert!((parsed.splats[0].position.y - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_gaussian_cloud_mesh_synthesis_logic() {
        let cube = geo_kernel::Primitives::create_cube(2.0);
        let cloud = GaussianCloud::from_mesh(&cube, 0.05);
        assert_eq!(cloud.splats.len(), cube.vertices.len());
        for s in &cloud.splats {
            assert!(s.opacity > 0.0);
            assert!(s.scale.x > 0.0);
        }
    }
}
