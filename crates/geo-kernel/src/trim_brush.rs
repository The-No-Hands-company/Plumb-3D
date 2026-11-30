//! Trim & Fill Brushes (v2.12.0).
//!
//! Half-space plane sculpt operations:
//! - **Trim**: pulls vertices *above* the brush plane down to the plane surface.
//! - **Fill**: pushes vertices *below* the brush plane up to the plane surface.
//! - **Flatten Plane**: both sides — projects vertices onto the plane (like
//!   the curvature flatten brush but strictly planar, not best-fit).
//! - **Mask Flood Fill**: flood-fills `sculpt_mask` from a seed vertex through
//!   connected, unmasked vertices until the mask threshold is crossed.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

impl Mesh {
    /// Trim brush: vertices *above* the brush plane (on the side `hit_normal` points
    /// away from) within `radius` are moved down to the plane level, weighted by falloff.
    pub fn apply_trim_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let n = {
            let len = hit_normal.length();
            if len < 1e-7 { return 0; } else { hit_normal / len }
        };
        let r2 = radius * radius;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut affected = 0;

        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let diff = v.position - hit_point;
            if diff.length_squared() > r2 { continue; }
            let signed_dist = n.dot(diff);
            // Only affect vertices above the plane (positive side).
            if signed_dist <= 0.0 { continue; }

            let dist_from_center = diff.length();
            let t = (dist_from_center / radius).clamp(0.0, 1.0);
            let w = falloff.evaluate(t) * strength;
            let mask_resist = self.vertices.get(vk).map(|v| v.sculpt_mask).unwrap_or(0.0);
            let w = w * (1.0 - mask_resist);

            // Project onto plane: subtract the above-plane component, weighted.
            if let Some(v) = self.vertices.get_mut(vk) {
                let above = signed_dist * n;
                v.position -= above * w;
                affected += 1;
            }
        }
        if affected > 0 { self.update_normals(); }
        affected
    }

    /// Fill brush: vertices *below* the brush plane within `radius` are moved
    /// up to the plane level, weighted by falloff.
    pub fn apply_fill_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let n = {
            let len = hit_normal.length();
            if len < 1e-7 { return 0; } else { hit_normal / len }
        };
        let r2 = radius * radius;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut affected = 0;

        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let diff = v.position - hit_point;
            if diff.length_squared() > r2 { continue; }
            let signed_dist = n.dot(diff);
            // Only fill vertices below the plane (negative side).
            if signed_dist >= 0.0 { continue; }

            let dist_from_center = diff.length();
            let t = (dist_from_center / radius).clamp(0.0, 1.0);
            let w = falloff.evaluate(t) * strength;
            let mask_resist = self.vertices.get(vk).map(|v| v.sculpt_mask).unwrap_or(0.0);
            let w = w * (1.0 - mask_resist);

            if let Some(v) = self.vertices.get_mut(vk) {
                // Move up by |signed_dist| along the normal.
                let below = signed_dist * n; // negative value * n
                v.position -= below * w;    // subtracting negative = adding
                affected += 1;
            }
        }
        if affected > 0 { self.update_normals(); }
        affected
    }

    /// Flatten-to-plane: projects all vertices within `radius` onto the brush
    /// plane regardless of which side they are on. Strictly planar (compare
    /// `apply_flatten_brush` which uses a best-fit plane).
    pub fn apply_plane_flatten_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let n = {
            let len = hit_normal.length();
            if len < 1e-7 { return 0; } else { hit_normal / len }
        };
        let r2 = radius * radius;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut affected = 0;

        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let diff = v.position - hit_point;
            if diff.length_squared() > r2 { continue; }

            let dist_from_center = diff.length();
            let t = (dist_from_center / radius).clamp(0.0, 1.0);
            let w = falloff.evaluate(t) * strength;
            let mask_resist = self.vertices.get(vk).map(|v| v.sculpt_mask).unwrap_or(0.0);
            let w = w * (1.0 - mask_resist);

            if let Some(v) = self.vertices.get_mut(vk) {
                let signed_dist = n.dot(v.position - hit_point);
                v.position -= n * signed_dist * w;
                affected += 1;
            }
        }
        if affected > 0 { self.update_normals(); }
        affected
    }

    /// Mask flood fill: starting from `seed`, flood-fills `sculpt_mask = target_mask`
    /// through connected vertices whose current mask is below `threshold`.
    /// Returns the number of vertices affected.
    pub fn mask_flood_fill(&mut self, seed: VertexKey, target_mask: f32, threshold: f32) -> usize {
        let target_mask = target_mask.clamp(0.0, 1.0);
        let mut queue: Vec<VertexKey> = Vec::new();
        let mut visited: Vec<VertexKey> = Vec::new();

        // Check seed is below threshold.
        if self.vertices.get(seed).map(|v| v.sculpt_mask >= threshold).unwrap_or(true) {
            return 0;
        }
        queue.push(seed);
        visited.push(seed);

        while let Some(vk) = queue.pop() {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = target_mask;
            }
            // Collect neighbours.
            let half_edges = self.vertices.get(vk)
                .map(|v| v.half_edges.to_vec())
                .unwrap_or_default();
            for hek in half_edges {
                if let Some(he) = self.half_edges.get(hek) {
                    let nb = he.target;
                    if !visited.contains(&nb) {
                        let nb_mask = self.vertices.get(nb).map(|v| v.sculpt_mask).unwrap_or(1.0);
                        if nb_mask < threshold {
                            visited.push(nb);
                            queue.push(nb);
                        }
                    }
                }
            }
        }
        visited.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_trim_brush_moves_vertices_above_plane() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let hit = Vec3::ZERO;
        let normal = Vec3::Y;
        let affected = mesh.apply_trim_brush(hit, normal, 10.0, 1.0, BrushFalloff::Smooth);
        assert!(affected > 0);
        // No vertex should now be significantly above the hit plane.
        for v in mesh.vertices.values() {
            assert!(v.position.y <= 0.1, "vertex above plane after trim: {}", v.position.y);
        }
    }

    #[test]
    fn test_fill_brush_raises_below_plane() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let hit = Vec3::ZERO;
        let normal = Vec3::Y;
        let orig_min_y = mesh.vertices.values().map(|v| v.position.y).fold(f32::MAX, f32::min);
        let affected = mesh.apply_fill_brush(hit, normal, 10.0, 1.0, BrushFalloff::Smooth);
        assert!(affected > 0);
        let new_min_y = mesh.vertices.values().map(|v| v.position.y).fold(f32::MAX, f32::min);
        assert!(new_min_y > orig_min_y - 0.01, "fill should raise floor: {} -> {}", orig_min_y, new_min_y);
    }

    #[test]
    fn test_plane_flatten_reduces_spread() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig_spread: f32 = mesh.vertices.values().map(|v| v.position.y.abs()).fold(0.0_f32, f32::max);
        mesh.apply_plane_flatten_brush(Vec3::ZERO, Vec3::Y, 10.0, 1.0, BrushFalloff::Smooth);
        let new_spread: f32 = mesh.vertices.values().map(|v| v.position.y.abs()).fold(0.0_f32, f32::max);
        assert!(new_spread < orig_spread, "flatten should reduce y spread: {} -> {}", orig_spread, new_spread);
    }

    #[test]
    fn test_mask_flood_fill_reaches_connected() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 0.0; }
        let seed = mesh.vertices.keys().next().unwrap();
        let affected = mesh.mask_flood_fill(seed, 1.0, 0.5);
        assert!(affected > 1, "flood fill should reach multiple vertices");
    }
}
