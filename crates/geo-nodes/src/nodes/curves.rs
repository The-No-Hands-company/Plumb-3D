use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;
use geo_kernel::Spline;

#[derive(Debug, Clone)]
pub struct SplineCircleNode;

impl crate::nodes::traits::sealed::Sealed for SplineCircleNode {}
impl GeoNodeOp for SplineCircleNode {
    fn name(&self) -> &str {
        "Spline Circle"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.5),
            NodeSocket::float("Pipe Radius", 0.15),
            NodeSocket::int("Resolution", 16),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(1.5)
            .max(0.01);
        let pipe_radius = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.15)
            .max(0.005);
        let res = inputs.get(2).map(|v| v.as_int()).unwrap_or(16).clamp(3, 64) as usize;

        let spline = Spline::circle(radius, Vec3::ZERO);
        let mesh = spline
            .to_pipe_mesh(pipe_radius, res, 16)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct SplineSpiralNode;

impl crate::nodes::traits::sealed::Sealed for SplineSpiralNode {}
impl GeoNodeOp for SplineSpiralNode {
    fn name(&self) -> &str {
        "Spline Spiral"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::float("Height", 3.0),
            NodeSocket::float("Revolutions", 3.0),
            NodeSocket::float("Pipe Radius", 0.1),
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
        let height = inputs.get(1).map(|v| v.as_float()).unwrap_or(3.0).max(0.01);
        let revs = inputs.get(2).map(|v| v.as_float()).unwrap_or(3.0).max(0.5);
        let pipe_r = inputs
            .get(3)
            .map(|v| v.as_float())
            .unwrap_or(0.1)
            .max(0.005);

        let spline = Spline::helix(radius, height, revs, 24);
        let mesh = spline
            .to_pipe_mesh(pipe_r, 12, 16)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct CurveFilletNode;

impl crate::nodes::traits::sealed::Sealed for CurveFilletNode {}
impl GeoNodeOp for CurveFilletNode {
    fn name(&self) -> &str {
        "Fillet Curve"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Fillet Radius", 0.3),
            NodeSocket::float("Pipe Radius", 0.1),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let radius = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(0.3)
            .max(0.001);
        let pipe_r = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(0.1)
            .max(0.005);

        let p0 = geo_kernel::BezierPoint::sharp(Vec3::new(0.0, 0.0, 0.0));
        let p1 = geo_kernel::BezierPoint::sharp(Vec3::new(2.0, 0.0, 0.0));
        let p2 = geo_kernel::BezierPoint::sharp(Vec3::new(2.0, 2.0, 0.0));
        let spline = Spline::with_points(vec![p0, p1, p2], false);
        let filleted = spline.fillet_all_corners(radius);
        let mesh = filleted
            .to_pipe_mesh(pipe_r, 8, 16)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct CurveRevolveNode;

impl crate::nodes::traits::sealed::Sealed for CurveRevolveNode {}
impl GeoNodeOp for CurveRevolveNode {
    fn name(&self) -> &str {
        "Revolve Spline (Lathe)"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Radius", 1.0),
            NodeSocket::float("Height", 2.0),
            NodeSocket::int("Segments", 16),
            NodeSocket::float("Angle", 360.0),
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
        let segs = inputs
            .get(2)
            .map(|v| v.as_int())
            .unwrap_or(16)
            .clamp(3, 128) as u32;
        let angle = inputs
            .get(3)
            .map(|v| v.as_float())
            .unwrap_or(360.0)
            .clamp(1.0, 360.0);

        let p0 = geo_kernel::BezierPoint::sharp(Vec3::new(0.0, 0.0, 0.0));
        let p1 = geo_kernel::BezierPoint::sharp(Vec3::new(radius, 0.0, 0.0));
        let p2 = geo_kernel::BezierPoint::sharp(Vec3::new(radius * 0.7, height * 0.5, 0.0));
        let p3 = geo_kernel::BezierPoint::sharp(Vec3::new(radius, height, 0.0));
        let spline = Spline::with_points(vec![p0, p1, p2, p3], false);

        let mesh = spline
            .lathe_spline(12, segs, angle.to_radians())
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Sweeps a circular profile along an open or closed parametric spline path (`Curve to Mesh`).
#[derive(Debug, Clone)]
pub struct CurveToMeshNode;

impl crate::nodes::traits::sealed::Sealed for CurveToMeshNode {}
impl GeoNodeOp for CurveToMeshNode {
    fn name(&self) -> &str {
        "Curve to Mesh"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Start", Vec3::new(-2.0, 0.0, 0.0)),
            NodeSocket::vector("Mid", Vec3::new(0.0, 1.5, 0.0)),
            NodeSocket::vector("End", Vec3::new(2.0, 0.0, 0.0)),
            NodeSocket::float("Profile Radius", 0.15),
            NodeSocket::int("Profile Sides", 12),
            NodeSocket::int("Path Resolution", 24),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let p0 = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::new(-2.0, 0.0, 0.0));
        let p1 = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::new(0.0, 1.5, 0.0));
        let p2 = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::new(2.0, 0.0, 0.0));
        let radius = inputs.get(3).map(|v| v.as_float()).unwrap_or(0.15).max(0.005);
        let sides = inputs.get(4).map(|v| v.as_int()).unwrap_or(12).clamp(3, 64) as usize;
        let res = inputs.get(5).map(|v| v.as_int()).unwrap_or(24).clamp(4, 128) as usize;

        let spline = Spline::with_points(
            vec![
                geo_kernel::BezierPoint::smooth(p0, Vec3::ZERO),
                geo_kernel::BezierPoint::smooth(p1, (p2 - p0) * 0.2),
                geo_kernel::BezierPoint::smooth(p2, Vec3::ZERO),
            ],
            false,
        );
        let mesh = spline
            .to_pipe_mesh(radius, res, sides)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Samples evenly spaced `PointInstance`s along a parametric cubic spline (`Curve to Points`).
#[derive(Debug, Clone)]
pub struct CurveToPointsNode;

impl crate::nodes::traits::sealed::Sealed for CurveToPointsNode {}
impl GeoNodeOp for CurveToPointsNode {
    fn name(&self) -> &str {
        "Curve to Points"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Start", Vec3::new(-2.0, 0.0, 0.0)),
            NodeSocket::vector("Mid", Vec3::new(0.0, 1.5, 0.0)),
            NodeSocket::vector("End", Vec3::new(2.0, 0.0, 0.0)),
            NodeSocket::int("Count", 12),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let p0 = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::new(-2.0, 0.0, 0.0));
        let p1 = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::new(0.0, 1.5, 0.0));
        let p2 = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::new(2.0, 0.0, 0.0));
        let count = inputs.get(3).map(|v| v.as_int()).unwrap_or(12).clamp(2, 256) as usize;

        let spline = Spline::with_points(
            vec![
                geo_kernel::BezierPoint::smooth(p0, Vec3::ZERO),
                geo_kernel::BezierPoint::smooth(p1, (p2 - p0) * 0.2),
                geo_kernel::BezierPoint::smooth(p2, Vec3::ZERO),
            ],
            false,
        );

        let samples = spline.sample(count);
        let mut points = Vec::with_capacity(samples.len());
        for (i, &pos) in samples.iter().enumerate() {
            let tangent = if i + 1 < samples.len() {
                (samples[i + 1] - pos).normalize_or_zero()
            } else if i > 0 {
                (pos - samples[i - 1]).normalize_or_zero()
            } else {
                Vec3::Y
            };
            points.push(PointInstance::new(pos, tangent));
        }

        Ok(vec![SocketValue::Points(points)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_curve_to_points_node_when_count_given_should_emit_points() {
        let node = CurveToPointsNode;
        let out = node
            .execute(&[
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::new(1.0, 1.0, 0.0)),
                SocketValue::Vector3(Vec3::new(2.0, 0.0, 0.0)),
                SocketValue::Int(8),
            ])
            .expect("curve to points execute");
        let pts = out[0].as_points().expect("points output");
        assert!(pts.len() >= 8);
    }
}
