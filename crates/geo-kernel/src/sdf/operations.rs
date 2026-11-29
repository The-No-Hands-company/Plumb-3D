use core_math::{vec3, Vec3};

/// CSG Boolean operators for combining signed distance fields
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SdfBooleanOp {
    Union,
    Intersection,
    Difference,
    SmoothUnion { smoothing: f32 },
    SmoothIntersection { smoothing: f32 },
    SmoothDifference { smoothing: f32 },
}

impl SdfBooleanOp {
    /// Combines two distance values d1 and d2 under this boolean operation
    pub fn combine(&self, d1: f32, d2: f32) -> f32 {
        match *self {
            Self::Union => d1.min(d2),
            Self::Intersection => d1.max(d2),
            Self::Difference => d1.max(-d2),
            Self::SmoothUnion { smoothing } => smooth_min(d1, d2, smoothing),
            Self::SmoothIntersection { smoothing } => smooth_max(d1, d2, smoothing),
            Self::SmoothDifference { smoothing } => smooth_difference(d1, d2, smoothing),
        }
    }
}

/// Polynomial smooth minimum C1 blending function (Quilez formulation)
#[inline]
pub fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    let k = k.max(1e-5);
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    mix(b, a, h) - k * h * (1.0 - h)
}

/// Polynomial smooth maximum C1 blending function
#[inline]
pub fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    -smooth_min(-a, -b, k)
}

/// Polynomial smooth subtraction C1 blending function
#[inline]
pub fn smooth_difference(a: f32, b: f32, k: f32) -> f32 {
    smooth_max(a, -b, k)
}

#[inline]
fn mix(x: f32, y: f32, a: f32) -> f32 {
    x * (1.0 - a) + y * a
}

/// Domain warping modifiers applied to evaluation space before distance evaluation
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SdfDomainOp {
    TwistY { rate: f32 },
    BendX { rate: f32 },
    Elongate { amount: Vec3 },
    Round { radius: f32 },
    Shell { thickness: f32 },
}

impl SdfDomainOp {
    /// Transforms the evaluation point p before sampling a base SDF
    pub fn warp_point(&self, p: Vec3) -> Vec3 {
        match *self {
            Self::TwistY { rate } => {
                let angle = rate * p.y;
                let c = angle.cos();
                let s = angle.sin();
                vec3(c * p.x - s * p.z, p.y, s * p.x + c * p.z)
            }
            Self::BendX { rate } => {
                let angle = rate * p.x;
                let c = angle.cos();
                let s = angle.sin();
                vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z)
            }
            Self::Elongate { amount } => {
                let q = vec3(
                    p.x - p.x.clamp(-amount.x, amount.x),
                    p.y - p.y.clamp(-amount.y, amount.y),
                    p.z - p.z.clamp(-amount.z, amount.z),
                );
                q
            }
            Self::Round { .. } | Self::Shell { .. } => p,
        }
    }

    /// Modifies the resulting distance value (e.g. for rounding or shelling)
    pub fn modify_distance(&self, d: f32) -> f32 {
        match *self {
            Self::Round { radius } => d - radius,
            Self::Shell { thickness } => d.abs() - thickness * 0.5,
            _ => d,
        }
    }
}
