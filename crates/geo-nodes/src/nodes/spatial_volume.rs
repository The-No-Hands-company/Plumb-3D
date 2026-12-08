use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use geo_kernel::mesh_bvh::MeshBvh;

/// Evaluates closest-point distance from each vertex of `Geometry` to `Target` via `MeshBvh`.
#[derive(Debug, Clone)]
pub struct GeometryProximityNode;

impl crate::nodes::traits::sealed::Sealed for GeometryProximityNode {}
impl GeoNodeOp for GeometryProximityNode {
    fn name(&self) -> &str {
        "Geometry Proximity"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::geometry("Target"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Distance"),
            NodeSocket::geometry("Geometry"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(src) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![
                SocketValue::Field(AttributeContainer::new_float(
                    "distance",
                    AttributeDomain::Point,
                    Vec::new(),
                )),
                SocketValue::Geometry(None),
            ]);
        };
        let target = inputs.get(1).and_then(|v| v.as_geometry()).unwrap_or(src);
        let bvh = MeshBvh::build(target);
        let mut distances = Vec::with_capacity(src.vertices.len());
        for (_, v) in &src.vertices {
            let d = bvh
                .closest_point_local(v.position)
                .map(|(pt, _, _)| (pt - v.position).length())
                .unwrap_or(0.0);
            distances.push(d);
        }
        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float(
                "distance",
                AttributeDomain::Point,
                distances,
            )),
            SocketValue::Geometry(Some(src.clone())),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Converts a mesh into a voxel SDF grid and extracts an isosurface `Mesh` via Marching Cubes.
#[derive(Debug, Clone)]
pub struct VolumeToMeshNode {
    pub resolution: i64,
}

impl Default for VolumeToMeshNode {
    fn default() -> Self {
        Self { resolution: 24 }
    }
}

impl crate::nodes::traits::sealed::Sealed for VolumeToMeshNode {}
impl GeoNodeOp for VolumeToMeshNode {
    fn name(&self) -> &str {
        "Volume to Mesh"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Resolution", self.resolution),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let res = inputs
            .get(1)
            .map(|v| v.as_int())
            .unwrap_or(self.resolution)
            .clamp(8, 128) as u32;
        let remeshed = mesh.sculpt_voxel_remesh(res);
        Ok(vec![SocketValue::Geometry(Some(remeshed))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_geometry_proximity_node_when_offset_mesh_should_measure_positive_distance() {
        let a = Primitives::create_cube(1.0);
        let mut b = Primitives::create_cube(1.0);
        for v in b.vertices.values_mut() {
            v.position.x += 5.0;
        }
        let out = GeometryProximityNode
            .execute(&[
                SocketValue::Geometry(Some(a)),
                SocketValue::Geometry(Some(b)),
            ])
            .expect("proximity execute");
        let dists = match &out[0] {
            SocketValue::Field(attr) => match &attr.data {
                AttributeData::Float(v) => v,
                _ => panic!("expected Float attribute data"),
            },
            _ => panic!("expected Field output"),
        };
        assert!(!dists.is_empty());
        assert!(dists.iter().all(|&d| d >= 3.9));
    }

    #[test]
    fn test_volume_to_mesh_node_when_cube_should_extract_voxel_surface() {
        let cube = Primitives::create_cube(2.0);
        let out = VolumeToMeshNode::default()
            .execute(&[SocketValue::Geometry(Some(cube)), SocketValue::Int(12)])
            .expect("volume to mesh execute");
        let remeshed = out[0].as_geometry().expect("geometry output");
        assert!(!remeshed.faces.is_empty());
    }
}
