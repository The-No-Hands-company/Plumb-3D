use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::{EulerRot, Quat, Vec3};
use geo_kernel::Mesh;

// ---------------------------------------------------------------------------
// 1. TranslateInstancesNode
// ---------------------------------------------------------------------------

/// Shifts all point instance positions by a uniform `Translation` vector.
#[derive(Debug, Clone, Default)]
pub struct TranslateInstancesNode;

impl crate::nodes::traits::sealed::Sealed for TranslateInstancesNode {}
impl GeoNodeOp for TranslateInstancesNode {
    fn name(&self) -> &str {
        "Translate Instances"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Instances
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::points("Instances"),
            NodeSocket::vector("Translation", Vec3::ZERO),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Instances")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let points = match inputs.first() {
            Some(SocketValue::Points(pts)) => pts.clone(),
            _ => return Ok(vec![SocketValue::Points(Vec::new())]),
        };
        let translation = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let moved: Vec<PointInstance> = points
            .into_iter()
            .map(|mut p| {
                p.position += translation;
                p
            })
            .collect();
        Ok(vec![SocketValue::Points(moved)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 2. RotateInstancesNode
// ---------------------------------------------------------------------------

/// Rotates all point instance positions around a `Pivot Point` by Euler `Rotation` (degrees).
/// Normals are rotated by the same quaternion.
#[derive(Debug, Clone, Default)]
pub struct RotateInstancesNode;

impl crate::nodes::traits::sealed::Sealed for RotateInstancesNode {}
impl GeoNodeOp for RotateInstancesNode {
    fn name(&self) -> &str {
        "Rotate Instances"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Instances
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::points("Instances"),
            NodeSocket::vector("Rotation", Vec3::ZERO),
            NodeSocket::vector("Pivot Point", Vec3::ZERO),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Instances")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let points = match inputs.first() {
            Some(SocketValue::Points(pts)) => pts.clone(),
            _ => return Ok(vec![SocketValue::Points(Vec::new())]),
        };
        let rot_deg = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let pivot = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let rot = Quat::from_euler(
            EulerRot::YXZ,
            rot_deg.y.to_radians(),
            rot_deg.x.to_radians(),
            rot_deg.z.to_radians(),
        );
        let rotated: Vec<PointInstance> = points
            .into_iter()
            .map(|mut p| {
                p.position = pivot + rot * (p.position - pivot);
                p.normal = rot * p.normal;
                p
            })
            .collect();
        Ok(vec![SocketValue::Points(rotated)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 3. ScaleInstancesNode
// ---------------------------------------------------------------------------

/// Scales all point instances around a `Pivot Point` by a component-wise `Scale` vector.
#[derive(Debug, Clone, Default)]
pub struct ScaleInstancesNode;

impl crate::nodes::traits::sealed::Sealed for ScaleInstancesNode {}
impl GeoNodeOp for ScaleInstancesNode {
    fn name(&self) -> &str {
        "Scale Instances"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Instances
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::points("Instances"),
            NodeSocket::vector("Scale", Vec3::ONE),
            NodeSocket::vector("Center", Vec3::ZERO),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Instances")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let points = match inputs.first() {
            Some(SocketValue::Points(pts)) => pts.clone(),
            _ => return Ok(vec![SocketValue::Points(Vec::new())]),
        };
        let scale = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ONE);
        let center = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let scaled: Vec<PointInstance> = points
            .into_iter()
            .map(|mut p| {
                p.position = center + (p.position - center) * scale;
                p.scale *= scale;
                p
            })
            .collect();
        Ok(vec![SocketValue::Points(scaled)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 4. PointsNode
// ---------------------------------------------------------------------------

/// Creates `Count` point instances all placed at `Position` with +Y normal and unit scale.
#[derive(Debug, Clone, Default)]
pub struct PointsNode;

impl crate::nodes::traits::sealed::Sealed for PointsNode {}
impl GeoNodeOp for PointsNode {
    fn name(&self) -> &str {
        "Points"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Instances
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::int("Count", 1),
            NodeSocket::vector("Position", Vec3::ZERO),
            NodeSocket::float("Radius", 0.1),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let count = inputs
            .first()
            .map(|v| v.as_int())
            .unwrap_or(1)
            .clamp(0, 1_000_000) as usize;
        let position = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let radius = inputs.get(2).map(|v| v.as_float()).unwrap_or(0.1).max(0.0);
        let mut points = Vec::with_capacity(count);
        for _ in 0..count {
            let mut pt = PointInstance::new(position, Vec3::Y);
            pt.scale = Vec3::splat(radius);
            points.push(pt);
        }
        Ok(vec![SocketValue::Points(points)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 5. PointsToVerticesNode
// ---------------------------------------------------------------------------

/// Converts a point cloud into a `Mesh` whose vertices match the point positions.
/// No faces are created — the result is a vertex-only mesh useful as a base for
/// further procedural operations.
#[derive(Debug, Clone, Default)]
pub struct PointsToVerticesNode;

impl crate::nodes::traits::sealed::Sealed for PointsToVerticesNode {}
impl GeoNodeOp for PointsToVerticesNode {
    fn name(&self) -> &str {
        "Points to Vertices"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Instances
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let points = match inputs.first() {
            Some(SocketValue::Points(pts)) => pts.as_slice(),
            _ => return Ok(vec![SocketValue::Geometry(None)]),
        };
        let mut mesh = Mesh::new();
        for pt in points {
            mesh.add_vertex(pt.position);
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate_instances_when_offset_given_should_shift_positions() {
        let pts = vec![
            PointInstance::new(Vec3::ZERO, Vec3::Y),
            PointInstance::new(Vec3::ONE, Vec3::Y),
        ];
        let out = TranslateInstancesNode
            .execute(&[
                SocketValue::Points(pts),
                SocketValue::Vector3(Vec3::new(1.0, 0.0, 0.0)),
            ])
            .expect("translate");
        if let SocketValue::Points(moved) = &out[0] {
            assert!((moved[0].position.x - 1.0).abs() < 1e-6);
            assert!((moved[1].position.x - 2.0).abs() < 1e-6);
        } else {
            panic!("expected Points");
        }
    }

    #[test]
    fn test_scale_instances_when_doubled_should_move_away_from_center() {
        let pts = vec![PointInstance::new(Vec3::new(1.0, 0.0, 0.0), Vec3::Y)];
        let out = ScaleInstancesNode
            .execute(&[
                SocketValue::Points(pts),
                SocketValue::Vector3(Vec3::splat(2.0)),
                SocketValue::Vector3(Vec3::ZERO),
            ])
            .expect("scale");
        if let SocketValue::Points(scaled) = &out[0] {
            assert!((scaled[0].position.x - 2.0).abs() < 1e-6);
        } else {
            panic!("expected Points");
        }
    }

    #[test]
    fn test_points_to_vertices_when_three_points_should_create_three_vertices() {
        let pts = vec![
            PointInstance::new(Vec3::ZERO, Vec3::Y),
            PointInstance::new(Vec3::X, Vec3::Y),
            PointInstance::new(Vec3::Y, Vec3::Y),
        ];
        let out = PointsToVerticesNode
            .execute(&[SocketValue::Points(pts)])
            .expect("pts to verts");
        let mesh = out[0].as_geometry().expect("mesh");
        assert_eq!(mesh.vertices.len(), 3);
    }
}
