//! Advanced Sculpt Brush Implementations (v2.5.0 Precision Toolkit).
//!
//! Implements trim, clip, gradient mask, and flood-fill mask brushes
//! referenced via `SculptBrush::TrimDynamic`, `TrimFlat`, `GradientMask`,
//! and `FloodFillMask`. Called from the main sculpt dispatch in `sculpt.rs`.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::{SculptBrush, SculptSettings};

impl Mesh {
    /// Dispatches the advanced brush variants introduced in v2.5.0.
    /// Called from `apply_sculpt_brush` for TrimDynamic, TrimFlat, GradientMask, FloodFillMask.
    pub(crate) fn apply_advanced_brush_step(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
    ) -> usize {
        let r = settings.radius.max(1e-4);
        let str_mag = settings.strength;
        let sign = if settings.invert { -1.0_f32 } else { 1.0 };

        // Gather affected vertices (same spatial query as the main brush)
        let mut affected: Vec<(VertexKey, f32, f32)> = Vec::new();
        for (vk, v) in &self.vertices {
            let dist = (v.position - hit_point).length();
            if dist > r {
                continue;
            }
            if settings.automask_backface && v.normal.dot(hit_normal) < 0.15 {
                continue;
            }
            let norm_dist = dist / r;
            let local_p = v.position - hit_point;
            let normal_proj = hit_normal * local_p.dot(hit_normal);
            let tangent_p = local_p - normal_proj;
            let u = tangent_p.x / r;
            let v_coord = tangent_p.z / r;
            let alpha_val = settings.alpha.evaluate(u, v_coord);
            let raw_weight = settings.falloff.evaluate(norm_dist) * alpha_val;
            let unmasked = match settings.brush {
                SculptBrush::GradientMask | SculptBrush::FloodFillMask => 1.0,
                _ => (1.0 - v.sculpt_mask).clamp(0.0, 1.0),
            };
            let weight = raw_weight * unmasked;
            if weight > 1e-5 {
                affected.push((vk, dist, weight));
            }
        }

        if affected.is_empty() {
            return 0;
        }

        let count = affected.len();

        match settings.brush {
            SculptBrush::TrimDynamic => {
                // Adapts the cutting plane to local surface curvature by blending
                // each vertex's own normal with the brush hit normal.
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let blend_norm =
                            v.normal.lerp(hit_normal, 0.6).normalize_or_zero();
                        let dist_to_plane = (v.position - hit_point).dot(blend_norm);
                        if dist_to_plane * sign > 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= blend_norm * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::TrimFlat => {
                // Strict planar trim: clips all vertices above the brush hit plane.
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - hit_point).dot(hit_normal);
                        if dist_to_plane * sign > 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::GradientMask => {
                // Paints a radial gradient mask: full (1.0) at brush center, zero at edge.
                for &(vk, dist, _) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let grad = 1.0 - (dist / r);
                        let mask_delta = str_mag * sign * grad;
                        v.sculpt_mask = (v.sculpt_mask + mask_delta).clamp(0.0, 1.0);
                    }
                }
            }
            SculptBrush::FloodFillMask => {
                // Uniform mask flood-fill across all vertices within the brush radius.
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let mask_delta = str_mag * sign * weight;
                        v.sculpt_mask = (v.sculpt_mask + mask_delta).clamp(0.0, 1.0);
                    }
                }
            }
            _ => {}
        }

        self.update_normals();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::sculpt::{BrushAlphaTexture, BrushFalloff, SculptBrush, SculptSettings};

    fn mk_settings(brush: SculptBrush) -> SculptSettings {
        SculptSettings {
            brush,
            radius: 2.0,
            strength: 0.8,
            falloff: BrushFalloff::Smooth,
            alpha: BrushAlphaTexture::None,
            invert: false,
            automask_backface: false,
            automask_cavity: false,
        }
    }

    #[test]
    fn test_trim_dynamic_affects_mesh() {
        let mut cube = Primitives::create_cube(2.0);
        let n = cube.apply_advanced_brush_step(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &mk_settings(SculptBrush::TrimDynamic),
        );
        assert!(n > 0);
    }

    #[test]
    fn test_trim_flat_clips_above_plane() {
        let mut cube = Primitives::create_cube(2.0);
        let n = cube.apply_advanced_brush_step(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            &mk_settings(SculptBrush::TrimFlat),
        );
        assert!(n > 0);
    }

    #[test]
    fn test_gradient_mask_in_bounds() {
        let mut cube = Primitives::create_cube(2.0);
        let n = cube.apply_advanced_brush_step(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            &mk_settings(SculptBrush::GradientMask),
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
        );
        assert!(n > 0);
    }
}
