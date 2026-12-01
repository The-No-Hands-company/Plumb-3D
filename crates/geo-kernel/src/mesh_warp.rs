//! Mesh Warp (v2.26.0).
//!
//! Scattered control-point warp deformer. Place any number of `WarpPoint`s
//! anywhere in 3D space, move them to new target positions, and every mesh
//! vertex smoothly follows, weighted by a Gaussian falloff from the nearest
//! control points. This is the ZBrush-style FFD-without-a-grid approach:
//! freeform, non-uniform, artist-driven.
//!
//! # Key design
//! - Each `WarpPoint` has a `source` (original position), a `target` (where it
//!   moved to), and a `radius` (Gaussian falloff). Vertices within `radius` of
//!   any control point are displaced by a blend of all contributing deltas.
//! - Multiple points influence the same vertex: each weight is `exp(-d²/r²)`,
//!   normalised across all contributing points.
//! - `strength` [0,1] blends the whole deformation.
//! - Vertices with `sculpt_mask >= mask_threshold` are skipped.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Control points ───────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct WarpPoint {
    /// Original world position of this control point.
    pub source: Vec3,
    /// Where the control point was dragged to.
    pub target: Vec3,
    /// Gaussian falloff radius — vertices further away are less influenced.
    pub radius: f32,
}

impl WarpPoint {
    pub fn new(source: Vec3, target: Vec3, radius: f32) -> Self {
        Self { source, target, radius }
    }

    /// Delta this point wants to apply.
    pub fn delta(&self) -> Vec3 { self.target - self.source }

    /// Gaussian weight for a vertex at distance `d` from this point's source.
    pub fn weight(&self, d: f32) -> f32 {
        let r = self.radius.max(1e-6);
        (-(d * d) / (r * r)).exp()
    }
}

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct MeshWarpSettings {
    pub points: Vec<WarpPoint>,
    /// Overall blend strength [0, 1].
    pub strength: f32,
    /// Skip vertices with sculpt_mask >= this threshold.
    pub mask_threshold: f32,
}

impl MeshWarpSettings {
    pub fn new(strength: f32, mask_threshold: f32) -> Self {
        Self { points: Vec::new(), strength, mask_threshold }
    }

    pub fn add_point(&mut self, source: Vec3, target: Vec3, radius: f32) {
        self.points.push(WarpPoint::new(source, target, radius));
    }

    pub fn is_identity(&self) -> bool {
        self.points.iter().all(|p| p.delta().length() < 1e-9)
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Apply a mesh warp deformation. Modifies vertex positions in place.
    pub fn apply_mesh_warp(&mut self, settings: &MeshWarpSettings) {
        if settings.points.is_empty() || settings.strength < 1e-9 { return; }

        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get(vk) else { continue };
            if v.sculpt_mask >= settings.mask_threshold { continue; }
            let pos = v.position;

            // Accumulate weighted delta from all warp points.
            let mut total_weight = 0.0_f32;
            let mut weighted_delta = Vec3::ZERO;
            for pt in &settings.points {
                let d = (pos - pt.source).length();
                let w = pt.weight(d);
                if w < 1e-9 { continue; }
                weighted_delta += pt.delta() * w;
                total_weight += w;
            }
            if total_weight < 1e-9 { continue; }

            let delta = weighted_delta / total_weight * settings.strength;
            let Some(v_mut) = self.vertices.get_mut(vk) else { continue };
            v_mut.position += delta;
        }
        self.update_normals();
    }

    /// Return the deformed position of a point in space (without modifying any mesh).
    pub fn warp_eval_point(pos: Vec3, settings: &MeshWarpSettings) -> Vec3 {
        if settings.points.is_empty() { return pos; }
        let mut total_weight = 0.0_f32;
        let mut weighted_delta = Vec3::ZERO;
        for pt in &settings.points {
            let d = (pos - pt.source).length();
            let w = pt.weight(d);
            if w < 1e-9 { continue; }
            weighted_delta += pt.delta() * w;
            total_weight += w;
        }
        if total_weight < 1e-9 { return pos; }
        pos + weighted_delta / total_weight * settings.strength
    }

    /// Build warp points automatically from bounding box corners (useful for
    /// a quick lattice-like setup without the grid topology requirement).
    pub fn build_bbox_warp_points(
        &self, displacement: Vec3, radius_factor: f32,
    ) -> Vec<WarpPoint> {
        let (bb_min, bb_max) = self.bounding_box();
        let diag = (bb_max - bb_min).length();
        let r = diag * radius_factor.clamp(0.1, 2.0);
        let mut pts = Vec::new();
        for &sx in &[-1.0_f32, 1.0] {
            for &sy in &[-1.0_f32, 1.0] {
                for &sz in &[-1.0_f32, 1.0] {
                    let mid = (bb_min + bb_max) * 0.5;
                    let half = (bb_max - bb_min) * 0.5;
                    let src = mid + Vec3::new(sx * half.x, sy * half.y, sz * half.z);
                    pts.push(WarpPoint::new(src, src + displacement, r));
                }
            }
        }
        pts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_mesh_warp_moves_nearby_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let mut settings = MeshWarpSettings::new(1.0, 1.0);
        settings.add_point(Vec3::Y, Vec3::new(0.0, 1.5, 0.0), 0.5);
        mesh.apply_mesh_warp(&settings);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let total_move: f32 = orig.iter().zip(new.iter())
            .map(|(a, b)| (*a - *b).length()).sum();
        assert!(total_move > 0.01, "warp should move some vertices, total={total_move}");
    }

    #[test]
    fn test_mesh_warp_zero_strength_no_change() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let mut settings = MeshWarpSettings::new(0.0, 1.0);
        settings.add_point(Vec3::ZERO, Vec3::ONE, 1.0);
        mesh.apply_mesh_warp(&settings);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let max_move = orig.iter().zip(new.iter())
            .map(|(a, b)| (*a - *b).length()).fold(0.0_f32, f32::max);
        assert!(max_move < 1e-6, "zero strength should not move vertices");
    }

    #[test]
    fn test_warp_eval_point_matches_direction() {
        let mut settings = MeshWarpSettings::new(1.0, 1.0);
        settings.add_point(Vec3::ZERO, Vec3::X, 1.0);
        let result = Mesh::warp_eval_point(Vec3::ZERO, &settings);
        assert!(result.x > 0.0, "point at source should move toward target");
    }

    #[test]
    fn test_build_bbox_warp_points_count() {
        let mesh = Primitives::create_cube(1.0);
        let pts = mesh.build_bbox_warp_points(Vec3::Y * 0.1, 0.5);
        assert_eq!(pts.len(), 8, "cube bbox should yield 8 corner warp points");
    }
}
