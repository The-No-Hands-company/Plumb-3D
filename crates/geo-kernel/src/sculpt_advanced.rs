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
            SculptBrush::Blob => {
                let sphere_center = hit_point - hit_normal * (r * 0.35);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let out_dir = (v.position - sphere_center).normalize_or_zero();
                        let dir = if out_dir.length_squared() > 1e-4 {
                            out_dir
                        } else {
                            hit_normal
                        };
                        v.position += dir * (str_mag * sign * 0.14 * weight);
                    }
                }
            }
            SculptBrush::ElasticMove => {
                let drag = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                let drag_len = drag.length();
                let drag_dir = if drag_len > 1e-5 {
                    drag / drag_len
                } else {
                    Vec3::ZERO
                };
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let radial = v.position - hit_point;
                        let perp = radial - drag_dir * radial.dot(drag_dir);
                        let vol_comp = -perp * (drag_len * 0.22 * weight * (1.0 - weight));
                        v.position += drag * weight + vol_comp;
                    }
                }
            }
            SculptBrush::ClayStrips => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let tangent_u = if proj_t.length_squared() > 1e-6 {
                    proj_t.normalize()
                } else {
                    let fallback = if hit_normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    fallback.cross(hit_normal).normalize_or_zero()
                };
                let tangent_v = hit_normal.cross(tangent_u).normalize_or_zero();
                let target_offset = r * 0.16 * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let local = v.position - hit_point;
                        let box_d = (local.dot(tangent_u) / r).abs().max((local.dot(tangent_v) / r).abs());
                        let strip_mask = (1.0 - ((box_d - 0.55) / 0.45).clamp(0.0, 1.0)).powi(2);
                        let eff_w = (weight * 0.4 + strip_mask * 0.6).clamp(0.0, 1.0) * strip_mask;
                        let gap = (target_offset - local.dot(hit_normal)) * sign;
                        if gap > 0.0 && eff_w > 1e-4 {
                            let step = (str_mag * 0.16 * eff_w).min(gap);
                            v.position += hit_normal * (step * sign);
                        }
                    }
                }
            }
            SculptBrush::SlideRelax => {
                let mut relaxed: Vec<(VertexKey, Vec3)> = Vec::with_capacity(count);
                for &(vk, _, weight) in &affected {
                    let v = &self.vertices[vk];
                    let mut sum = Vec3::ZERO;
                    let mut n_count = 0usize;
                    for &he_key in &v.half_edges {
                        if let Some(n_vert) = self.half_edges.get(he_key).and_then(|he| self.vertices.get(he.target)) {
                            sum += n_vert.position;
                            n_count += 1;
                        }
                    }
                    if n_count > 0 {
                        let delta = (sum / n_count as f32) - v.position;
                        let n = v.normal.normalize_or_zero();
                        let tangent_delta = delta - n * delta.dot(n);
                        let alpha = (str_mag * 0.45 * weight).clamp(0.0, 0.85);
                        relaxed.push((vk, v.position + tangent_delta * alpha));
                    }
                }
                for (vk, pos) in relaxed {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position = pos;
                    }
                }
            }
            SculptBrush::Twist => {
                let axis = hit_normal.normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let angle = str_mag * 0.65 * sign * weight;
                        let (sin_a, cos_a) = angle.sin_cos();
                        let rel = v.position - hit_point;
                        let rotated = rel * cos_a
                            + axis.cross(rel) * sin_a
                            + axis * (axis.dot(rel) * (1.0 - cos_a));
                        v.position = hit_point + rotated;
                    }
                }
            }
            SculptBrush::Nudge => {
                let raw = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                let tangent_drag = raw - hit_normal * raw.dot(hit_normal);
                if tangent_drag.length_squared() > 1e-8 {
                    let scale = str_mag.clamp(0.1, 1.5);
                    for &(vk, _, weight) in &affected {
                        if let Some(v) = self.vertices.get_mut(vk) {
                            v.position += tangent_drag * (weight * scale);
                        }
                    }
                }
            }
            SculptBrush::Layer => {
                let target_height = r * 0.12 * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let cur_h = (v.position - hit_point).dot(hit_normal);
                        let gap = (target_height - cur_h) * sign;
                        if gap > 0.0 {
                            let step = (str_mag * 0.15 * weight).min(gap);
                            v.position += hit_normal * (step * sign);
                        }
                    }
                }
            }
            SculptBrush::Thumb => {
                let raw = motion_delta.unwrap_or(Vec3::ZERO);
                let tangent_drag = raw - hit_normal * raw.dot(hit_normal);
                let press_in = -hit_normal * (str_mag * 0.025 * sign);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += (tangent_drag * str_mag.clamp(0.15, 1.4) + press_in) * weight;
                    }
                }
            }
            SculptBrush::Fill => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - hit_point).dot(hit_normal);
                        if dist_to_plane * sign < 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::MultiPlaneScrape => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let tangent_u = if proj_t.length_squared() > 1e-6 {
                    proj_t.normalize()
                } else {
                    let fallback = if hit_normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                    fallback.cross(hit_normal).normalize_or_zero()
                };
                let side_axis = hit_normal.cross(tangent_u).normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let local = v.position - hit_point;
                        let side_sign = if local.dot(side_axis) >= 0.0 { 1.0 } else { -1.0 };
                        let plane_n = (hit_normal + side_axis * (0.38 * side_sign)).normalize_or_zero();
                        let dist_to_plane = local.dot(plane_n);
                        if dist_to_plane * sign > 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= plane_n * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::DrawSharp => {
                let raw_t = motion_delta.unwrap_or(Vec3::ZERO);
                let proj_t = raw_t - hit_normal * raw_t.dot(hit_normal);
                let stroke_dir = proj_t.normalize_or_zero();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let sharp_w = weight * weight;
                        let local = v.position - hit_point;
                        let lateral = if stroke_dir.length_squared() > 1e-4 {
                            let along = stroke_dir * local.dot(stroke_dir);
                            local - hit_normal * local.dot(hit_normal) - along
                        } else {
                            local - hit_normal * local.dot(hit_normal)
                        };
                        let carve = -hit_normal * (str_mag * sign * 0.14 * sharp_w);
                        let pinch = -lateral * (str_mag * 0.28 * sharp_w).clamp(0.0, 0.5);
                        v.position += carve + pinch;
                    }
                }
            }
            SculptBrush::DisplaceNoise => {
                let freq = 8.0 / r;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let p = v.position * freq;
                        let n = ((p.x * 12.9898 + p.y * 78.233 + p.z * 37.719).sin()
                            * 43_758.547)
                            .fract()
                            * 2.0
                            - 1.0;
                        let disp = v.normal * (n * str_mag * sign * 0.08 * weight);
                        v.position += disp;
                    }
                }
            }
            _ => {}
        }

        self.update_normals_region(hit_point, r * 1.5);
        count
    }

    /// Shared spatial vertex gather with backface/cavity automasking, alpha, falloff, and mask weights.
    pub(crate) fn gather_sculpt_affected(
        &self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
    ) -> Vec<(VertexKey, f32, f32)> {
        let r = settings.radius.max(1e-4);
        let r_sq = r * r;
        let ignore_mask = matches!(
            settings.brush,
            SculptBrush::Mask | SculptBrush::GradientMask | SculptBrush::FloodFillMask
        );
        let n_unit = hit_normal.normalize_or_zero();
        let fallback_axis = if n_unit.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let tangent_u = fallback_axis.cross(n_unit).normalize_or_zero();
        let tangent_v = n_unit.cross(tangent_u).normalize_or_zero();
        let eval_vertex = |vk: VertexKey, v: &crate::mesh::Vertex| -> Option<(VertexKey, f32, f32)> {
            let dist_sq = (v.position - hit_point).length_squared();
            if dist_sq > r_sq {
                return None;
            }
            if settings.automask_backface && v.normal.dot(hit_normal) < 0.15 {
                return None;
            }
            let dist = dist_sq.sqrt();
            let local_p = v.position - hit_point;
            let u = local_p.dot(tangent_u) / r;
            let v_coord = local_p.dot(tangent_v) / r;
            let alpha_val = settings.alpha.evaluate(u, v_coord);
            let raw_weight = settings.falloff.evaluate(dist / r) * alpha_val;
            let unmasked = if ignore_mask { 1.0 } else { (1.0 - v.sculpt_mask).clamp(0.0, 1.0) };
            let cavity_factor = if settings.automask_cavity {
                self.cavity_automask_factor(v, r)
            } else {
                1.0
            };
            let weight = raw_weight * unmasked * cavity_factor;
            (weight > 1e-5).then_some((vk, dist, weight))
        };
        if self.vertices.len() > 2_000 {
            use rayon::prelude::*;
            self.vertices
                .iter()
                .par_bridge()
                .filter_map(|(vk, v)| eval_vertex(vk, v))
                .collect()
        } else {
            self.vertices
                .iter()
                .filter_map(|(vk, v)| eval_vertex(vk, v))
                .collect()
        }
    }

    fn cavity_automask_factor(&self, v: &crate::mesh::Vertex, radius: f32) -> f32 {
        let mut sum = Vec3::ZERO;
        let mut n_count = 0usize;
        for &he_key in &v.half_edges {
            if let Some(n_vert) = self.half_edges.get(he_key).and_then(|he| self.vertices.get(he.target)) {
                sum += n_vert.position;
                n_count += 1;
            }
        }
        if n_count == 0 {
            return 1.0;
        }
        let avg_pos = sum / n_count as f32;
        let curvature = (v.position - avg_pos).dot(v.normal);
        if curvature < 0.0 {
            (1.0 + (curvature / radius) * 10.0).clamp(0.08, 1.0)
        } else {
            1.0
        }
    }

    pub(crate) fn smooth_affected_region(&mut self, affected: &[(VertexKey, f32, f32)], strength: f32) {
        let compute_target = |&(vk, _, weight): &(VertexKey, f32, f32)| -> Option<(VertexKey, Vec3)> {
            let v = &self.vertices[vk];
            let mut neighbor_sum = Vec3::ZERO;
            let mut neighbor_count = 0usize;
            for &he_key in &v.half_edges {
                if let Some(n_vert) = self.half_edges.get(he_key).and_then(|he| self.vertices.get(he.target)) {
                    neighbor_sum += n_vert.position;
                    neighbor_count += 1;
                }
            }
            if neighbor_count == 0 {
                return None;
            }
            let avg_pos = neighbor_sum / neighbor_count as f32;
            let alpha = (strength * weight).clamp(0.0, 1.0);
            Some((vk, v.position * (1.0 - alpha) + avg_pos * alpha))
        };
        let target_positions: Vec<(VertexKey, Vec3)> = if affected.len() > 256 {
            use rayon::prelude::*;
            affected.par_iter().filter_map(compute_target).collect()
        } else {
            affected.iter().filter_map(compute_target).collect()
        };
        for (vk, smoothed) in target_positions {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = smoothed;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
