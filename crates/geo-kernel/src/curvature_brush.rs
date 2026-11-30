//! Curvature-aware sculpt brushes (v2.8.0).
//!
//! Flatten, Scrape, Pinch, and Enhance-Curvature brushes that operate on
//! vertex positions using local geometric analysis instead of a fixed displacement
//! direction.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

// ─── Shared helpers ───────────────────────────────────────────────────────────

fn apply_falloff(dist: f32, radius: f32, falloff: BrushFalloff) -> f32 {
    let t = 1.0 - (dist / radius).clamp(0.0, 1.0);
    match falloff {
        BrushFalloff::Smooth => t * t * (3.0 - 2.0 * t),
        BrushFalloff::Spherical => (1.0 - t * t).sqrt(),
        BrushFalloff::Linear => t,
        BrushFalloff::Sharp => t * t,
    }
}

fn candidates(mesh: &Mesh, hit_point: Vec3, radius: f32) -> Vec<(VertexKey, f32)> {
    mesh.vertices
        .iter()
        .filter_map(|(k, v)| {
            let d = (v.position - hit_point).length();
            if d <= radius { Some((k, d)) } else { None }
        })
        .collect()
}

impl Mesh {
    /// Flatten: projects vertices inside `radius` onto the best-fit plane through the
    /// brush region (average position + average normal), blended by `strength`.
    pub fn apply_flatten_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts = candidates(self, hit_point, radius);
        if verts.is_empty() {
            return 0;
        }

        // Average position and normal of affected vertices.
        let count = verts.len() as f32;
        let avg_pos: Vec3 = verts.iter().fold(Vec3::ZERO, |acc, (k, _)| {
            acc + self.vertices[*k].position
        }) / count;
        let avg_nor: Vec3 = {
            let sum = verts.iter().fold(Vec3::ZERO, |acc, (k, _)| {
                acc + self.vertices[*k].normal
            });
            let n = sum / count;
            if n.length_squared() < 1e-10 { Vec3::Y } else { n.normalize() }
        };

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                // Project onto plane: p - dot(p - avg_pos, avg_nor) * avg_nor
                let d = (v.position - avg_pos).dot(avg_nor);
                v.position -= avg_nor * d * w;
            }
        }
        self.update_normals();
        affected
    }

    /// Scrape: like flatten but only moves vertices that are above the plane (facing
    /// toward the viewer along the hit normal). Leaves valleys untouched.
    pub fn apply_scrape_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts = candidates(self, hit_point, radius);
        if verts.is_empty() {
            return 0;
        }

        let normal = if hit_normal.length_squared() < 1e-10 { Vec3::Y } else { hit_normal };

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                // Only scrape vertices above the reference plane.
                let along = (v.position - hit_point).dot(normal);
                if along > 0.0 {
                    v.position -= normal * along * w;
                }
            }
        }
        self.update_normals();
        affected
    }

    /// Pinch: pulls vertices radially toward the brush center, sharpening edges.
    pub fn apply_pinch_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts = candidates(self, hit_point, radius);
        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                let dir = hit_point - v.position;
                let len = dir.length();
                if len > 1e-6 {
                    v.position += dir.normalize() * len * w * 0.5;
                }
            }
        }
        self.update_normals();
        affected
    }

    /// Magnify: pushes vertices radially away from the brush center.
    pub fn apply_magnify_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts = candidates(self, hit_point, radius);
        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                let dir = v.position - hit_point;
                let len = dir.length();
                if len > 1e-6 {
                    v.position += dir.normalize() * radius * w * 0.3;
                }
            }
        }
        self.update_normals();
        affected
    }

    /// Enhance curvature: measures local mean curvature and displaces vertices along
    /// their normal proportionally — peaks grow, valleys deepen.
    pub fn apply_enhance_curvature_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts = candidates(self, hit_point, radius);
        if verts.is_empty() {
            return 0;
        }

        // Collect curvature signals (displacement from neighbour average) immutably.
        let signals: Vec<(VertexKey, f32, Vec3, f32)> = verts
            .iter()
            .filter_map(|&(vk, dist)| {
                let v = self.vertices.get(vk)?;
                // Mean curvature proxy: dot(v.normal, avg_neighbour - v.position).
                let neigh_sum: Vec3 = v.half_edges.iter().filter_map(|&he_key| {
                    let he = self.half_edges.get(he_key)?;
                    let nb = self.vertices.get(he.target)?;
                    Some(nb.position)
                }).fold(Vec3::ZERO, |a, b| a + b);
                let count = v.half_edges.len() as f32;
                if count < 1.0 { return None; }
                let avg = neigh_sum / count;
                let disp = (avg - v.position).dot(v.normal);
                Some((vk, dist, v.normal, disp))
            })
            .collect();

        let affected = signals.len();
        for (vk, dist, normal, curvature) in signals {
            let w = apply_falloff(dist, radius, falloff) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                // Amplify: move in the direction of local curvature.
                v.position -= normal * curvature * w;
            }
        }
        self.update_normals();
        affected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_flatten_reduces_height_variation() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let before_var: f32 = {
            let ys: Vec<f32> = mesh.vertices.values().map(|v| v.position.y).collect();
            let mean = ys.iter().sum::<f32>() / ys.len() as f32;
            ys.iter().map(|y| (y - mean).powi(2)).sum::<f32>().sqrt()
        };
        mesh.apply_flatten_brush(Vec3::ZERO, 2.0, 1.0, BrushFalloff::Smooth);
        let after_var: f32 = {
            let ys: Vec<f32> = mesh.vertices.values().map(|v| v.position.y).collect();
            let mean = ys.iter().sum::<f32>() / ys.len() as f32;
            ys.iter().map(|y| (y - mean).powi(2)).sum::<f32>().sqrt()
        };
        assert!(after_var < before_var, "flatten should reduce height variance");
    }

    #[test]
    fn test_pinch_moves_vertices_toward_center() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig_max = mesh
            .vertices
            .values()
            .map(|v| v.position.length())
            .fold(0.0_f32, f32::max);
        let n = mesh.apply_pinch_brush(Vec3::ZERO, 10.0, 1.0, BrushFalloff::Smooth);
        assert!(n > 0);
        let new_max = mesh
            .vertices
            .values()
            .map(|v| v.position.length())
            .fold(0.0_f32, f32::max);
        assert!(new_max < orig_max, "pinch should pull vertices toward the center");
    }

    #[test]
    fn test_magnify_moves_vertices_away() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig_max = mesh.vertices.values().map(|v| v.position.length()).fold(0.0_f32, f32::max);
        mesh.apply_magnify_brush(Vec3::ZERO, 2.0, 1.0, BrushFalloff::Smooth);
        let new_max = mesh.vertices.values().map(|v| v.position.length()).fold(0.0_f32, f32::max);
        assert!(new_max > orig_max, "magnify should push vertices outward");
    }

    #[test]
    fn test_scrape_does_not_move_valley_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        // Scrape downward — vertices below the plane should stay.
        let below_before: Vec<f32> = mesh
            .vertices
            .values()
            .filter(|v| v.position.y < -0.4)
            .map(|v| v.position.y)
            .collect();
        mesh.apply_scrape_brush(Vec3::ZERO, Vec3::Y, 2.0, 1.0, BrushFalloff::Smooth);
        let below_after: Vec<f32> = mesh
            .vertices
            .values()
            .filter(|v| v.position.y < -0.4)
            .map(|v| v.position.y)
            .collect();
        for (before, after) in below_before.iter().zip(below_after.iter()) {
            assert!(
                (before - after).abs() < 1e-3,
                "scrape moved a valley vertex: {} -> {}",
                before,
                after
            );
        }
    }
}
