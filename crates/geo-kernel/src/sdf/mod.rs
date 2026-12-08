pub mod dual_contouring;
pub mod operations;
pub mod primitives;
pub mod qef;
pub mod tree;

pub use dual_contouring::{DualContouringConfig, DualContouringExtractor};
pub use operations::{smooth_difference, smooth_max, smooth_min, SdfBooleanOp, SdfDomainOp};
pub use primitives::SdfPrimitive;
pub use qef::{HermitePoint, QefSolver};
pub use tree::SdfNode;

/// One-call organic modeling helper: combines `(SdfPrimitive, translation, scale)` shapes
/// using `SdfBooleanOp::SmoothUnion { smoothing }` and extracts a watertight mesh via
/// Dual Contouring at `resolution³`.
#[must_use]
pub fn smooth_union_sdf_remesh(
    shapes: &[(SdfPrimitive, core_math::Vec3, f32)],
    smoothing: f32,
    bounds: core_math::Aabb,
    resolution: usize,
) -> crate::mesh::Mesh {
    let Some((first_prim, first_pos, first_scale)) = shapes.first() else {
        return crate::mesh::Mesh::new();
    };
    let mut tree = SdfNode::Transform {
        translation: *first_pos,
        rotation: core_math::Quat::IDENTITY,
        scale: *first_scale,
        child: Box::new(SdfNode::primitive(*first_prim)),
    };
    let op = SdfBooleanOp::SmoothUnion {
        smoothing: smoothing.max(1e-4),
    };
    for (prim, pos, scale) in &shapes[1..] {
        let next = SdfNode::Transform {
            translation: *pos,
            rotation: core_math::Quat::IDENTITY,
            scale: *scale,
            child: Box::new(SdfNode::primitive(*prim)),
        };
        tree = SdfNode::Boolean {
            op,
            left: Box::new(tree),
            right: Box::new(next),
        };
    }
    let res = resolution.clamp(8, 128);
    let mut mesh = DualContouringExtractor::extract(
        &tree,
        &DualContouringConfig {
            bounds,
            resolution: [res, res, res],
            normal_eps: 0.001,
            sharp_features: false,
        },
    );
    mesh.update_normals();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::{vec3, Aabb, Quat};

    #[test]
    fn test_sdf_primitive_distances() {
        let sphere = SdfPrimitive::Sphere { radius: 1.0 };
        assert!((sphere.distance(vec3(0.0, 0.0, 0.0)) - (-1.0)).abs() < 1e-5);
        assert!(sphere.distance(vec3(1.0, 0.0, 0.0)).abs() < 1e-5);
        assert!((sphere.distance(vec3(2.0, 0.0, 0.0)) - 1.0).abs() < 1e-5);

        let b = SdfPrimitive::BoxExact {
            half_extents: vec3(1.0, 2.0, 3.0),
        };
        assert!(b.distance(vec3(0.0, 0.0, 0.0)) < 0.0);
        assert!(b.distance(vec3(1.0, 2.0, 3.0)).abs() < 1e-5);
        assert!(b.distance(vec3(2.0, 2.0, 3.0)) > 0.0);

        let torus = SdfPrimitive::Torus {
            major_radius: 2.0,
            minor_radius: 0.5,
        };
        assert!((torus.distance(vec3(2.0, 0.0, 0.0)) - (-0.5)).abs() < 1e-4);
        assert!(torus.distance(vec3(2.5, 0.0, 0.0)).abs() < 1e-5);
    }

    #[test]
    fn test_sdf_boolean_operations() {
        let d1 = 0.5;
        let d2 = -0.2;

        let u = SdfBooleanOp::Union.combine(d1, d2);
        assert_eq!(u, -0.2);

        let i = SdfBooleanOp::Intersection.combine(d1, d2);
        assert_eq!(i, 0.5);

        let diff = SdfBooleanOp::Difference.combine(d1, d2);
        assert_eq!(diff, 0.5);

        let su = SdfBooleanOp::SmoothUnion { smoothing: 0.2 }.combine(d1, d2);
        assert!(su <= -0.2); // Smooth union is strictly <= min(d1, d2)
    }

    #[test]
    fn test_qef_solver_exact_corner() {
        let mut qef = QefSolver::new();
        // 3 planes intersecting at corner (0.5, 0.5, 0.5)
        let corner = vec3(0.5, 0.5, 0.5);
        qef.add(HermitePoint {
            position: corner,
            normal: vec3(1.0, 0.0, 0.0),
        });
        qef.add(HermitePoint {
            position: corner,
            normal: vec3(0.0, 1.0, 0.0),
        });
        qef.add(HermitePoint {
            position: corner,
            normal: vec3(0.0, 0.0, 1.0),
        });

        let solved = qef.solve(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0));
        assert!((solved.x - 0.5).abs() < 1e-2);
        assert!((solved.y - 0.5).abs() < 1e-2);
        assert!((solved.z - 0.5).abs() < 1e-2);
    }

    #[test]
    fn test_dual_contouring_sphere_extraction() {
        let sphere_node = SdfNode::Primitive(SdfPrimitive::Sphere { radius: 1.0 });
        let config = DualContouringConfig {
            bounds: Aabb::new(vec3(-1.5, -1.5, -1.5), vec3(1.5, 1.5, 1.5)),
            resolution: [16, 16, 16],
            normal_eps: 0.001,
            sharp_features: true,
        };

        let mesh = DualContouringExtractor::extract(&sphere_node, &config);
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.faces.is_empty());

        // Check extracted vertices lie approximately on the unit sphere
        for v in mesh.vertices.values() {
            let r = v.position.length();
            assert!((r - 1.0).abs() < 0.25, "Vertex radius was {}", r);
        }
    }

    #[test]
    fn test_dual_contouring_smooth_csg_extraction() {
        let sphere1 = SdfNode::Primitive(SdfPrimitive::Sphere { radius: 0.8 });
        let sphere2 = SdfNode::Transform {
            translation: vec3(0.6, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            scale: 1.0,
            child: Box::new(SdfNode::Primitive(SdfPrimitive::Sphere { radius: 0.8 })),
        };
        let smooth_union = SdfNode::Boolean {
            op: SdfBooleanOp::SmoothUnion { smoothing: 0.3 },
            left: Box::new(sphere1),
            right: Box::new(sphere2),
        };

        let config = DualContouringConfig {
            bounds: Aabb::new(vec3(-1.8, -1.8, -1.8), vec3(1.8, 1.8, 1.8)),
            resolution: [16, 16, 16],
            normal_eps: 0.001,
            sharp_features: true,
        };

        let mesh = DualContouringExtractor::extract(&smooth_union, &config);
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.faces.is_empty());
    }
}
