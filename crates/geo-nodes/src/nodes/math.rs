use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;

#[derive(Debug, Clone)]
pub struct MathNode {
    pub operation: MathOp,
}

impl Default for MathNode {
    fn default() -> Self {
        Self {
            operation: MathOp::Add,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Min,
    Max,
    Sin,
    Cos,
    Tan,
    Atan2,
    Abs,
    Floor,
    Ceil,
    Round,
    Fract,
    Modulo,
    Sqrt,
    Sign,
    Snap,
    Wrap,
    PingPong,
    SmoothMin,
    SmoothMax,
}

impl crate::nodes::traits::sealed::Sealed for MathNode {}
impl GeoNodeOp for MathNode {
    fn name(&self) -> &str {
        match self.operation {
            MathOp::Add => "Math: Add",
            MathOp::Subtract => "Math: Subtract",
            MathOp::Multiply => "Math: Multiply",
            MathOp::Divide => "Math: Divide",
            MathOp::Power => "Math: Power",
            MathOp::Min => "Math: Minimum",
            MathOp::Max => "Math: Maximum",
            MathOp::Sin => "Math: Sine",
            MathOp::Cos => "Math: Cosine",
            MathOp::Tan => "Math: Tangent",
            MathOp::Atan2 => "Math: Atan2",
            MathOp::Abs => "Math: Absolute",
            MathOp::Floor => "Math: Floor",
            MathOp::Ceil => "Math: Ceil",
            MathOp::Round => "Math: Round",
            MathOp::Fract => "Math: Fraction",
            MathOp::Modulo => "Math: Modulo",
            MathOp::Sqrt => "Math: Sqrt",
            MathOp::Sign => "Math: Sign",
            MathOp::Snap => "Math: Snap",
            MathOp::Wrap => "Math: Wrap",
            MathOp::PingPong => "Math: Ping-Pong",
            MathOp::SmoothMin => "Math: Smooth Min",
            MathOp::SmoothMax => "Math: Smooth Max",
        }
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("A", 0.0), NodeSocket::float("B", 0.0)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Value", 0.0)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let a = inputs.first().map(|v| v.as_float()).unwrap_or(0.0);
        let b = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);

        let res = match self.operation {
            MathOp::Add => a + b,
            MathOp::Subtract => a - b,
            MathOp::Multiply => a * b,
            MathOp::Divide => if b.abs() > 1e-6 { a / b } else { 0.0 },
            MathOp::Power => a.powf(b),
            MathOp::Min => a.min(b),
            MathOp::Max => a.max(b),
            MathOp::Sin => a.sin(),
            MathOp::Cos => a.cos(),
            MathOp::Tan => a.tan(),
            MathOp::Atan2 => a.atan2(b),
            MathOp::Abs => a.abs(),
            MathOp::Floor => a.floor(),
            MathOp::Ceil => a.ceil(),
            MathOp::Round => a.round(),
            MathOp::Fract => a.fract(),
            MathOp::Modulo => if b.abs() > 1e-6 { a.rem_euclid(b) } else { 0.0 },
            MathOp::Sqrt => if a >= 0.0 { a.sqrt() } else { 0.0 },
            MathOp::Sign => if a > 0.0 { 1.0 } else if a < 0.0 { -1.0 } else { 0.0 },
            MathOp::Snap => if b.abs() > 1e-6 { (a / b).floor() * b } else { a },
            MathOp::Wrap => if b.abs() > 1e-6 { a - b * (a / b).floor() } else { 0.0 },
            MathOp::PingPong => {
                if b.abs() > 1e-6 {
                    let t = a.rem_euclid(2.0 * b);
                    if t > b { 2.0 * b - t } else { t }
                } else {
                    0.0
                }
            }
            MathOp::SmoothMin => {
                let k = b.abs().max(1e-4);
                let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
                a * h + b * (1.0 - h) - k * h * (1.0 - h)
            }
            MathOp::SmoothMax => {
                let k = b.abs().max(1e-4);
                let h = (0.5 - 0.5 * (b - a) / k).clamp(0.0, 1.0);
                a * h + b * (1.0 - h) + k * h * (1.0 - h)
            }
        };

        Ok(vec![SocketValue::Float(res)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct VectorMathNode {
    pub operation: VectorMathOp,
}

impl Default for VectorMathNode {
    fn default() -> Self {
        Self {
            operation: VectorMathOp::Add,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorMathOp {
    Add,
    Subtract,
    Multiply,
    Dot,
    Cross,
    Normalize,
    Length,
}

impl crate::nodes::traits::sealed::Sealed for VectorMathNode {}
impl GeoNodeOp for VectorMathNode {
    fn name(&self) -> &str {
        match self.operation {
            VectorMathOp::Add => "Vector Math: Add",
            VectorMathOp::Subtract => "Vector Math: Subtract",
            VectorMathOp::Multiply => "Vector Math: Multiply",
            VectorMathOp::Dot => "Vector Math: Dot Product",
            VectorMathOp::Cross => "Vector Math: Cross Product",
            VectorMathOp::Normalize => "Vector Math: Normalize",
            VectorMathOp::Length => "Vector Math: Length",
        }
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("A", Vec3::ZERO),
            NodeSocket::vector("B", Vec3::ZERO),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Vector", Vec3::ZERO),
            NodeSocket::float("Value", 0.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let a = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let b = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);

        let (vec_res, val_res) = match self.operation {
            VectorMathOp::Add => (a + b, (a + b).length()),
            VectorMathOp::Subtract => (a - b, (a - b).length()),
            VectorMathOp::Multiply => (a * b, 0.0),
            VectorMathOp::Dot => (Vec3::ZERO, a.dot(b)),
            VectorMathOp::Cross => (a.cross(b), 0.0),
            VectorMathOp::Normalize => (a.normalize_or_zero(), 1.0),
            VectorMathOp::Length => (Vec3::ZERO, a.length()),
        };

        Ok(vec![
            SocketValue::Vector3(vec_res),
            SocketValue::Float(val_res),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct CombineXyzNode;

impl crate::nodes::traits::sealed::Sealed for CombineXyzNode {}
impl GeoNodeOp for CombineXyzNode {
    fn name(&self) -> &str {
        "Combine XYZ"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("X", 0.0),
            NodeSocket::float("Y", 0.0),
            NodeSocket::float("Z", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Vector", Vec3::ZERO)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let x = inputs.first().map(|v| v.as_float()).unwrap_or(0.0);
        let y = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        let z = inputs.get(2).map(|v| v.as_float()).unwrap_or(0.0);
        Ok(vec![SocketValue::Vector3(Vec3::new(x, y, z))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct SeparateXyzNode;

impl crate::nodes::traits::sealed::Sealed for SeparateXyzNode {}
impl GeoNodeOp for SeparateXyzNode {
    fn name(&self) -> &str {
        "Separate XYZ"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Vector", Vec3::ZERO)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("X", 0.0),
            NodeSocket::float("Y", 0.0),
            NodeSocket::float("Z", 0.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let v = inputs
            .first()
            .map(|val| val.as_vec3())
            .unwrap_or(Vec3::ZERO);
        Ok(vec![
            SocketValue::Float(v.x),
            SocketValue::Float(v.y),
            SocketValue::Float(v.z),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}
