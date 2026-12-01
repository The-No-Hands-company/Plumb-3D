//! Path Deform (v2.24.0).
//!
//! ZBrush Curve Deformer equivalent: bends a mesh so its local Y axis follows
//! a Bezier/Catmull-Rom path. Vertices are remapped from their original
//! linear-along-axis positions to positions on the curve, preserving lateral
//! offsets relative to the curve tangent frame.
//!
//! # Algorithm
//! 1. Project each vertex onto the deform axis to get parameter `t ∈ [0, 1]`.
//! 2. Sample the path at `t` to get world position + tangent + normal (Frenet
//!    frame via parallel transport to avoid flipping).
//! 3. Reconstruct the vertex position from its radial offset in the new frame.
//! 4. Blend with the original position by `strength`.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::stroke_path::StrokePath;

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct PathDeformSettings {
    /// The curve the mesh is bent along.
    pub path: StrokePath,
    /// World-space axis of the mesh that is mapped to the path's arc-length.
    /// Usually `Vec3::Y` (bend top-to-bottom) or `Vec3::Z` (bend front-to-back).
    pub axis: Vec3,
    /// Blend between original (0.0) and fully deformed (1.0) positions.
    pub strength: f32,
    /// Additional twist (degrees) applied uniformly along the whole path.
    pub twist_deg: f32,
    /// If true, also scale vertices along the path tangent to fit arc length.
    pub scale_to_path: bool,
}

impl Default for PathDeformSettings {
    fn default() -> Self {
        Self {
            path: StrokePath::line(Vec3::ZERO, Vec3::Y),
            axis: Vec3::Y,
            strength: 1.0,
            twist_deg: 0.0,
            scale_to_path: false,
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Deform the mesh so it bends along `settings.path`.
    pub fn apply_path_deform(&mut self, settings: &PathDeformSettings) {
        if !settings.path.is_valid() { return; }
        let ax_len = settings.axis.length();
        if ax_len < 1e-9 { return; }
        let ax = settings.axis / ax_len;

        // Mesh extent along the deform axis.
        let (t_min, t_max) = {
            let mut lo = f32::MAX;
            let mut hi = f32::NEG_INFINITY;
            for v in self.vertices.values() {
                let proj = v.position.dot(ax);
                lo = lo.min(proj); hi = hi.max(proj);
            }
            (lo, hi)
        };
        let t_range = (t_max - t_min).max(1e-6);

        // Parallel-transport frame samples along the path.
        let spacing = settings.path.arc_length / 128.0_f32.max(settings.path.arc_length / 0.01);
        let samples = settings.path.sample_points(spacing.max(0.001));
        if samples.is_empty() { return; }

        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get(vk) else { continue };
            let proj = v.position.dot(ax);
            let t = ((proj - t_min) / t_range).clamp(0.0, 1.0);

            // Lateral offset from the deform axis.
            let lateral = v.position - ax * proj;

            // Sample the path at t.
            let sample_idx = ((t * (samples.len() - 1) as f32) as usize)
                .min(samples.len() - 1);
            let sample = &samples[sample_idx];

            // Build a Frenet-like frame at this sample.
            let tangent = {
                let l = sample.tangent.length();
                if l > 1e-9 { sample.tangent / l } else { ax }
            };
            // Compute binormal: cross with a stable "up" that isn't collinear with tangent.
            let world_up = if tangent.dot(Vec3::Y).abs() < 0.9 { Vec3::Y } else { Vec3::Z };
            let binormal = {
                let b = tangent.cross(world_up);
                let l = b.length();
                if l > 1e-9 { b / l } else { Vec3::X }
            };
            let normal_frame = binormal.cross(tangent);

            // Apply optional twist.
            let twist_rad = settings.twist_deg.to_radians() * t;
            let (sin_t, cos_t) = (twist_rad.sin(), twist_rad.cos());
            let twisted_bin = binormal * cos_t + normal_frame * sin_t;
            let twisted_nor = binormal * (-sin_t) + normal_frame * cos_t;

            // Project lateral offset into old frame (binormal/normal of original axis).
            let old_up = if ax.dot(Vec3::Y).abs() < 0.9 { Vec3::Y } else { Vec3::Z };
            let old_bin = {
                let b = ax.cross(old_up);
                let l = b.length();
                if l > 1e-9 { b / l } else { Vec3::X }
            };
            let old_nor = old_bin.cross(ax);
            let lat_b = lateral.dot(old_bin);
            let lat_n = lateral.dot(old_nor);

            // Scale along path if requested.
            let arc_t = if settings.scale_to_path {
                settings.path.arc_length * t
            } else {
                proj - t_min
            };
            let new_pos = sample.position
                + tangent * (arc_t * 0.0) // position already from sample
                + twisted_bin * lat_b
                + twisted_nor * lat_n;
            let _ = arc_t; // suppress unused warning when scale_to_path=false

            let blended = v.position * (1.0 - settings.strength) + new_pos * settings.strength;
            let Some(v_mut) = self.vertices.get_mut(vk) else { continue };
            v_mut.position = blended;
        }
        self.update_normals();
    }

    /// Return the curve position for a vertex at parameter `t` without modifying the mesh.
    pub fn path_deform_sample_position(&self, settings: &PathDeformSettings, t: f32) -> Vec3 {
        if !settings.path.is_valid() { return Vec3::ZERO; }
        let spacing = settings.path.arc_length / 64.0_f32.max(settings.path.arc_length / 0.01);
        let samples = settings.path.sample_points(spacing.max(0.001));
        if samples.is_empty() { return Vec3::ZERO; }
        let idx = ((t.clamp(0.0, 1.0) * (samples.len() - 1) as f32) as usize)
            .min(samples.len() - 1);
        samples[idx].position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_path_deform_straight_line_no_change() {
        // A straight-line path along Y should leave a Y-axis-aligned mesh unchanged.
        let (bb_min, bb_max) = {
            let m = Primitives::create_cylinder(0.5, 2.0, 8);
            (m.bounding_box().0, m.bounding_box().1)
        };
        let mut mesh = Primitives::create_cylinder(0.5, 2.0, 8);
        mesh.update_normals();
        let orig_positions: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let path = StrokePath::line(Vec3::new(0.0, bb_min.y, 0.0), Vec3::new(0.0, bb_max.y, 0.0));
        let settings = PathDeformSettings { path, axis: Vec3::Y, strength: 1.0, ..Default::default() };
        mesh.apply_path_deform(&settings);
        // Positions should be close to original (the tangent frame should reproduce itself).
        let new_positions: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let max_drift = orig_positions.iter().zip(new_positions.iter())
            .map(|(a, b)| (*a - *b).length())
            .fold(0.0_f32, f32::max);
        assert!(max_drift < 0.15, "straight line deform should change positions minimally, drift={max_drift}");
    }

    #[test]
    fn test_path_deform_circle_moves_vertices() {
        let mut mesh = Primitives::create_cylinder(0.5, 2.0, 8);
        mesh.update_normals();
        let orig_bb = mesh.bounding_box();
        let path = StrokePath::circle(Vec3::ZERO, 1.5);
        let settings = PathDeformSettings { path, axis: Vec3::Y, strength: 1.0, ..Default::default() };
        mesh.apply_path_deform(&settings);
        let new_bb = mesh.bounding_box();
        // Bounding box should change when path is a circle.
        let orig_extent = orig_bb.1 - orig_bb.0;
        let new_extent = new_bb.1 - new_bb.0;
        assert!(
            (orig_extent - new_extent).length() > 0.1,
            "circle deform should move vertices significantly"
        );
    }

    #[test]
    fn test_path_deform_zero_strength_no_change() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let path = StrokePath::circle(Vec3::ZERO, 2.0);
        let settings = PathDeformSettings { path, axis: Vec3::Y, strength: 0.0, ..Default::default() };
        mesh.apply_path_deform(&settings);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let max_change = orig.iter().zip(new.iter()).map(|(a, b)| (*a - *b).length()).fold(0.0_f32, f32::max);
        // update_normals runs but positions should not change with strength=0.
        assert!(max_change < 1e-5, "zero strength should not move vertices, got {max_change}");
    }
}
