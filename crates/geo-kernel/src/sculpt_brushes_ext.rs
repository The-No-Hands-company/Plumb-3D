//! Extended Generation 2.5+ Sculpt Brushes (Taubin Volume-Preserving Fairing & Vortex Spiral).

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::{SculptBrush, SculptSettings};

impl Mesh {
    pub(crate) fn apply_ext_brush_step(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
        motion_delta: Option<Vec3>,
    ) -> usize {
        let r = settings.radius.max(1e-4);
        let str_mag = settings.strength;
        let sign = if settings.invert { -1.0_f32 } else { 1.0 };
        let affected = self.gather_sculpt_affected(hit_point, hit_normal, settings);
        if affected.is_empty() {
            return 0;
        }
        let count = affected.len();

        match settings.brush {
            SculptBrush::Fairing => {
                // Two-pass Taubin (lambda = +0.5, mu = -0.52) volume-preserving smoothing
                self.taubin_pass(&affected, (0.5 * str_mag).clamp(0.0, 0.85));
                self.taubin_pass(&affected, (-0.52 * str_mag).clamp(-0.85, 0.0));
            }
            SculptBrush::Vortex => {
                let axis = hit_normal.normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let angle = str_mag * 0.55 * sign * weight;
                        let (sin_a, cos_a) = angle.sin_cos();
                        let rel = v.position - hit_point;
                        let rotated = rel * cos_a
                            + axis.cross(rel) * sin_a
                            + axis * (axis.dot(rel) * (1.0 - cos_a));
                        let radial = rotated - axis * rotated.dot(axis);
                        let pinch = -radial * (str_mag * 0.14 * weight).clamp(0.0, 0.45);
                        let lift = axis * (str_mag * 0.06 * sign * weight);
                        v.position = hit_point + rotated + pinch + lift;
                    }
                }
            }
            SculptBrush::Chisel => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let stroke_dir = if proj_t.length_squared() > 1e-6 {
                    proj_t.normalize()
                } else {
                    let fb = if hit_normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    fb.cross(hit_normal).normalize_or_zero()
                };
                let side_axis = hit_normal.cross(stroke_dir).normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let local = v.position - hit_point;
                        let side_d = (local.dot(side_axis).abs() / r).clamp(0.0, 1.0);
                        let v_profile = (1.0 - side_d).clamp(0.0, 1.0);
                        let carve = -hit_normal * (str_mag * sign * 0.14 * v_profile * weight);
                        v.position += carve;
                    }
                }
            }
            SculptBrush::Ridge => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let local = v.position - hit_point;
                        let tangent = local - hit_normal * local.dot(hit_normal);
                        let lift = hit_normal * (str_mag * sign * 0.12 * weight * weight);
                        let pinch = -tangent * (str_mag * 0.24 * weight).clamp(0.0, 0.45);
                        v.position += lift + pinch;
                    }
                }
            }
            _ => {}
        }

        self.update_normals_region(hit_point, r * 1.5);
        count
    }

    fn taubin_pass(&mut self, affected: &[(VertexKey, f32, f32)], factor: f32) {
        let mut updates: Vec<(VertexKey, Vec3)> = Vec::with_capacity(affected.len());
        for &(vk, _, weight) in affected {
            let v = &self.vertices[vk];
            let mut sum = Vec3::ZERO;
            let mut n_count = 0usize;
            for &he_key in &v.half_edges {
                if let Some(n_vert) = self
                    .half_edges
                    .get(he_key)
                    .and_then(|he| self.vertices.get(he.target))
                {
                    sum += n_vert.position;
                    n_count += 1;
                }
            }
            if n_count > 0 {
                let laplacian = (sum / n_count as f32) - v.position;
                let alpha = (factor * weight).clamp(-0.85, 0.85);
                updates.push((vk, v.position + laplacian * alpha));
            }
        }
        for (vk, pos) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::sculpt::{BrushFalloff, SculptBrush, SculptSettings};

    #[test]
    fn test_fairing_and_vortex_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let s_fair = SculptSettings { brush: SculptBrush::Fairing, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_fair, None) > 0);

        let s_vortex = SculptSettings { brush: SculptBrush::Vortex, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_vortex, None) > 0);
    }

    #[test]
    fn test_chisel_and_ridge_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let s_chisel = SculptSettings { brush: SculptBrush::Chisel, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_chisel, Some(Vec3::X * 0.1)) > 0);

        let s_ridge = SculptSettings { brush: SculptBrush::Ridge, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_ridge, None) > 0);
    }

    #[test]
    fn test_brush_falloff_curves() {
        for f in [
            BrushFalloff::Smooth, BrushFalloff::Spherical, BrushFalloff::Linear,
            BrushFalloff::Sharp, BrushFalloff::Constant, BrushFalloff::Gaussian, BrushFalloff::Root,
        ] {
            assert!((f.evaluate(0.0) - 1.0).abs() < 1e-5 && (0.0..=1.0).contains(&f.evaluate(0.5)));
        }
        assert_eq!(BrushFalloff::Constant.evaluate(0.99), 1.0);
        assert!((BrushFalloff::Root.evaluate(0.25) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_auto_smooth_and_stroke_spacing_defaults() {
        let mut s = SculptSettings::default();
        assert_eq!(s.auto_smooth, 0.0);
        assert!((s.stroke_spacing - 0.28).abs() < 1e-5);
        s.auto_smooth = 0.5;
        let mut sphere = Primitives::create_uv_sphere(1.0, 10, 10);
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s, None) > 0);
    }
}
