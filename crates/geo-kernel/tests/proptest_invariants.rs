use core_math::Vec3;
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::{compute_mass_properties, MaterialDensity};
use geo_kernel::loose_parts::merge_meshes;
use geo_kernel::Primitives;
use proptest::prelude::*;

fn assert_mesh_finite(mesh: &geo_kernel::Mesh) {
    for v in mesh.vertices.values() {
        assert!(v.position.x.is_finite(), "non-finite x: {}", v.position.x);
        assert!(v.position.y.is_finite(), "non-finite y: {}", v.position.y);
        assert!(v.position.z.is_finite(), "non-finite z: {}", v.position.z);
    }
}

proptest! {
    #[test]
    fn prop_cube_volume_and_finiteness(size in 0.05f32..100.0f32) {
        let cube = Primitives::create_cube(size);
        prop_assert_eq!(cube.vertices.len(), 8);
        prop_assert_eq!(cube.faces.len(), 6);
        assert_mesh_finite(&cube);

        let props = compute_mass_properties(&cube, MaterialDensity::Aluminum6061);
        let expected_vol = size * size * size;
        let rel_err = (props.volume_m3 - expected_vol).abs() / expected_vol.max(1e-6);
        prop_assert!(rel_err < 1e-2, "volume mismatch: got {}, expected {}", props.volume_m3, expected_vol);
        prop_assert!(props.mass_kg > 0.0 && props.mass_kg.is_finite());
    }

    #[test]
    fn prop_uv_sphere_bounds_and_volume(
        radius in 0.1f32..50.0f32,
        segs in 6u32..20u32,
        rings in 4u32..14u32,
    ) {
        let sphere = Primitives::create_uv_sphere(radius, segs, rings);
        assert_mesh_finite(&sphere);
        prop_assert!(!sphere.faces.is_empty());

        let (bb_min, bb_max) = sphere.bounding_box();
        let tol = radius * 1e-3 + 1e-4;
        prop_assert!(bb_min.x >= -radius - tol && bb_max.x <= radius + tol);
        prop_assert!(bb_min.y >= -radius - tol && bb_max.y <= radius + tol);
        prop_assert!(bb_min.z >= -radius - tol && bb_max.z <= radius + tol);

        let props = compute_mass_properties(&sphere, MaterialDensity::StructuralSteel);
        prop_assert!(props.volume_m3 > 0.0 && props.volume_m3.is_finite());
    }

    #[test]
    fn prop_merge_meshes_conserves_counts(s1 in 0.2f32..10.0f32, s2 in 0.2f32..10.0f32) {
        let a = Primitives::create_cube(s1);
        let b = Primitives::create_cube(s2);
        let expected_v = a.vertices.len() + b.vertices.len();
        let expected_f = a.faces.len() + b.faces.len();

        let merged = merge_meshes(&[a, b]);
        assert_mesh_finite(&merged);
        prop_assert_eq!(merged.vertices.len(), expected_v);
        prop_assert_eq!(merged.faces.len(), expected_f);
    }

    #[test]
    fn prop_split_into_halves_produces_finite_parts(
        size in 0.5f32..20.0f32,
        axis_idx in 0usize..3usize,
    ) {
        let cube = Primitives::create_cube(size);
        let normal = match axis_idx {
            0 => Vec3::X,
            1 => Vec3::Y,
            _ => Vec3::Z,
        };
        let (front, back) = cube.split_into_halves(Vec3::ZERO, normal, true);
        assert_mesh_finite(&front);
        assert_mesh_finite(&back);
        prop_assert!(!front.faces.is_empty());
        prop_assert!(!back.faces.is_empty());
    }

    #[test]
    fn prop_boolean_union_is_finite_and_non_empty(offset in 0.1f32..0.8f32) {
        let a = Primitives::create_cube(2.0);
        let mut b = Primitives::create_cube(2.0);
        for v in b.vertices.values_mut() {
            v.position.x += offset;
        }
        b.update_normals();

        let res = a.boolean(&b, BooleanOp::Union);
        prop_assert!(res.is_ok(), "boolean union failed: {:?}", res.err());
        if let Ok(mesh) = res {
            assert_mesh_finite(&mesh);
            prop_assert!(!mesh.faces.is_empty());
        }
    }
}
