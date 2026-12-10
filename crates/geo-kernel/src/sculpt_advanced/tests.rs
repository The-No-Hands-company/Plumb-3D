use core_math::Vec3;

use crate::primitives::Primitives;
use crate::sculpt::{BrushAlphaTexture, SculptBrush, SculptSettings};

    fn mk_settings(brush: SculptBrush) -> SculptSettings {
        SculptSettings { brush, radius: 2.0, strength: 0.8, ..Default::default() }
    }

    #[test]
    fn test_trim_dynamic_affects_mesh() {
        let mut cube = Primitives::create_cube(2.0);
        assert!(cube.apply_advanced_brush_step(Vec3::Y, Vec3::Y, &mk_settings(SculptBrush::TrimDynamic), None) > 0);
    }

    #[test]
    fn test_trim_flat_clips_above_plane() {
        let mut cube = Primitives::create_cube(2.0);
        assert!(cube.apply_advanced_brush_step(Vec3::ZERO, Vec3::Y, &mk_settings(SculptBrush::TrimFlat), None) > 0);
    }

    #[test]
    fn test_gradient_mask_in_bounds() {
        let mut cube = Primitives::create_cube(2.0);
        let n = cube.apply_advanced_brush_step(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            &mk_settings(SculptBrush::GradientMask),
            None,
        );
        assert!(n > 0);
        for v in cube.vertices.values() {
            assert!(v.sculpt_mask >= 0.0);
            assert!(v.sculpt_mask <= 1.0);
        }
    }

    #[test]
    fn test_flood_fill_mask_in_bounds() {
        let mut cube = Primitives::create_cube(2.0);
        let n = cube.apply_advanced_brush_step(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            &mk_settings(SculptBrush::FloodFillMask),
            None,
        );
        assert!(n > 0);
        for v in cube.vertices.values() {
            assert!(v.sculpt_mask >= 0.0);
            assert!(v.sculpt_mask <= 1.0);
        }
    }

    #[test]
    fn test_trim_flat_inverted() {
        let mut cube = Primitives::create_cube(2.0);
        let mut s = mk_settings(SculptBrush::TrimFlat);
        s.invert = true;
        let n = cube.apply_advanced_brush_step(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            &s,
            None,
        );
        assert!(n > 0);
    }

    #[test]
    fn test_blob_and_elastic_move_brushes() {
        let mut cube = Primitives::create_cube(2.0);
        let n_blob = cube.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Blob),
            None,
        );
        assert!(n_blob > 0);

        let n_elastic = cube.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::ElasticMove),
            Some(Vec3::new(0.2, 0.3, 0.0)),
        );
        assert!(n_elastic > 0);
    }

    #[test]
    fn test_clay_strips_and_slide_relax_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let n_strips = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::ClayStrips),
            Some(Vec3::new(0.15, 0.0, 0.0)),
        );
        assert!(n_strips > 0);

        let n_relax = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::SlideRelax),
            None,
        );
        assert!(n_relax > 0);
    }

    #[test]
    fn test_twist_and_nudge_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let n_twist = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Twist),
            None,
        );
        assert!(n_twist > 0);

        let n_nudge = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Nudge),
            Some(Vec3::new(0.12, 0.05, 0.0)),
        );
        assert!(n_nudge > 0);
    }

    #[test]
    fn test_layer_and_thumb_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let n_layer = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Layer),
            None,
        );
        assert!(n_layer > 0);

        let n_thumb = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Thumb),
            Some(Vec3::new(0.15, 0.02, 0.0)),
        );
        assert!(n_thumb > 0);
    }

    #[test]
    fn test_expanded_sculpt_brushes() {
        let mut cube = Primitives::create_cube(2.0);
        for brush in [
            SculptBrush::ClayBuildup,
            SculptBrush::Scrape,
            SculptBrush::Polish,
            SculptBrush::Cloth,
        ] {
            let n = cube.apply_sculpt_brush(
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::Y,
                &mk_settings(brush),
                Some(Vec3::new(0.1, 0.0, 0.0)),
            );
            assert!(n > 0);
        }
    }

    #[test]
    fn test_fill_and_multiplane_scrape_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let n_fill = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::Fill),
            None,
        );
        assert!(n_fill > 0);

        let n_multi = sphere.apply_sculpt_brush(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &mk_settings(SculptBrush::MultiPlaneScrape),
            Some(Vec3::new(0.1, 0.0, 0.0)),
        );
        assert!(n_multi > 0);
    }

    #[test]
    fn test_cavity_automask_attenuates_concavities() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 12, 12);
        // Push the top pole inward to create a local concavity
        let top_vk = mesh.vertices.iter()
            .max_by(|a, b| a.1.position.y.total_cmp(&b.1.position.y))
            .map(|(k, _)| k)
            .unwrap();
        if let Some(v) = mesh.vertices.get_mut(top_vk) {
            v.position.y -= 0.35;
        }
        mesh.update_normals();
        let mut s_plain = mk_settings(SculptBrush::Draw);
        s_plain.radius = 0.6;
        let mut s_cav = s_plain.clone();
        s_cav.automask_cavity = true;

        let plain_w = mesh.gather_sculpt_affected(Vec3::new(0.0, 0.65, 0.0), Vec3::Y, &s_plain)
            .into_iter().find(|(k, _, _)| *k == top_vk).map(|(_, _, w)| w).unwrap_or(0.0);
        let cav_w = mesh.gather_sculpt_affected(Vec3::new(0.0, 0.65, 0.0), Vec3::Y, &s_cav)
            .into_iter().find(|(k, _, _)| *k == top_vk).map(|(_, _, w)| w).unwrap_or(0.0);
        assert!(cav_w < plain_w, "cavity automask should attenuate concave vertex weight");
    }

    #[test]
    fn test_alpha_projection_orientation_invariant() {
        let sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let mut s = mk_settings(SculptBrush::Draw);
        s.alpha = BrushAlphaTexture::HexGrid;
        s.radius = 0.8;
        let x_wall = sphere.gather_sculpt_affected(Vec3::X, Vec3::X, &s);
        let y_top = sphere.gather_sculpt_affected(Vec3::Y, Vec3::Y, &s);
        assert!(!x_wall.is_empty());
        assert!(!y_top.is_empty());
    }

    #[test]
    fn test_draw_sharp_and_displace_noise_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let n_sharp = sphere.apply_sculpt_brush(
            Vec3::Y,
            Vec3::Y,
            &mk_settings(SculptBrush::DrawSharp),
            Some(Vec3::new(0.1, 0.0, 0.0)),
        );
        assert!(n_sharp > 0);

        let n_noise = sphere.apply_sculpt_brush(
            Vec3::Y,
            Vec3::Y,
            &mk_settings(SculptBrush::DisplaceNoise),
            None,
        );
        assert!(n_noise > 0);
    }
