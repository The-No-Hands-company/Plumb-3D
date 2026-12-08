use core_math::Vec3;
use geo_nodes::nodes::{GeoNodeOp, ResampleCurveNode, SceneTimeNode, TrimCurveNode};
use geo_nodes::types::{PointInstance, SocketValue};
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_resample_and_trim_curve_preserve_finite_points_and_bounds(
        x1 in 0.5_f32..50.0,
        y1 in -20.0_f32..20.0,
        count in 2_i64..64,
        start in 0.0_f32..0.45,
        end in 0.55_f32..1.0,
    ) {
        let pts = vec![
            PointInstance::new(Vec3::ZERO, Vec3::X),
            PointInstance::new(Vec3::new(x1, y1, 0.0), Vec3::X),
        ];
        let res = ResampleCurveNode
            .execute(&[SocketValue::Points(pts), SocketValue::Int(count)])
            .expect("resample execute");
        let r_pts = res[0].as_points().expect("points");
        prop_assert_eq!(r_pts.len(), count as usize);
        for p in r_pts {
            prop_assert!(p.position.is_finite());
        }

        let trimmed = TrimCurveNode
            .execute(&[
                SocketValue::Points(r_pts.to_vec()),
                SocketValue::Float(start),
                SocketValue::Float(end),
            ])
            .expect("trim execute");
        let t_pts = trimmed[0].as_points().expect("trimmed points");
        prop_assert!(!t_pts.is_empty());
        prop_assert!(t_pts.len() <= r_pts.len());
    }

    #[test]
    fn prop_scene_time_node_produces_finite_seconds_and_frames(
        sec in -1000.0_f32..1000.0,
        fps in 1.0_f32..240.0,
    ) {
        let out = SceneTimeNode::default()
            .execute(&[SocketValue::Float(sec), SocketValue::Float(fps)])
            .expect("scene time execute");
        let s = out[0].as_float();
        let f = out[1].as_float();
        prop_assert!(s.is_finite());
        prop_assert!(f.is_finite());
        prop_assert!((f - s * fps).abs() < 1e-2);
    }
}
