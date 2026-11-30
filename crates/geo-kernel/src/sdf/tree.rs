use crate::sdf::operations::{SdfBooleanOp, SdfDomainOp};
use crate::sdf::primitives::SdfPrimitive;
use core_math::{vec3, Quat, Vec3};

/// A composable tree node for complex implicit signed distance field evaluation
#[derive(Debug, Clone, PartialEq)]
pub enum SdfNode {
    Primitive(SdfPrimitive),
    Transform {
        translation: Vec3,
        rotation: Quat,
        scale: f32,
        child: Box<SdfNode>,
    },
    Boolean {
        op: SdfBooleanOp,
        left: Box<SdfNode>,
        right: Box<SdfNode>,
    },
    DomainWarp {
        op: SdfDomainOp,
        child: Box<SdfNode>,
    },
}

impl SdfNode {
    /// Creates a leaf primitive node
    pub fn primitive(prim: SdfPrimitive) -> Self {
        Self::Primitive(prim)
    }

    /// Evaluates the signed distance at world point p
    pub fn distance(&self, p: Vec3) -> f32 {
        match self {
            Self::Primitive(prim) => prim.distance(p),

            Self::Transform {
                translation,
                rotation,
                scale,
                child,
            } => {
                let s = if scale.abs() < 1e-6 { 1.0 } else { *scale };
                // Inverse transform to local object space
                let inv_rot = rotation.inverse();
                let local_p = (inv_rot * (p - *translation)) / s;
                let d = child.distance(local_p);
                d * s
            }

            Self::Boolean { op, left, right } => {
                let d1 = left.distance(p);
                let d2 = right.distance(p);
                op.combine(d1, d2)
            }

            Self::DomainWarp { op, child } => {
                let warped_p = op.warp_point(p);
                let base_d = child.distance(warped_p);
                op.modify_distance(base_d)
            }
        }
    }

    /// Computes the outward surface normal at point p using central differences
    pub fn normal(&self, p: Vec3, eps: f32) -> Vec3 {
        let eps = eps.max(1e-5);
        let dx =
            self.distance(vec3(p.x + eps, p.y, p.z)) - self.distance(vec3(p.x - eps, p.y, p.z));
        let dy =
            self.distance(vec3(p.x, p.y + eps, p.z)) - self.distance(vec3(p.x, p.y - eps, p.z));
        let dz =
            self.distance(vec3(p.x, p.y, p.z + eps)) - self.distance(vec3(p.x, p.y, p.z - eps));
        vec3(dx, dy, dz).normalize_or_zero()
    }
}
