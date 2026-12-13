//! Direct Interactive SDF Studio Window (MagicaCSG / Womp Style).

use core_math::{vec3, Aabb, Quat, Vec3};
use geo_kernel::{
    DualContouringConfig, DualContouringExtractor, SdfBooleanOp, SdfNode, SdfPrimitive,
};
use graph_engine::NodeId;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfStudioShape {
    Sphere,
    Box,
    Cylinder,
    Torus,
    Capsule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfStudioOp {
    SmoothUnion,
    SmoothSubtract,
    SmoothIntersect,
    Union,
    Subtract,
    Intersect,
}

impl SdfStudioOp {
    pub fn label(self) -> &'static str {
        match self {
            Self::SmoothUnion => "Blend (+)",
            Self::SmoothSubtract => "Smooth Cut (-)",
            Self::SmoothIntersect => "Smooth Int (&)",
            Self::Union => "Union (+)",
            Self::Subtract => "Cut (-)",
            Self::Intersect => "Int (&)",
        }
    }

    pub fn to_kernel(self, k: f32) -> SdfBooleanOp {
        match self {
            Self::SmoothUnion => SdfBooleanOp::SmoothUnion {
                smoothing: k.max(0.01),
            },
            Self::SmoothSubtract => SdfBooleanOp::SmoothDifference {
                smoothing: k.max(0.01),
            },
            Self::SmoothIntersect => SdfBooleanOp::SmoothIntersection {
                smoothing: k.max(0.01),
            },
            Self::Union => SdfBooleanOp::Union,
            Self::Subtract => SdfBooleanOp::Difference,
            Self::Intersect => SdfBooleanOp::Intersection,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SdfStudioItem {
    pub id: u64,
    pub name: String,
    pub shape: SdfStudioShape,
    pub op: SdfStudioOp,
    pub smooth_k: f32,
    pub center: Vec3,
    pub radius: f32,
    pub extents: Vec3,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SdfStudioState {
    pub is_open: bool,
    pub items: Vec<SdfStudioItem>,
    pub next_id: u64,
    pub resolution: usize,
    pub target_node: Option<NodeId>,
    pub selected_id: Option<u64>,
    pub dragging_id: Option<u64>,
    pub resizing: bool,
}

impl Default for SdfStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            items: Vec::new(),
            next_id: 1,
            resolution: 26,
            target_node: None,
            selected_id: None,
            dragging_id: None,
            resizing: false,
        }
    }
}

impl SdfStudioState {
    pub fn add_item(&mut self, shape: SdfStudioShape, op: SdfStudioOp, center: Vec3) {
        let id = self.next_id;
        self.next_id += 1;
        let label = match shape {
            SdfStudioShape::Sphere => "BlobSphere",
            SdfStudioShape::Box => "BlobBox",
            SdfStudioShape::Cylinder => "BlobCyl",
            SdfStudioShape::Torus => "BlobTorus",
            SdfStudioShape::Capsule => "BlobCapsule",
        };
        self.items.push(SdfStudioItem {
            id,
            name: format!("{}_{}", label, id),
            shape,
            op,
            smooth_k: 0.35,
            center,
            radius: 0.85,
            extents: vec3(0.85, 0.85, 0.85),
            enabled: true,
        });
    }

    /// Evaluates all enabled SDF items into a watertight Dual-Contouring BMesh.
    pub fn evaluate_mesh(&self) -> geo_kernel::Mesh {
        let mut root: Option<SdfNode> = None;
        let mut min_pt = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max_pt = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);

        for item in self.items.iter().filter(|i| i.enabled) {
            let prim = match item.shape {
                SdfStudioShape::Sphere => SdfPrimitive::Sphere {
                    radius: item.radius.max(0.05),
                },
                SdfStudioShape::Box => SdfPrimitive::BoxExact {
                    half_extents: item.extents.max(Vec3::splat(0.05)),
                },
                SdfStudioShape::Cylinder => SdfPrimitive::Cylinder {
                    radius: item.radius.max(0.05),
                    half_height: item.extents.y.max(0.05),
                },
                SdfStudioShape::Torus => SdfPrimitive::Torus {
                    major_radius: item.radius.max(0.15),
                    minor_radius: (item.extents.x * 0.35).max(0.05),
                },
                SdfStudioShape::Capsule => SdfPrimitive::Capsule {
                    a: vec3(0.0, -item.extents.y * 0.6, 0.0),
                    b: vec3(0.0, item.extents.y * 0.6, 0.0),
                    radius: (item.radius * 0.55).max(0.05),
                },
            };
            let leaf = SdfNode::Transform {
                translation: item.center,
                rotation: Quat::IDENTITY,
                scale: 1.0,
                child: Box::new(SdfNode::primitive(prim)),
            };
            let pad = item.radius.max(item.extents.max_element()) + item.smooth_k + 0.6;
            min_pt = min_pt.min(item.center - Vec3::splat(pad));
            max_pt = max_pt.max(item.center + Vec3::splat(pad));

            root = Some(match root {
                None => leaf,
                Some(acc) => SdfNode::Boolean {
                    op: item.op.to_kernel(item.smooth_k),
                    left: Box::new(acc),
                    right: Box::new(leaf),
                },
            });
        }

        let Some(sdf_root) = root else {
            return geo_kernel::Mesh::new();
        };
        let cfg = DualContouringConfig {
            bounds: Aabb::new(min_pt, max_pt),
            resolution: [self.resolution; 3],
            normal_eps: 0.002,
            sharp_features: true,
        };
        DualContouringExtractor::extract(&sdf_root, &cfg)
    }
}
