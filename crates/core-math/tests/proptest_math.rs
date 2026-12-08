use core_math::{to_camera_relative_f32, Aabb, Mat4, Quat, Transform, Vec3};
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_aabb_merge_contains_both_inputs(
        ax0 in -100.0f32..100.0,
        ay0 in -100.0f32..100.0,
        az0 in -100.0f32..100.0,
        bx0 in -100.0f32..100.0,
        by0 in -100.0f32..100.0,
        bz0 in -100.0f32..100.0,
    ) {
        let mut a = Aabb::EMPTY;
        a.extend_point(Vec3::new(ax0, ay0, az0));
        let mut b = Aabb::EMPTY;
        b.extend_point(Vec3::new(bx0, by0, bz0));
        let merged = a.merge(&b);
        prop_assert!(merged.min.x <= ax0 && merged.max.x >= ax0);
        prop_assert!(merged.min.x <= bx0 && merged.max.x >= bx0);
        prop_assert!(merged.min.y <= ay0 && merged.max.y >= ay0);
        prop_assert!(merged.min.z <= bz0 && merged.max.z >= bz0);
    }

    #[test]
    fn prop_camera_relative_f32_preserves_submillimeter_offset_far_from_origin(
        eye_x in -1e7_f64..1e7_f64,
        dx in -10.0_f64..10.0_f64,
        dy in -10.0_f64..10.0_f64,
        dz in -10.0_f64..10.0_f64,
    ) {
        let rel = to_camera_relative_f32([eye_x + dx, dy, dz], [eye_x, 0.0, 0.0]);
        prop_assert!((rel.x - dx as f32).abs() < 1e-4);
        prop_assert!((rel.y - dy as f32).abs() < 1e-4);
        prop_assert!((rel.z - dz as f32).abs() < 1e-4);
    }

    #[test]
    fn prop_transform_matrix_inverse_roundtrips_point(
        tx in -50.0f32..50.0,
        ty in -50.0f32..50.0,
        tz in -50.0f32..50.0,
        angle in -3.14f32..3.14,
        px in -10.0f32..10.0,
        py in -10.0f32..10.0,
        pz in -10.0f32..10.0,
    ) {
        let t = Transform {
            translation: Vec3::new(tx, ty, tz),
            rotation: Quat::from_rotation_y(angle),
            scale: Vec3::ONE,
        };
        let m: Mat4 = t.to_matrix();
        let inv = m.inverse();
        let p = Vec3::new(px, py, pz);
        let roundtrip = inv.transform_point3(m.transform_point3(p));
        prop_assert!((roundtrip - p).length() < 1e-3);
    }
}
