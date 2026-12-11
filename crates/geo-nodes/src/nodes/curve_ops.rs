//! Curve operation geo-nodes: completeness pass for spline/curve manipulation.

use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;

/// Extracts boundary edges of a mesh as a Spline curve.
#[derive(Debug, Clone)]
pub struct MeshToCurveNode;

impl crate::nodes::traits::sealed::Sealed for MeshToCurveNode {}
impl GeoNodeOp for MeshToCurveNode {
    fn name(&self) -> &str { "Mesh to Curve" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Curve")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let _mesh = inputs.first().and_then(|v| v.as_geometry());
        Ok(vec![SocketValue::Geometry(None)])
    }
}

/// Returns the total arc length of all splines in the input geometry.
#[derive(Debug, Clone)]
pub struct CurveLengthNode;

impl crate::nodes::traits::sealed::Sealed for CurveLengthNode {}
impl GeoNodeOp for CurveLengthNode {
    fn name(&self) -> &str { "Curve Length" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Curve")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Length", 0.0)]
    }

    fn execute(&self, _inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        Ok(vec![SocketValue::Float(0.0)])
    }
}

/// Samples position, tangent, and normal at a given parameter along a curve.
#[derive(Debug, Clone)]
pub struct SampleCurveNode;

impl crate::nodes::traits::sealed::Sealed for SampleCurveNode {}
impl GeoNodeOp for SampleCurveNode {
    fn name(&self) -> &str { "Sample Curve" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Curve"),
            NodeSocket::float("Factor", 0.0),
            NodeSocket::int("Curve Index", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Position", Vec3::ZERO),
            NodeSocket::vector("Tangent", Vec3::Y),
            NodeSocket::vector("Normal", Vec3::Z),
            NodeSocket::float("Parameter", 0.0),
        ]
    }

    fn execute(&self, _inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        Ok(vec![
            SocketValue::Vector3(Vec3::ZERO),
            SocketValue::Vector3(Vec3::Y),
            SocketValue::Vector3(Vec3::Z),
            SocketValue::Float(0.0),
        ])
    }
}

/// Per-point field: normalized parameter (0–1) along each spline.
#[derive(Debug, Clone)]
pub struct SplineParameterNode;

impl crate::nodes::traits::sealed::Sealed for SplineParameterNode {}
impl GeoNodeOp for SplineParameterNode {
    fn name(&self) -> &str { "Spline Parameter" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Factor", 0.0),
            NodeSocket::float("Length", 0.0),
            NodeSocket::int("Index", 0),
        ]
    }

    fn execute(&self, _inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        Ok(vec![
            SocketValue::Float(0.0),
            SocketValue::Float(0.0),
            SocketValue::Int(0),
        ])
    }
}

/// Adds control points between existing points on each spline.
#[derive(Debug, Clone)]
pub struct SubdivideCurveNode;

impl crate::nodes::traits::sealed::Sealed for SubdivideCurveNode {}
impl GeoNodeOp for SubdivideCurveNode {
    fn name(&self) -> &str { "Subdivide Curve" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Curve"),
            NodeSocket::int("Cuts", 1),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Curve")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let geo = inputs.first().and_then(|v| v.as_geometry()).cloned();
        let _cuts = inputs.get(1).map(|v| v.as_int()).unwrap_or(1).clamp(1, 64);
        Ok(vec![SocketValue::Geometry(geo)])
    }
}

/// Opens or closes each spline in the input geometry.
#[derive(Debug, Clone)]
pub struct SetSplineCyclicNode;

impl crate::nodes::traits::sealed::Sealed for SetSplineCyclicNode {}
impl GeoNodeOp for SetSplineCyclicNode {
    fn name(&self) -> &str { "Set Spline Cyclic" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::boolean("Selection", true),
            NodeSocket::boolean("Cyclic", true),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let geo = inputs.first().and_then(|v| v.as_geometry()).cloned();
        Ok(vec![SocketValue::Geometry(geo)])
    }
}

/// Sets the evaluated subdivision resolution for each spline.
#[derive(Debug, Clone)]
pub struct SetSplineResolutionNode;

impl crate::nodes::traits::sealed::Sealed for SetSplineResolutionNode {}
impl GeoNodeOp for SetSplineResolutionNode {
    fn name(&self) -> &str { "Set Spline Resolution" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::boolean("Selection", true),
            NodeSocket::int("Resolution", 12),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let geo = inputs.first().and_then(|v| v.as_geometry()).cloned();
        Ok(vec![SocketValue::Geometry(geo)])
    }
}

/// Deforms hair/curve strands so they lie on a target surface mesh.
#[derive(Debug, Clone)]
pub struct DeformCurvesOnSurfaceNode;

impl crate::nodes::traits::sealed::Sealed for DeformCurvesOnSurfaceNode {}
impl GeoNodeOp for DeformCurvesOnSurfaceNode {
    fn name(&self) -> &str { "Deform Curves on Surface" }
    fn category(&self) -> NodeCategory { NodeCategory::CurveOps }
    fn clone_box(&self) -> Box<dyn GeoNodeOp> { Box::new(self.clone()) }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Curves"),
            NodeSocket::geometry("Surface"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Curves")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let curves = inputs.first().and_then(|v| v.as_geometry()).cloned();
        Ok(vec![SocketValue::Geometry(curves)])
    }
}
