use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::{EulerRot, Quat, Transform, Vec3};
use geo_kernel::{
    decimate_mesh, BevelModifier, BooleanOp, CatmullClarkModifier, MirrorAxis, MirrorModifier,
    Modifier, SolidifyModifier,
};

#[derive(Debug, Clone)]
pub struct TransformGeometryNode;

impl crate::nodes::traits::sealed::Sealed for TransformGeometryNode {}
impl GeoNodeOp for TransformGeometryNode {
    fn name(&self) -> &str {
        "Transform Geometry"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::vector("Translation", Vec3::ZERO),
            NodeSocket::vector("Rotation", Vec3::ZERO),
            NodeSocket::vector("Scale", Vec3::ONE),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let trans = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let rot_deg = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let scale = inputs.get(3).map(|v| v.as_vec3()).unwrap_or(Vec3::ONE);

        let rot = Quat::from_euler(
            EulerRot::YXZ,
            rot_deg.y.to_radians(),
            rot_deg.x.to_radians(),
            rot_deg.z.to_radians(),
        );

        let transform = Transform {
            translation: trans,
            rotation: rot,
            scale,
        };
        let mat = transform.to_matrix();

        for v in mesh.vertices.values_mut() {
            v.position = mat.transform_point3(v.position);
        }
        mesh.update_normals();

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct SubdivideNode;

impl crate::nodes::traits::sealed::Sealed for SubdivideNode {}
impl GeoNodeOp for SubdivideNode {
    fn name(&self) -> &str {
        "Subdivide"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Level", 1),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let levels = inputs.get(1).map(|v| v.as_int()).unwrap_or(1).clamp(1, 4) as u32;
        let modifier = CatmullClarkModifier::new(levels);
        let mesh = modifier
            .apply(&mesh)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct ExtrudeNode;

impl crate::nodes::traits::sealed::Sealed for ExtrudeNode {}
impl GeoNodeOp for ExtrudeNode {
    fn name(&self) -> &str {
        "Extrude Mesh"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Offset", 0.5),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let offset = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.5);
        let faces: Vec<_> = mesh.faces.keys().collect();

        for fk in faces {
            let _ = mesh.extrude_face(fk, offset);
        }
        mesh.update_normals();

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct BooleanNode;

impl crate::nodes::traits::sealed::Sealed for BooleanNode {}
impl GeoNodeOp for BooleanNode {
    fn name(&self) -> &str {
        "Boolean"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Mesh A"),
            NodeSocket::geometry("Mesh B"),
            NodeSocket::int("Operation (0:Diff, 1:Union, 2:Intersect)", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh_a) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let Some(mesh_b) = inputs.get(1).and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(Some(mesh_a.clone()))]);
        };

        let op_code = inputs.get(2).map(|v| v.as_int()).unwrap_or(0);
        let op = match op_code {
            1 => BooleanOp::Union,
            2 => BooleanOp::Intersection,
            _ => BooleanOp::Difference,
        };

        let res = mesh_a
            .boolean(mesh_b, op)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct SolidifyNode;

impl crate::nodes::traits::sealed::Sealed for SolidifyNode {}
impl GeoNodeOp for SolidifyNode {
    fn name(&self) -> &str {
        "Solidify"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Thickness", 0.2),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let thickness = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.2);
        let modifier = SolidifyModifier::new(thickness);
        let res = modifier
            .apply(mesh)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct DecimateNode;

impl crate::nodes::traits::sealed::Sealed for DecimateNode {}
impl GeoNodeOp for DecimateNode {
    fn name(&self) -> &str {
        "Decimate (QEM)"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Ratio", 0.5),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let ratio = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.5)
            .clamp(0.01, 1.0);
        let res = decimate_mesh(mesh, ratio)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct WeldNode;

impl crate::nodes::traits::sealed::Sealed for WeldNode {}
impl GeoNodeOp for WeldNode {
    fn name(&self) -> &str {
        "Merge by Distance"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Distance", 0.001),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let dist = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.001)
            .max(1e-5);
        let res = mesh
            .weld_vertices_by_distance(dist)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct VoxelRemeshNode;

impl crate::nodes::traits::sealed::Sealed for VoxelRemeshNode {}
impl GeoNodeOp for VoxelRemeshNode {
    fn name(&self) -> &str {
        "Voxel Remesh (DynaMesh)"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Voxel Size", 0.1),
            NodeSocket::int("Smooth Iterations", 2),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let voxel_size = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.1)
            .clamp(0.01, 2.0);
        let smooth_iters = inputs.get(2).map(|v| v.as_int()).unwrap_or(2).clamp(0, 10) as usize;

        let mut remeshed = mesh
            .voxel_remesh(voxel_size)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        if smooth_iters > 0 {
            let all_verts: Vec<_> = remeshed.vertices.keys().collect();
            let _ = remeshed.relax_vertices(&all_verts, smooth_iters, 0.25);
        }

        Ok(vec![SocketValue::Geometry(Some(remeshed))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct MirrorNode;

impl crate::nodes::traits::sealed::Sealed for MirrorNode {}
impl GeoNodeOp for MirrorNode {
    fn name(&self) -> &str {
        "Mirror Geometry"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Axis (0:X, 1:Y, 2:Z)", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let axis_code = inputs.get(1).map(|v| v.as_int()).unwrap_or(0);
        let axis = match axis_code {
            1 => MirrorAxis::Y,
            2 => MirrorAxis::Z,
            _ => MirrorAxis::X,
        };

        let modifier = MirrorModifier::new(axis);
        let res = modifier
            .apply(mesh)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct BevelNode;

impl crate::nodes::traits::sealed::Sealed for BevelNode {}
impl GeoNodeOp for BevelNode {
    fn name(&self) -> &str {
        "Bevel Geometry"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Offset", 0.05),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let offset = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.05)
            .max(0.001);
        let modifier = BevelModifier::new(offset);
        let res = modifier
            .apply(mesh)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(res))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// BVH-accelerated raycast node querying `Target Geometry` along `Direction` from `Origin`.
#[derive(Debug, Clone)]
pub struct RaycastNode;

impl crate::nodes::traits::sealed::Sealed for RaycastNode {}
impl GeoNodeOp for RaycastNode {
    fn name(&self) -> &str {
        "Raycast"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Target Geometry"),
            NodeSocket::vector("Origin", Vec3::new(0.0, 5.0, 0.0)),
            NodeSocket::vector("Direction", Vec3::NEG_Y),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::boolean("Is Hit", false),
            NodeSocket::vector("Hit Position", Vec3::ZERO),
            NodeSocket::vector("Hit Normal", Vec3::Y),
            NodeSocket::float("Hit Distance", 0.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![
                SocketValue::Boolean(false),
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::Y),
                SocketValue::Float(0.0),
            ]);
        };
        let origin = inputs.get(1).map(SocketValue::as_vec3).unwrap_or(Vec3::new(0.0, 5.0, 0.0));
        let dir = inputs
            .get(2)
            .map(SocketValue::as_vec3)
            .unwrap_or(Vec3::NEG_Y)
            .normalize_or_zero();
        if dir.length_squared() < 1e-6 {
            return Ok(vec![
                SocketValue::Boolean(false),
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::Y),
                SocketValue::Float(0.0),
            ]);
        }

        let bvh = geo_kernel::mesh_bvh::MeshBvh::build(mesh);
        if let Some((t, normal, _fk)) = bvh.raycast_local(origin, dir, false) {
            Ok(vec![
                SocketValue::Boolean(true),
                SocketValue::Vector3(origin + dir * t),
                SocketValue::Vector3(normal),
                SocketValue::Float(t),
            ])
        } else {
            Ok(vec![
                SocketValue::Boolean(false),
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::Y),
                SocketValue::Float(0.0),
            ])
        }
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Converts each face centroid into a dual vertex and connects centroids around each
/// original vertex (`Dual Mesh`).
#[derive(Debug, Clone)]
pub struct DualMeshNode;

impl crate::nodes::traits::sealed::Sealed for DualMeshNode {}
impl GeoNodeOp for DualMeshNode {
    fn name(&self) -> &str {
        "Dual Mesh"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Dual Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let mut dual = geo_kernel::Mesh::new();
        let mut face_dual_vk = std::collections::HashMap::with_capacity(mesh.faces.len());
        for fk in mesh.faces.keys() {
            let fverts = mesh.face_vertices(fk);
            if fverts.is_empty() {
                continue;
            }
            let centroid = fverts
                .iter()
                .filter_map(|&vk| mesh.vertices.get(vk).map(|v| v.position))
                .fold(Vec3::ZERO, |acc, p| acc + p)
                / (fverts.len() as f32);
            face_dual_vk.insert(fk, dual.add_vertex(centroid));
        }

        for vk in mesh.vertices.keys() {
            let faces = mesh.vertex_faces(vk);
            if faces.len() < 3 {
                continue;
            }
            let dual_verts: Vec<_> = faces
                .into_iter()
                .filter_map(|fk| face_dual_vk.get(&fk).copied())
                .collect();
            if dual_verts.len() >= 3 {
                let _ = dual.add_face(&dual_verts);
            }
        }
        dual.update_normals();
        Ok(vec![SocketValue::Geometry(Some(dual))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raycast_node_when_ray_hits_cube_should_return_hit_distance() {
        let cube = geo_kernel::Primitives::create_cube(2.0);
        let node = RaycastNode;
        let out = node
            .execute(&[
                SocketValue::Geometry(Some(cube)),
                SocketValue::Vector3(Vec3::new(0.0, 5.0, 0.0)),
                SocketValue::Vector3(Vec3::NEG_Y),
            ])
            .expect("raycast execute");
        assert!(out[0].as_bool());
        assert!((out[3].as_float() - 4.0).abs() < 1e-3);
    }
}
