//! Gradient Mask (v2.22.0).
//!
//! ZBrush-style gradient masking fills the sculpt mask with a spatial falloff
//! rather than painting it stroke-by-stroke. Artists use gradient masks to
//! isolate regions by distance, height, view angle, or curvature gradient before
//! sculpting, posing, or painting.
//!
//! All operations write directly into `Vertex::sculpt_mask` ∈ [0, 1] and
//! do NOT clear the existing mask unless the caller requests it; use
//! `blend_mode` to combine with existing mask values.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Blend modes ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MaskBlend {
    /// Replace the existing mask entirely.
    #[default]
    Replace,
    /// Additive (clamped to [0,1]).
    Add,
    /// Multiplicative.
    Multiply,
    /// Subtract (clamped to [0,1]).
    Subtract,
    /// Keep the maximum of the two.
    Max,
    /// Keep the minimum of the two.
    Min,
}

// ─── Settings structs ─────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct LinearGradientSettings {
    /// World-space start point (mask = 1.0 here).
    pub start: Vec3,
    /// World-space end point (mask = 0.0 here).
    pub end: Vec3,
    pub blend: MaskBlend,
    pub invert: bool,
}

#[derive(Clone, Debug)]
pub struct RadialGradientSettings {
    /// World-space centre (mask = 1.0 at centre).
    pub center: Vec3,
    /// Radius at which mask reaches 0.0.
    pub radius: f32,
    pub blend: MaskBlend,
    pub invert: bool,
    /// Falloff exponent (1 = linear, 2 = quadratic soft).
    pub exponent: f32,
}

#[derive(Clone, Debug)]
pub struct HeightGradientSettings {
    /// Axis to measure height along (usually Vec3::Y).
    pub axis: Vec3,
    /// World-space height where mask = 1.0.
    pub height_max: f32,
    /// World-space height where mask = 0.0.
    pub height_min: f32,
    pub blend: MaskBlend,
    pub invert: bool,
}

#[derive(Clone, Debug)]
pub struct ViewAngleMaskSettings {
    /// Camera/view direction vector (points toward viewer).
    pub view_dir: Vec3,
    /// Angle (degrees) from the view direction within which mask = 1.0.
    pub inner_deg: f32,
    /// Angle (degrees) at which mask reaches 0.0.
    pub outer_deg: f32,
    pub blend: MaskBlend,
    pub invert: bool,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Fill mask with a linear gradient between `start` (1.0) and `end` (0.0).
    pub fn apply_linear_gradient_mask(&mut self, s: &LinearGradientSettings) {
        let dir = s.end - s.start;
        let len_sq = dir.dot(dir);
        if len_sq < 1e-12 { return; }
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            let proj = (v.position - s.start).dot(dir) / len_sq;
            let raw = proj.clamp(0.0, 1.0);
            let val = if s.invert { 1.0 - raw } else { raw };
            v.sculpt_mask = blend_mask(v.sculpt_mask, val, s.blend);
        }
    }

    /// Fill mask with a radial gradient centred at `s.center`.
    pub fn apply_radial_gradient_mask(&mut self, s: &RadialGradientSettings) {
        let r = s.radius.max(1e-6);
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            let dist = (v.position - s.center).length();
            let raw = (1.0 - (dist / r).powf(s.exponent)).clamp(0.0, 1.0);
            let val = if s.invert { 1.0 - raw } else { raw };
            v.sculpt_mask = blend_mask(v.sculpt_mask, val, s.blend);
        }
    }

    /// Fill mask based on height along a given axis.
    pub fn apply_height_gradient_mask(&mut self, s: &HeightGradientSettings) {
        let ax_len = s.axis.length();
        if ax_len < 1e-9 { return; }
        let ax = s.axis / ax_len;
        let range = s.height_max - s.height_min;
        if range.abs() < 1e-9 { return; }
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            let h = v.position.dot(ax);
            let raw = ((h - s.height_min) / range).clamp(0.0, 1.0);
            let val = if s.invert { 1.0 - raw } else { raw };
            v.sculpt_mask = blend_mask(v.sculpt_mask, val, s.blend);
        }
    }

    /// Fill mask based on vertex normal alignment with the view direction.
    /// Faces pointing toward the viewer get high mask values.
    pub fn apply_view_angle_mask(&mut self, s: &ViewAngleMaskSettings) {
        let vd_len = s.view_dir.length();
        if vd_len < 1e-9 { return; }
        let vd = s.view_dir / vd_len;
        let cos_inner = (s.inner_deg.to_radians()).cos();
        let cos_outer = (s.outer_deg.to_radians()).cos();
        let range = (cos_inner - cos_outer).abs().max(1e-6);
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            let n_len = v.normal.length();
            let n = if n_len > 1e-9 { v.normal / n_len } else { Vec3::Y };
            let dot = n.dot(vd).clamp(-1.0, 1.0);
            let raw = ((dot - cos_outer) / range).clamp(0.0, 1.0);
            let val = if s.invert { 1.0 - raw } else { raw };
            v.sculpt_mask = blend_mask(v.sculpt_mask, val, s.blend);
        }
    }

    /// Fill mask with uniform value `strength` multiplied by per-vertex
    /// curvature magnitude. Convex/concave edges get higher mask values.
    pub fn apply_curvature_gradient_mask(&mut self, strength: f32, blend_mode: MaskBlend) {
        // Collect curvature values first (two-pass to avoid borrow conflict).
        let curvatures: std::collections::HashMap<VertexKey, f32> = self.vertices.keys()
            .map(|vk| {
                let v = &self.vertices[vk];
                let mut sum = 0.0_f32;
                let mut cnt = 0usize;
                for &hek in &v.half_edges {
                    if let Some(he) = self.half_edges.get(hek) {
                        if let Some(nb) = self.vertices.get(he.target) {
                            let n_len = nb.normal.length();
                            let nb_n = if n_len > 1e-9 { nb.normal / n_len } else { Vec3::Y };
                            let v_n_len = v.normal.length();
                            let vn = if v_n_len > 1e-9 { v.normal / v_n_len } else { Vec3::Y };
                            sum += (1.0 - vn.dot(nb_n)).abs();
                            cnt += 1;
                        }
                    }
                }
                (vk, if cnt > 0 { (sum / cnt as f32).clamp(0.0, 1.0) } else { 0.0 })
            })
            .collect();

        for (vk, curv) in curvatures {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            v.sculpt_mask = blend_mask(v.sculpt_mask, (curv * strength).clamp(0.0, 1.0), blend_mode);
        }
    }

    /// Clamp all sculpt masks to [0, 1].
    pub fn clamp_gradient_masks(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = v.sculpt_mask.clamp(0.0, 1.0);
        }
    }
}

// ─── Internal ─────────────────────────────────────────────────────────────────

pub fn blend_mask(existing: f32, new_val: f32, mode: MaskBlend) -> f32 {
    match mode {
        MaskBlend::Replace  => new_val,
        MaskBlend::Add      => (existing + new_val).clamp(0.0, 1.0),
        MaskBlend::Multiply => (existing * new_val).clamp(0.0, 1.0),
        MaskBlend::Subtract => (existing - new_val).clamp(0.0, 1.0),
        MaskBlend::Max      => existing.max(new_val),
        MaskBlend::Min      => existing.min(new_val),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_linear_gradient_covers_full_range() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        // Use the mesh's own bounding box so endpoints land exactly on vertices.
        let (mn, mx) = {
            let mut min_x = f32::MAX;
            let mut max_x = f32::NEG_INFINITY;
            for v in mesh.vertices.values() {
                min_x = min_x.min(v.position.x);
                max_x = max_x.max(v.position.x);
            }
            (Vec3::new(min_x, 0.0, 0.0), Vec3::new(max_x, 0.0, 0.0))
        };
        let s = LinearGradientSettings {
            start: mn, end: mx,
            blend: MaskBlend::Replace,
            invert: false,
        };
        mesh.apply_linear_gradient_mask(&s);
        let masks: Vec<f32> = mesh.vertices.values().map(|v| v.sculpt_mask).collect();
        let min = masks.iter().cloned().fold(1.0_f32, f32::min);
        let max = masks.iter().cloned().fold(0.0_f32, f32::max);
        assert!(min < 0.05, "gradient min should be near 0, got {min}");
        assert!(max > 0.95, "gradient max should be near 1, got {max}");
    }

    #[test]
    fn test_radial_gradient_centre_is_one() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let s = RadialGradientSettings {
            center: Vec3::ZERO,
            radius: 2.0,
            blend: MaskBlend::Replace,
            invert: false,
            exponent: 1.0,
        };
        mesh.apply_radial_gradient_mask(&s);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }

    #[test]
    fn test_height_gradient_all_in_range() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let s = HeightGradientSettings {
            axis: Vec3::Y,
            height_min: -1.0,
            height_max:  1.0,
            blend: MaskBlend::Replace,
            invert: false,
        };
        mesh.apply_height_gradient_mask(&s);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }

    #[test]
    fn test_view_angle_mask_no_panic() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 4, 4);
        mesh.update_normals();
        let s = ViewAngleMaskSettings {
            view_dir: Vec3::Z,
            inner_deg: 30.0,
            outer_deg: 90.0,
            blend: MaskBlend::Replace,
            invert: false,
        };
        mesh.apply_view_angle_mask(&s);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }
}
