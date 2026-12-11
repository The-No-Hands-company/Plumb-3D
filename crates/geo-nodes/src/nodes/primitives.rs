use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use geo_kernel::Primitives;

#[derive(Debug, Clone)]
pub struct CubeNode;

impl crate::nodes::traits::sealed::Sealed for CubeNode {}
impl GeoNodeOp for CubeNode {
    fn name(&self) -> &str {
        "Cube"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Size", 2.0)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let size = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(2.0)
            .max(0.01);
        let mesh = Primitives::create_cube(size);
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct SphereNode;

impl crate::nodes::traits::sealed::Sealed for SphereNode {}
impl GeoNodeOp for SphereNode {
    fn name(&self) -> &str {
        "UV Sphere"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::int("Rings", 16),
            NodeSocket::int("Sectors", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(1.0)
            .max(0.01);
        let rings = inputs.get(1).map(|v| v.as_int()).unwrap_or(16).clamp(3, 64) as u32;
        let sectors = inputs.get(2).map(|v| v.as_int()).unwrap_or(16).clamp(3, 64) as u32;
        let mesh = Primitives::create_uv_sphere(radius, sectors, rings);
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct CylinderNode;

impl crate::nodes::traits::sealed::Sealed for CylinderNode {}
impl GeoNodeOp for CylinderNode {
    fn name(&self) -> &str {
        "Cylinder"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::float("Height", 2.0),
            NodeSocket::int("Segments", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(1.0)
            .max(0.01);
        let height = inputs.get(1).map(|v| v.as_float()).unwrap_or(2.0).max(0.01);
        let segments = inputs.get(2).map(|v| v.as_int()).unwrap_or(16).clamp(3, 64) as u32;
        let mesh = Primitives::create_cylinder(radius, height, segments);
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct PlaneNode;

impl crate::nodes::traits::sealed::Sealed for PlaneNode {}
impl GeoNodeOp for PlaneNode {
    fn name(&self) -> &str {
        "Grid Plane"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Width", 4.0),
            NodeSocket::float("Length", 4.0),
            NodeSocket::int("Subdiv X", 4),
            NodeSocket::int("Subdiv Y", 4),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let width = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(4.0)
            .max(0.01);
        let length = inputs.get(1).map(|v| v.as_float()).unwrap_or(4.0).max(0.01);
        let sub_x = inputs.get(2).map(|v| v.as_int()).unwrap_or(4).clamp(1, 64) as u32;
        let sub_y = inputs.get(3).map(|v| v.as_int()).unwrap_or(4).clamp(1, 64) as u32;
        let mesh = Primitives::create_plane(width, length, sub_x, sub_y);
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct TorusNode;

impl crate::nodes::traits::sealed::Sealed for TorusNode {}
impl GeoNodeOp for TorusNode {
    fn name(&self) -> &str {
        "Torus"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Major Radius", 1.5),
            NodeSocket::float("Minor Radius", 0.4),
            NodeSocket::int("Major Segments", 24),
            NodeSocket::int("Minor Segments", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let major = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(1.5)
            .max(0.01);
        let minor = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.4).max(0.01);
        let maj_segs = inputs.get(2).map(|v| v.as_int()).unwrap_or(24).clamp(3, 64) as u32;
        let min_segs = inputs.get(3).map(|v| v.as_int()).unwrap_or(16).clamp(3, 64) as u32;
        let mesh = Primitives::create_torus(major, minor, maj_segs, min_segs);
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct ConeNode;

impl crate::nodes::traits::sealed::Sealed for ConeNode {}
impl GeoNodeOp for ConeNode {
    fn name(&self) -> &str {
        "Cone"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::float("Height", 2.0),
            NodeSocket::int("Segments", 24),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).max(0.01);
        let height = inputs.get(1).map(|v| v.as_float()).unwrap_or(2.0).max(0.01);
        let segs = inputs.get(2).map(|v| v.as_int()).unwrap_or(24).clamp(3, 128) as u32;
        Ok(vec![SocketValue::Geometry(Some(Primitives::create_cone(
            radius, height, segs,
        )))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct IcoSphereNode;

impl crate::nodes::traits::sealed::Sealed for IcoSphereNode {}
impl GeoNodeOp for IcoSphereNode {
    fn name(&self) -> &str {
        "Ico Sphere"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::int("Subdivisions", 2),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).max(0.01);
        let subdiv = inputs.get(1).map(|v| v.as_int()).unwrap_or(2).clamp(0, 5) as u32;
        Ok(vec![SocketValue::Geometry(Some(
            Primitives::create_icosphere(radius, subdiv),
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct CapsuleNode;

impl crate::nodes::traits::sealed::Sealed for CapsuleNode {}
impl GeoNodeOp for CapsuleNode {
    fn name(&self) -> &str {
        "Capsule"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Primitives
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 0.5),
            NodeSocket::float("Height", 2.0),
            NodeSocket::int("Segments", 16),
            NodeSocket::int("Rings", 8),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs.first().map(|v| v.as_float()).unwrap_or(0.5).max(0.01);
        let height = inputs.get(1).map(|v| v.as_float()).unwrap_or(2.0).max(0.02);
        let segs = inputs.get(2).map(|v| v.as_int()).unwrap_or(16).clamp(4, 64) as u32;
        let rings = inputs.get(3).map(|v| v.as_int()).unwrap_or(8).clamp(2, 32) as u32;
        Ok(vec![SocketValue::Geometry(Some(
            Primitives::create_capsule(radius, height, segs, rings),
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ── MeshLineNode ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct MeshLineNode;

impl crate::nodes::traits::sealed::Sealed for MeshLineNode {}
impl GeoNodeOp for MeshLineNode {
    fn name(&self) -> &str { "Mesh Line" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::int("Count", 2),
            NodeSocket::vector("Start", core_math::Vec3::ZERO),
            NodeSocket::vector("End", core_math::Vec3::Y),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let count = inputs.first().map(|v| v.as_int()).unwrap_or(2).clamp(2, 1024) as usize;
        let start = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(core_math::Vec3::ZERO);
        let end   = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(core_math::Vec3::Y);
        let mut mesh = geo_kernel::Mesh::default();
        for i in 0..count {
            let t = i as f32 / (count - 1) as f32;
            mesh.add_vertex(start + (end - start) * t);
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── MeshGridNode ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct MeshGridNode;

impl crate::nodes::traits::sealed::Sealed for MeshGridNode {}
impl GeoNodeOp for MeshGridNode {
    fn name(&self) -> &str { "Mesh Grid" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Size X", 1.0),
            NodeSocket::float("Size Y", 1.0),
            NodeSocket::int("Vertices X", 3),
            NodeSocket::int("Vertices Y", 3),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let sx = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).max(0.001);
        let sy = inputs.get(1).map(|v| v.as_float()).unwrap_or(1.0).max(0.001);
        let nx = inputs.get(2).map(|v| v.as_int()).unwrap_or(3).clamp(2, 256) as u32;
        let ny = inputs.get(3).map(|v| v.as_int()).unwrap_or(3).clamp(2, 256) as u32;
        Ok(vec![SocketValue::Geometry(Some(
            geo_kernel::Primitives::create_plane(sx, sy, nx - 1, ny - 1),
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── UVSphereNode ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct UVSphereNode;

impl crate::nodes::traits::sealed::Sealed for UVSphereNode {}
impl GeoNodeOp for UVSphereNode {
    fn name(&self) -> &str { "UV Sphere" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::int("Segments", 32),
            NodeSocket::int("Rings", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Mesh")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).max(0.001);
        let segs   = inputs.get(1).map(|v| v.as_int()).unwrap_or(32).clamp(3, 128) as u32;
        let rings  = inputs.get(2).map(|v| v.as_int()).unwrap_or(16).clamp(2, 64) as u32;
        Ok(vec![SocketValue::Geometry(Some(
            geo_kernel::Primitives::create_uv_sphere(radius, segs, rings),
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}
