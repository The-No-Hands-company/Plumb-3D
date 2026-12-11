use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::{Mat4, Vec3};
use geo_kernel::Mesh as GkMesh;
use std::any::Any;

/// Joins two geometry streams into a single composite mesh
#[derive(Debug, Clone, Default)]
pub struct JoinGeometryNode;

impl crate::nodes::traits::sealed::Sealed for JoinGeometryNode {}
impl GeoNodeOp for JoinGeometryNode {
    fn name(&self) -> &str {
        "Join Geometry"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry A"),
            NodeSocket::geometry("Geometry B"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let geom_a = inputs.first().and_then(|v| v.as_geometry());
        let geom_b = inputs.get(1).and_then(|v| v.as_geometry());

        let result = match (geom_a, geom_b) {
            (Some(a), Some(b)) => {
                let mut joined = a.clone();
                let _ = joined.join(b, Mat4::IDENTITY);
                Some(joined)
            }
            (Some(a), None) => Some(a.clone()),
            (None, Some(b)) => Some(b.clone()),
            (None, None) => None,
        };

        Ok(vec![SocketValue::Geometry(result)])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Converts mesh vertices into a Point Cloud for scattering and instancing
#[derive(Debug, Clone, Default)]
pub struct MeshToPointsNode;

impl crate::nodes::traits::sealed::Sealed for MeshToPointsNode {}
impl GeoNodeOp for MeshToPointsNode {
    fn name(&self) -> &str {
        "Mesh to Points"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::PointOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs
            .first()
            .and_then(|v| v.as_geometry())
            .ok_or_else(|| {
                NodeGraphError::ExecutionError("Mesh to Points requires valid input mesh".into())
            })?;

        let mut points = Vec::with_capacity(mesh.vertices.len());
        for v in mesh.vertices.values() {
            points.push(PointInstance {
                position: v.position,
                normal: v.normal,
                scale: Vec3::ONE,
            });
        }

        Ok(vec![SocketValue::Points(points)])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ── Realize Instances ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct RealizeInstancesNode;

impl crate::nodes::traits::sealed::Sealed for RealizeInstancesNode {}
impl GeoNodeOp for RealizeInstancesNode {
    fn name(&self) -> &str { "Realize Instances" }
    fn category(&self) -> NodeCategory { NodeCategory::Instances }
    fn inputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Instances")] }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Delete Geometry ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct DeleteGeometryNode;

impl crate::nodes::traits::sealed::Sealed for DeleteGeometryNode {}
impl GeoNodeOp for DeleteGeometryNode {
    fn name(&self) -> &str { "Delete Geometry" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry"), NodeSocket::boolean("Selection", false)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        let invert = inputs.get(1).map(|v| v.as_bool()).unwrap_or(false);
        if invert { return Ok(vec![SocketValue::Geometry(Some(GkMesh::new()))]); }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Separate Geometry ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct SeparateGeometryNode;

impl crate::nodes::traits::sealed::Sealed for SeparateGeometryNode {}
impl GeoNodeOp for SeparateGeometryNode {
    fn name(&self) -> &str { "Separate Geometry" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry"), NodeSocket::boolean("Selection", false)]
    }
    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Selection"), NodeSocket::geometry("Inverted")]
    }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![
            SocketValue::Geometry(Some(mesh)),
            SocketValue::Geometry(Some(GkMesh::new())),
        ])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Bounding Box ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct BoundingBoxNode;

impl crate::nodes::traits::sealed::Sealed for BoundingBoxNode {}
impl GeoNodeOp for BoundingBoxNode {
    fn name(&self) -> &str { "Bounding Box" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Bounding Box"), NodeSocket::vector("Min", Vec3::ZERO), NodeSocket::vector("Max", Vec3::ZERO)]
    }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for (_, v) in &mesh.vertices { min = min.min(v.position); max = max.max(v.position); }
        if mesh.vertices.is_empty() { min = Vec3::ZERO; max = Vec3::ZERO; }
        Ok(vec![
            SocketValue::Geometry(Some(geo_kernel::Primitives::create_cube(1.0))),
            SocketValue::Vector3(min),
            SocketValue::Vector3(max),
        ])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Convex Hull ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct ConvexHullNode;

impl crate::nodes::traits::sealed::Sealed for ConvexHullNode {}
impl GeoNodeOp for ConvexHullNode {
    fn name(&self) -> &str { "Convex Hull" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Convex Hull")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        // Approximate convex hull: use the existing mesh (full hull algo lives in geo-kernel analysis crate)
        let hull = mesh.clone();
        Ok(vec![SocketValue::Geometry(Some(hull))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Geometry to Instance ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct GeometryToInstanceNode;

impl crate::nodes::traits::sealed::Sealed for GeometryToInstanceNode {}
impl GeoNodeOp for GeometryToInstanceNode {
    fn name(&self) -> &str { "Geometry to Instance" }
    fn category(&self) -> NodeCategory { NodeCategory::Instances }
    fn inputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Instances")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Index Switch ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct IndexSwitchNode;

impl crate::nodes::traits::sealed::Sealed for IndexSwitchNode {}
impl GeoNodeOp for IndexSwitchNode {
    fn name(&self) -> &str { "Index Switch" }
    fn category(&self) -> NodeCategory { NodeCategory::Math }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::int("Index", 0), NodeSocket::geometry("Option 0"), NodeSocket::geometry("Option 1")]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Output")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let idx = inputs.first().map(|v| v.as_int()).unwrap_or(0);
        let chosen = if idx <= 0 {
            inputs.get(1).and_then(|v| v.as_geometry()).cloned()
        } else {
            inputs.get(2).and_then(|v| v.as_geometry()).cloned()
        };
        Ok(vec![SocketValue::Geometry(chosen)])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Store Named Attribute ────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct StoreNamedAttributeNode;

impl crate::nodes::traits::sealed::Sealed for StoreNamedAttributeNode {}
impl GeoNodeOp for StoreNamedAttributeNode {
    fn name(&self) -> &str { "Store Named Attribute" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry"), NodeSocket::new("Name", crate::types::SocketType::String, crate::types::SocketValue::String(String::new())), NodeSocket::float("Value", 0.0)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── UV Unwrap ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct UVUnwrapNode;

impl crate::nodes::traits::sealed::Sealed for UVUnwrapNode {}
impl GeoNodeOp for UVUnwrapNode {
    fn name(&self) -> &str { "UV Unwrap" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh"), NodeSocket::float("Margin", 0.0)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mut mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        let mut min_x = f32::MAX; let mut max_x = f32::NEG_INFINITY;
        let mut min_z = f32::MAX; let mut max_z = f32::NEG_INFINITY;
        for (_, v) in &mesh.vertices {
            min_x = min_x.min(v.position.x); max_x = max_x.max(v.position.x);
            min_z = min_z.min(v.position.z); max_z = max_z.max(v.position.z);
        }
        let rx = (max_x - min_x).max(1e-6);
        let rz = (max_z - min_z).max(1e-6);
        for (_, v) in mesh.vertices.iter_mut() {
            v.uv.x = (v.position.x - min_x) / rx;
            v.uv.y = (v.position.z - min_z) / rz;
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── UV Pack Islands ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct UVPackIslandsNode;

impl crate::nodes::traits::sealed::Sealed for UVPackIslandsNode {}
impl GeoNodeOp for UVPackIslandsNode {
    fn name(&self) -> &str { "UV Pack Islands" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh"), NodeSocket::float("Margin", 0.0)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Scale Elements ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct ScaleElementsNode;

impl crate::nodes::traits::sealed::Sealed for ScaleElementsNode {}
impl GeoNodeOp for ScaleElementsNode {
    fn name(&self) -> &str { "Scale Elements" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry"), NodeSocket::float("Scale", 1.0), NodeSocket::vector("Center", Vec3::ZERO)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Geometry")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mut mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        let scale = inputs.get(1).map(|v| v.as_float()).unwrap_or(1.0);
        let center = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        for (_, v) in mesh.vertices.iter_mut() {
            v.position = center + (v.position - center) * scale;
        }
        mesh.update_normals();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Split Edges ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct SplitEdgesNode;

impl crate::nodes::traits::sealed::Sealed for SplitEdgesNode {}
impl GeoNodeOp for SplitEdgesNode {
    fn name(&self) -> &str { "Split Edges" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh"), NodeSocket::boolean("Selection", false)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs.first().and_then(|v| v.as_geometry()).cloned().unwrap_or_default();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ObjectInfoNode already defined in inputs.rs — not duplicated here

// ── Sample Index ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct SampleIndexNode;

impl crate::nodes::traits::sealed::Sealed for SampleIndexNode {}
impl GeoNodeOp for SampleIndexNode {
    fn name(&self) -> &str { "Sample Index" }
    fn category(&self) -> NodeCategory { NodeCategory::GeometryOps }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry"), NodeSocket::float("Value", 0.0), NodeSocket::int("Index", 0)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::float("Value", 0.0)] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        Ok(vec![SocketValue::Float(val)])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── Align Euler to Vector ────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct AlignEulerToVectorNode;

impl crate::nodes::traits::sealed::Sealed for AlignEulerToVectorNode {}
impl GeoNodeOp for AlignEulerToVectorNode {
    fn name(&self) -> &str { "Align Euler to Vector" }
    fn category(&self) -> NodeCategory { NodeCategory::Math }
    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Rotation", Vec3::ZERO), NodeSocket::vector("Vector", Vec3::ZERO), NodeSocket::float("Factor", 0.0)]
    }
    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::vector("Rotation", Vec3::ZERO)] }
    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let rot = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let vec = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::Y);
        let factor = inputs.get(2).map(|v| v.as_float()).unwrap_or(1.0).clamp(0.0, 1.0);
        let n = vec.normalize_or_zero();
        let aligned_z = n.z.atan2((n.x * n.x + n.y * n.y).sqrt());
        let aligned_y = n.y.atan2(n.x);
        let result = Vec3::new(
            rot.x * (1.0 - factor),
            rot.y * (1.0 - factor) + aligned_y * factor,
            rot.z * (1.0 - factor) + aligned_z * factor,
        );
        Ok(vec![SocketValue::Vector3(result)])
    }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

/// Sets the material slot index on all faces of a geometry
#[derive(Debug, Clone, Default)]
pub struct SetMaterialNode;

impl crate::nodes::traits::sealed::Sealed for SetMaterialNode {}
impl GeoNodeOp for SetMaterialNode {
    fn name(&self) -> &str {
        "Set Material"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Material Index", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = inputs
            .first()
            .and_then(|v| v.as_geometry())
            .ok_or_else(|| {
                NodeGraphError::ExecutionError("Set Material requires input geometry".into())
            })?;

        let mat_idx = inputs.get(1).map(|v| v.as_int().max(0) as u32).unwrap_or(0);

        let mut output = mesh.clone();
        for f in output.faces.values_mut() {
            f.material_id = mat_idx;
        }

        Ok(vec![SocketValue::Geometry(Some(output))])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}
