use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use geo_kernel::openvdb::{mesh_to_level_set, LevelSetConfig};

/// Converts a polygonal `Mesh` into a sparse narrow-band level-set `VdbGrid` volume.
#[derive(Debug, Clone)]
pub struct MeshToVolumeNode {
    pub voxel_size: f32,
    pub half_width: f32,
}

impl Default for MeshToVolumeNode {
    fn default() -> Self {
        Self {
            voxel_size: 0.1,
            half_width: 3.0,
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for MeshToVolumeNode {}
impl GeoNodeOp for MeshToVolumeNode {
    fn name(&self) -> &str {
        "Mesh to Volume"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Voxel Size", self.voxel_size),
            NodeSocket::float("Half Width", self.half_width),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::volume("Volume")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![SocketValue::Volume(None)]);
        };
        let voxel_size = inputs
            .get(1)
            .map(SocketValue::as_float)
            .unwrap_or(self.voxel_size)
            .clamp(0.005, 5.0);
        let half_width = inputs
            .get(2)
            .map(SocketValue::as_float)
            .unwrap_or(self.half_width)
            .clamp(1.0, 16.0);
        let grid = mesh_to_level_set(
            mesh,
            LevelSetConfig {
                voxel_size,
                half_width_voxels: half_width,
            },
        );
        Ok(vec![SocketValue::Volume(Some(grid))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::{DistributePointsInVolumeNode, VolumeToMeshNode};
    use geo_kernel::Primitives;

    #[test]
    fn test_mesh_to_volume_and_volume_to_mesh_roundtrip() {
        let cube = Primitives::create_cube(2.0);
        let vol_out = MeshToVolumeNode {
            voxel_size: 0.2,
            half_width: 3.0,
        }
        .execute(&[SocketValue::Geometry(Some(cube))])
        .expect("mesh_to_volume");
        let grid = vol_out[0].as_volume().expect("VdbGrid output");
        assert!(grid.active_voxel_count() > 0);

        let pts_out = DistributePointsInVolumeNode
            .execute(&[vol_out[0].clone(), SocketValue::Int(64), SocketValue::Int(7)])
            .expect("distribute_points_in_volume");
        let pts = pts_out[0].as_points().expect("points");
        assert!(!pts.is_empty());

        let mesh_out = VolumeToMeshNode::default()
            .execute(&[vol_out[0].clone()])
            .expect("volume_to_mesh");
        let out_mesh = mesh_out[0].as_geometry().expect("extracted mesh");
        assert!(!out_mesh.faces.is_empty());
    }
}
