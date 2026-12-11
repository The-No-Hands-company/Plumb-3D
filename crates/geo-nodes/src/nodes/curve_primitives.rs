use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;
use geo_kernel::Mesh;

// ── CurveArcNode ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct CurveArcNode;

impl crate::nodes::traits::sealed::Sealed for CurveArcNode {}
impl GeoNodeOp for CurveArcNode {
    fn name(&self) -> &str { "Arc" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::float("Start Angle", 0.0),
            NodeSocket::float("Sweep Angle", std::f32::consts::TAU * 0.75),
            NodeSocket::int("Resolution", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Curve")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius  = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).max(0.001);
        let start   = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        let sweep   = inputs.get(2).map(|v| v.as_float()).unwrap_or(std::f32::consts::TAU * 0.75);
        let res     = inputs.get(3).map(|v| v.as_int()).unwrap_or(16).clamp(2, 256) as usize;

        let mut mesh = Mesh::default();
        for i in 0..=res {
            let t = i as f32 / res as f32;
            let angle = start + sweep * t;
            mesh.add_vertex(Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius));
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── QuadraticBezierNode ───────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct QuadraticBezierNode;

impl crate::nodes::traits::sealed::Sealed for QuadraticBezierNode {}
impl GeoNodeOp for QuadraticBezierNode {
    fn name(&self) -> &str { "Quadratic Bezier" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Start",  Vec3::new(-1.0, 0.0, 0.0)),
            NodeSocket::vector("Middle", Vec3::new(0.0, 1.0, 0.0)),
            NodeSocket::vector("End",    Vec3::new(1.0, 0.0, 0.0)),
            NodeSocket::int("Resolution", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Curve")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let p0  = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::new(-1.0, 0.0, 0.0));
        let p1  = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::new(0.0, 1.0, 0.0));
        let p2  = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::new(1.0, 0.0, 0.0));
        let res = inputs.get(3).map(|v| v.as_int()).unwrap_or(16).clamp(2, 256) as usize;

        let mut mesh = Mesh::default();
        for i in 0..=res {
            let t = i as f32 / res as f32;
            let u = 1.0 - t;
            // B(t) = u²P0 + 2ut·P1 + t²P2
            let pos = p0 * (u * u) + p1 * (2.0 * u * t) + p2 * (t * t);
            mesh.add_vertex(pos);
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}

// ── CurveStarNode ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct CurveStarNode;

impl crate::nodes::traits::sealed::Sealed for CurveStarNode {}
impl GeoNodeOp for CurveStarNode {
    fn name(&self) -> &str { "Star" }
    fn category(&self) -> NodeCategory { NodeCategory::Primitives }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::int("Points", 5),
            NodeSocket::float("Inner Radius", 0.5),
            NodeSocket::float("Outer Radius", 1.0),
            NodeSocket::float("Twist", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> { vec![NodeSocket::geometry("Curve")] }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let points  = inputs.first().map(|v| v.as_int()).unwrap_or(5).clamp(2, 64) as usize;
        let r_inner = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.5).max(0.001);
        let r_outer = inputs.get(2).map(|v| v.as_float()).unwrap_or(1.0).max(0.001);
        let twist   = inputs.get(3).map(|v| v.as_float()).unwrap_or(0.0);

        let mut mesh = Mesh::default();
        let step = std::f32::consts::TAU / (points as f32);
        for i in 0..=(points * 2) {
            let angle = i as f32 * step * 0.5 + twist;
            let r = if i % 2 == 0 { r_outer } else { r_inner };
            mesh.add_vertex(Vec3::new(angle.cos() * r, 0.0, angle.sin() * r));
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }
}
