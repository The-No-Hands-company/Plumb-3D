//! 3D Curve / Path brush stroke projection for rivets, stitches, welds, and trim lines.

use core_math::Vec3;
use geo_kernel::PaintBlendMode;

use crate::layer_stack::PainterLayer;
use crate::world_brush::{stamp_world_space_dab, WorldPositionCache};

/// Interpolates along 3D anchor `points` at uniform `spacing` and stamps dabs in world space.
pub fn stamp_curve_stroke_3d(
    cache: &WorldPositionCache,
    layer: &mut PainterLayer,
    points: &[Vec3],
    spacing: f32,
    radius_3d: f32,
    strength: f32,
    color_rgba: [u8; 4],
    blend_mode: PaintBlendMode,
) -> usize {
    if points.len() < 2 {
        return 0;
    }
    let step = spacing.max(0.02);
    let mut stamped = 0usize;
    for seg in points.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let dist = (b - a).length();
        let steps = ((dist / step).ceil() as usize).clamp(1, 128);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = a.lerp(b, t);
            stamp_world_space_dab(
                cache,
                &mut layer.albedo,
                p,
                radius_3d,
                strength,
                color_rgba,
                blend_mode,
            );
            stamped += 1;
        }
    }
    stamped
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_stamp_curve_stroke_3d_should_stamp_interpolated_points() {
        let mut cube = create_cube(2.0);
        for he in cube.half_edges.values_mut() {
            he.loop_uv = None;
        }
        for v in cube.vertices.values_mut() {
            let u_off = if v.position.z >= 0.0 { 0.05 } else { 0.55 };
            v.uv = core_math::vec2((v.position.x + 1.0) * 0.18 + u_off, (v.position.y + 1.0) * 0.4 + 0.1);
        }
        let cache = WorldPositionCache::build(&cube, 32, 32);
        let p0 = cache.positions.iter().flatten().next().copied().unwrap_or(Vec3::ZERO);
        let p1 = cache.positions.iter().flatten().last().copied().unwrap_or(Vec3::ZERO);
        let mut layer = PainterLayer::new("Curve", 32, 32, [20, 20, 20, 255]);
        let count = stamp_curve_stroke_3d(
            &cache,
            &mut layer,
            &[p0, p1],
            0.2,
            0.5,
            1.0,
            [250, 200, 90, 255],
            PaintBlendMode::Mix,
        );
        assert!(count >= 2);
        assert!(layer.albedo.data.iter().any(|px| px[0] > 200));
    }
}
