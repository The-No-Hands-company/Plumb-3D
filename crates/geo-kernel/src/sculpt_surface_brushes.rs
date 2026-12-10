//! Extended Generation 2.5+ Sculpt Brushes (Taubin Volume-Preserving Fairing & Vortex Spiral).

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::{SculptBrush, SculptSettings};

impl Mesh {
    pub(crate) fn apply_surface_brush_step(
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
            SculptBrush::Terrace => {
                let step = (r * 0.22).max(0.02);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let h = (v.position - hit_point).dot(hit_normal);
                        let q = (h / step).round() * step;
                        let alpha = (str_mag * weight).clamp(0.0, 0.9);
                        v.position += hit_normal * ((q - h) * alpha * sign);
                    }
                }
            }
            SculptBrush::Magnet => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let pull = hit_point - v.position;
                        v.position += pull * (str_mag * 0.28 * sign * weight).clamp(-0.5, 0.5);
                    }
                }
            }
            SculptBrush::Peaks => {
                let mut h_sum = 0.0_f32;
                for &(vk, _, _) in &affected {
                    if let Some(v) = self.vertices.get(vk) {
                        h_sum += (v.position - hit_point).dot(hit_normal);
                    }
                }
                let mean_h = h_sum / count as f32;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dev = (v.position - hit_point).dot(hit_normal) - mean_h;
                        v.position += hit_normal * (dev * str_mag * 0.45 * sign * weight);
                    }
                }
            }
            SculptBrush::Crumple => {
                let freq = 9.0 / r;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let p = v.position * freq;
                        let dx = (p.y * 11.3 + p.z * 17.7).sin();
                        let dy = (p.z * 13.1 + p.x * 19.3).cos();
                        let dz = (p.x * 15.7 + p.y * 23.1).sin();
                        let dir = Vec3::new(dx, dy, dz).normalize_or_zero();
                        v.position += dir * (str_mag * sign * 0.06 * weight);
                    }
                }
            }
            SculptBrush::PlanarFacet => {
                let mut n_acc = Vec3::ZERO;
                for &(vk, dist, _) in &affected {
                    if dist <= r * 0.45 {
                        if let Some(v) = self.vertices.get(vk) {
                            n_acc += v.normal;
                        }
                    }
                }
                let facet_n = if n_acc.length_squared() > 1e-6 {
                    n_acc.normalize()
                } else {
                    hit_normal.normalize_or_zero()
                };
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let signed_dist = (v.position - hit_point).dot(facet_n);
                        let alpha = (str_mag * 0.65 * weight).clamp(0.0, 0.95);
                        v.position -= facet_n * (signed_dist * alpha * sign);
                    }
                }
            }
            SculptBrush::Wave => {
                let n_dir = hit_normal.normalize_or_zero();
                for &(vk, dist, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let phase = (dist / r) * std::f32::consts::PI * 3.0;
                        let ripple = phase.sin();
                        v.position += n_dir * (ripple * str_mag * sign * 0.08 * weight);
                    }
                }
            }
            SculptBrush::Rake => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let stroke_dir = if proj_t.length_squared() > 1e-6 {
                    proj_t.normalize()
                } else {
                    let fb = if hit_normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    fb.cross(hit_normal).normalize_or_zero()
                };
                let side_axis = hit_normal.cross(stroke_dir).normalize_or_zero();
                let n_dir = hit_normal.normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let side_u = (v.position - hit_point).dot(side_axis) / r;
                        let teeth = (side_u * std::f32::consts::PI * 5.0).cos();
                        v.position += n_dir * (teeth * str_mag * sign * 0.06 * weight);
                    }
                }
            }
            SculptBrush::Spherize => {
                let n_dir = hit_normal.normalize_or_zero();
                let sphere_r = r * 0.65;
                let center = hit_point - n_dir * sphere_r;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dir = (v.position - center).normalize_or_zero();
                        let target = center + dir * sphere_r;
                        let alpha = (str_mag * 0.45 * weight).clamp(0.0, 0.9);
                        v.position = v.position + (target - v.position) * (alpha * sign);
                    }
                }
            }
            SculptBrush::Scales => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let stroke_dir = if proj_t.length_squared() > 1e-6 {
                    proj_t.normalize()
                } else {
                    let fb = if hit_normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    fb.cross(hit_normal).normalize_or_zero()
                };
                let side_axis = hit_normal.cross(stroke_dir).normalize_or_zero();
                let n_dir = hit_normal.normalize_or_zero();
                let scale_size = (r * 0.35).max(0.02);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let local = v.position - hit_point;
                        let row = (local.dot(stroke_dir) / scale_size).floor();
                        let u_fwd = (local.dot(stroke_dir) / scale_size).rem_euclid(1.0);
                        let u_side = (local.dot(side_axis) / scale_size + row * 0.5).rem_euclid(1.0);
                        let arch = (1.0 - (u_side - 0.5).abs() * 2.0).clamp(0.0, 1.0);
                        let shingle = u_fwd.clamp(0.0, 1.0) * arch;
                        v.position += n_dir * (shingle * str_mag * sign * 0.08 * weight);
                    }
                }
            }
            SculptBrush::Trench => {
                let n_dir = hit_normal.normalize_or_zero();
                for &(vk, dist, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let t = (dist / r).clamp(0.0, 1.0);
                        let profile = if t < 0.58 { -1.0 } else { 0.45 * (1.0 - (t - 0.78).abs() / 0.22).max(0.0) };
                        v.position += n_dir * (profile * str_mag * sign * 0.09 * weight);
                    }
                }
            }
            SculptBrush::Chamfer => {
                let mut mean_n = Vec3::ZERO;
                for &(vk, _, _) in &affected {
                    if let Some(v) = self.vertices.get(vk) {
                        mean_n += v.normal;
                    }
                }
                let mean_n = if mean_n.length_squared() > 1e-6 {
                    mean_n.normalize()
                } else {
                    hit_normal.normalize_or_zero()
                };
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let curv = (1.0 - v.normal.dot(mean_n).clamp(-1.0, 1.0)) * 0.5;
                        let h = (v.position - hit_point).dot(mean_n);
                        let alpha = (curv * 2.2 * str_mag * weight).clamp(0.0, 0.85);
                        v.position -= mean_n * (h * alpha * sign);
                    }
                }
            }
            SculptBrush::Pore => {
                let freq = 14.0 / r;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let p = v.position * freq;
                        let cell = Vec3::new(p.x.round(), p.y.round(), p.z.round());
                        let d2 = (p - cell).length_squared();
                        let pit = (1.0 - d2 * 3.2).clamp(0.0, 1.0);
                        let n_dir = v.normal.normalize_or_zero();
                        v.position -= n_dir * (pit * pit * str_mag * sign * 0.07 * weight);
                    }
                }
            }
            _ => {}
        }

        self.update_normals_region(hit_point, r * 1.5);
        count
    }

    fn taubin_pass(&mut self, affected: &[(VertexKey, f32, f32)], factor: f32) {
        let eval_vert = |&(vk, _, weight): &(VertexKey, f32, f32)| -> Option<(VertexKey, Vec3)> {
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
            if n_count == 0 {
                return None;
            }
            let laplacian = (sum / n_count as f32) - v.position;
            let alpha = (factor * weight).clamp(-0.85, 0.85);
            Some((vk, v.position + laplacian * alpha))
        };
        let updates: Vec<(VertexKey, Vec3)> = if affected.len() > 256 {
            use rayon::prelude::*;
            affected.par_iter().filter_map(eval_vert).collect()
        } else {
            affected.iter().filter_map(eval_vert).collect()
        };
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
    use crate::sculpt::{BrushAlphaTexture, BrushFalloff, LazyMouse, SculptBrush, SculptSettings};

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
    fn test_terrace_and_magnet_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let s_terrace = SculptSettings { brush: SculptBrush::Terrace, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_terrace, None) > 0);

        let s_magnet = SculptSettings { brush: SculptBrush::Magnet, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_magnet, None) > 0);
    }

    #[test]
    fn test_peaks_and_crumple_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let s_peaks = SculptSettings { brush: SculptBrush::Peaks, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_peaks, None) > 0);

        let s_crumple = SculptSettings { brush: SculptBrush::Crumple, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_crumple, None) > 0);
    }

    #[test]
    fn test_planar_facet_and_wave_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 14, 14);
        let s_facet = SculptSettings { brush: SculptBrush::PlanarFacet, radius: 1.5, strength: 0.8, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_facet, None) > 0);

        let s_wave = SculptSettings { brush: SculptBrush::Wave, radius: 1.5, strength: 0.8, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_wave, None) > 0);
    }

    #[test]
    fn test_rake_and_spherize_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 14, 14);
        let s_rake = SculptSettings { brush: SculptBrush::Rake, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_rake, Some(Vec3::X)) > 0);

        let s_spherize = SculptSettings { brush: SculptBrush::Spherize, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_spherize, None) > 0);
    }

    #[test]
    fn test_scales_and_trench_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 14, 14);
        let s_scales = SculptSettings { brush: SculptBrush::Scales, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_scales, Some(Vec3::X)) > 0);

        let s_trench = SculptSettings { brush: SculptBrush::Trench, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_trench, None) > 0);
    }

    #[test]
    fn test_chamfer_and_pore_brushes() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 14, 14);
        let s_chamfer = SculptSettings { brush: SculptBrush::Chamfer, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_chamfer, None) > 0);

        let s_pore = SculptSettings { brush: SculptBrush::Pore, radius: 1.5, strength: 0.7, ..Default::default() };
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s_pore, None) > 0);
    }

    #[test]
    fn test_brush_alpha_textures() {
        assert_eq!(BrushAlphaTexture::None.evaluate(0.5, 0.5), 1.0);
        assert!((0.1..=1.0).contains(&BrushAlphaTexture::Tile.evaluate(0.2, 0.3)));
        assert!((0.05..=1.0).contains(&BrushAlphaTexture::Scales.evaluate(0.1, 0.2)));
        assert!((0.25..=1.0).contains(&BrushAlphaTexture::Noise.evaluate(0.4, 0.7)));
        assert!((0.1..=1.0).contains(&BrushAlphaTexture::Bark.evaluate(0.3, 0.2)));
        assert!((0.15..=1.0).contains(&BrushAlphaTexture::HexGrid.evaluate(0.3, 0.2)));
    }

    #[test]
    fn test_lazy_mouse_stabilizer() {
        let mut lazy = LazyMouse { enabled: true, radius: 0.5, elasticity: 0.5, current_pos: None };
        let p0 = Vec3::ZERO;
        assert_eq!(lazy.update(p0), (p0, Vec3::ZERO));
        assert_eq!(lazy.update(core_math::vec3(0.2, 0.0, 0.0)), (p0, Vec3::ZERO));
        let (pos_drag, dir_drag) = lazy.update(core_math::vec3(1.5, 0.0, 0.0));
        assert!(pos_drag.x > 0.0 && (dir_drag.x - 1.0).abs() < 1e-5);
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
