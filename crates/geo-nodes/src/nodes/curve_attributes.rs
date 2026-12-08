use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Quat;
use geo_kernel::merge_meshes;

/// Rotates each curve point's normal/orientation around its tangent by `Tilt` (radians).
#[derive(Debug, Clone)]
pub struct SetCurveTiltNode;

impl crate::nodes::traits::sealed::Sealed for SetCurveTiltNode {}
impl GeoNodeOp for SetCurveTiltNode {
    fn name(&self) -> &str {
        "Set Curve Tilt"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::points("Points"),
            NodeSocket::float("Tilt", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(src) = inputs.first().and_then(|v| v.as_points()) else {
            return Ok(vec![SocketValue::Points(Vec::new())]);
        };
        let tilt = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        let safe_tilt = if tilt.is_finite() { tilt } else { 0.0 };
        let mut out = src.to_vec();
        for (i, pt) in out.iter_mut().enumerate() {
            let tangent = if i + 1 < src.len() {
                (src[i + 1].position - src[i].position).normalize_or_zero()
            } else if i > 0 {
                (src[i].position - src[i - 1].position).normalize_or_zero()
            } else {
                core_math::Vec3::Y
            };
            let axis = if tangent.length_squared() > 1e-6 {
                tangent
            } else {
                core_math::Vec3::Y
            };
            let q = Quat::from_axis_angle(axis, safe_tilt);
            pt.normal = (q * pt.normal).normalize_or_zero();
        }
        Ok(vec![SocketValue::Points(out)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Scales each curve point's uniform `scale` by `Radius` for downstream `CurveToMesh` sweeps.
#[derive(Debug, Clone)]
pub struct SetCurveRadiusNode;

impl crate::nodes::traits::sealed::Sealed for SetCurveRadiusNode {}
impl GeoNodeOp for SetCurveRadiusNode {
    fn name(&self) -> &str {
        "Set Curve Radius"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::CurveOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::points("Points"),
            NodeSocket::float("Radius", 1.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(src) = inputs.first().and_then(|v| v.as_points()) else {
            return Ok(vec![SocketValue::Points(Vec::new())]);
        };
        let radius = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(1.0)
            .max(0.0);
        let safe_r = if radius.is_finite() { radius } else { 1.0 };
        let mut out = src.to_vec();
        for pt in &mut out {
            pt.scale = core_math::Vec3::splat(safe_r);
        }
        Ok(vec![SocketValue::Points(out)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Merges a collection of meshes into a single combined `Geometry` output.
#[derive(Debug, Clone, Default)]
pub struct CollectionInfoNode {
    pub meshes: Vec<geo_kernel::Mesh>,
}

impl crate::nodes::traits::sealed::Sealed for CollectionInfoNode {}
impl GeoNodeOp for CollectionInfoNode {
    fn name(&self) -> &str {
        "Collection Info"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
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
        let mut parts = self.meshes.clone();
        for inp in inputs {
            if let Some(m) = inp.as_geometry() {
                parts.push(m.clone());
            }
        }
        if parts.is_empty() {
            return Ok(vec![SocketValue::Geometry(None)]);
        }
        Ok(vec![SocketValue::Geometry(Some(merge_meshes(&parts)))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Vec3;
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_set_curve_tilt_and_radius_when_points_given_should_transform_normals_and_scale() {
        let pts = vec![
            PointInstance::new(Vec3::ZERO, Vec3::Y),
            PointInstance::new(Vec3::new(0.0, 0.0, 2.0), Vec3::Y),
        ];
        let tilted = SetCurveTiltNode
            .execute(&[
                SocketValue::Points(pts),
                SocketValue::Float(std::f32::consts::FRAC_PI_2),
            ])
            .expect("tilt execute");
        let t_pts = tilted[0].as_points().expect("tilted points");
        assert!(t_pts[0].normal.x.abs() > 0.9);

        let scaled = SetCurveRadiusNode
            .execute(&[SocketValue::Points(t_pts.to_vec()), SocketValue::Float(0.25)])
            .expect("radius execute");
        let s_pts = scaled[0].as_points().expect("scaled points");
        assert!((s_pts[0].scale.x - 0.25).abs() < 1e-6);
    }

    #[test]
    fn test_collection_info_when_two_meshes_should_merge_faces() {
        let a = Primitives::create_cube(1.0);
        let b = Primitives::create_cube(1.0);
        let out = CollectionInfoNode::default()
            .execute(&[
                SocketValue::Geometry(Some(a.clone())),
                SocketValue::Geometry(Some(b.clone())),
            ])
            .expect("collection execute");
        let merged = out[0].as_geometry().expect("merged mesh");
        assert_eq!(merged.faces.len(), a.faces.len() + b.faces.len());
    }
}
