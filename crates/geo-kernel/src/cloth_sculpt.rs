//! Cloth Sculpt Brush (v2.10.0).
//!
//! XPBD-lite cloth simulation applied within a brush radius. Simulates gravity,
//! a floor plane, and edge-spring constraints for a draped-fabric feel without
//! a full particle system. Designed for interactive sculpting use where a few
//! solver iterations per stroke are enough to feel cloth-like.

use core_math::Vec3;

use crate::mesh::{EdgeKey, Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct ClothSculptSettings {
    /// Gravity direction and magnitude (world space).
    pub gravity: Vec3,
    /// How strongly vertices are pinned to their original position (0 = free, 1 = fixed).
    pub stiffness: f32,
    /// Floor plane Y-coordinate; cloth does not pass below this.
    pub floor_y: f32,
    /// Enable floor collision.
    pub floor_enabled: bool,
    /// Number of constraint solver iterations per step.
    pub iterations: u32,
    /// Damping factor applied to velocity each step (0 = no damping, 1 = full stop).
    pub damping: f32,
}

impl Default for ClothSculptSettings {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            stiffness: 0.3,
            floor_y: -2.0,
            floor_enabled: true,
            iterations: 4,
            damping: 0.1,
        }
    }
}

// ─── Cloth brush ──────────────────────────────────────────────────────────────

fn falloff_weight(dist: f32, radius: f32, fb: BrushFalloff) -> f32 {
    let t = 1.0 - (dist / radius).clamp(0.0, 1.0);
    match fb {
        BrushFalloff::Smooth => t * t * (3.0 - 2.0 * t),
        BrushFalloff::Spherical => (1.0 - (1.0 - t) * (1.0 - t)).sqrt(),
        BrushFalloff::Linear => t,
        BrushFalloff::Sharp => t * t * t,
    }
}

/// Collect the rest-length of every edge in the mesh (used as spring target).
fn collect_rest_lengths(mesh: &Mesh) -> Vec<(EdgeKey, f32)> {
    mesh.edges
        .iter()
        .filter_map(|(ek, edge)| {
            let he = mesh.half_edges.get(edge.half_edge)?;
            let a = mesh.vertices.get(he.origin)?.position;
            let b = mesh.vertices.get(he.target)?.position;
            Some((ek, (b - a).length()))
        })
        .collect()
}

impl Mesh {
    /// Single cloth simulation step inside the brush radius.
    ///
    /// Vertices inside `radius` of `hit_point` are treated as free cloth particles;
    /// vertices outside are pinned. Each step applies gravity, enforces edge spring
    /// constraints, and resolves floor collision.
    ///
    /// Returns the number of vertices affected.
    pub fn apply_cloth_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
        settings: &ClothSculptSettings,
        dt: f32,
    ) -> usize {
        let dt = dt.clamp(0.001, 0.05);
        let rest_lengths = collect_rest_lengths(self);

        // Classify vertices: free (inside radius) vs pinned.
        let free_verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - hit_point).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();
        let affected = free_verts.len();

        for _ in 0..settings.iterations {
            // ── 1. Apply gravity impulse to free vertices ─────────────────────
            for &(vk, dist) in &free_verts {
                let w = falloff_weight(dist, radius, falloff) * strength;
                // mask also reduces gravity influence (keeps masked areas pinned)
                let mask_w = self.vertices.get(vk).map(|v| 1.0 - v.sculpt_mask).unwrap_or(1.0);
                let impulse = settings.gravity * dt * w * mask_w;
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position += impulse;
                }
            }

            // ── 2. Edge spring constraints ────────────────────────────────────
            for &(ek, rest) in &rest_lengths {
                let Some(edge) = self.edges.get(ek) else { continue };
                let Some(he) = self.half_edges.get(edge.half_edge) else { continue };
                let (ak, bk) = (he.origin, he.target);
                let pa = self.vertices.get(ak).map(|v| v.position).unwrap_or(Vec3::ZERO);
                let pb = self.vertices.get(bk).map(|v| v.position).unwrap_or(Vec3::ZERO);
                let delta = pb - pa;
                let cur_len = delta.length();
                if cur_len < 1e-10 { continue; }
                let correction = delta.normalize() * (cur_len - rest) * settings.stiffness * 0.5;
                let a_free = free_verts.iter().any(|&(k, _)| k == ak);
                let b_free = free_verts.iter().any(|&(k, _)| k == bk);
                if a_free {
                    if let Some(v) = self.vertices.get_mut(ak) {
                        v.position += correction;
                    }
                }
                if b_free {
                    if let Some(v) = self.vertices.get_mut(bk) {
                        v.position -= correction;
                    }
                }
            }

            // ── 3. Floor collision ────────────────────────────────────────────
            if settings.floor_enabled {
                for &(vk, _) in &free_verts {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        if v.position.y < settings.floor_y {
                            v.position.y = settings.floor_y;
                        }
                    }
                }
            }

            // ── 4. Damping ────────────────────────────────────────────────────
            let damp_factor = 1.0 - settings.damping.clamp(0.0, 1.0);
            for &(vk, _) in &free_verts {
                if let Some(v) = self.vertices.get_mut(vk) {
                    // Damp by pulling slightly back toward original (approximate).
                    v.position = v.position.lerp(hit_point + (v.position - hit_point) * damp_factor, 0.01);
                }
            }
        }

        self.update_normals();
        affected
    }

    /// Pin cloth: set sculpt_mask = 1.0 on vertices within `radius` so the
    /// cloth brush treats them as fixed anchors.
    pub fn pin_cloth_region(&mut self, center: Vec3, radius: f32) -> usize {
        let mut count = 0;
        for v in self.vertices.values_mut() {
            if (v.position - center).length() <= radius {
                v.sculpt_mask = 1.0;
                count += 1;
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cloth_brush_moves_vertices_downward() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let settings = ClothSculptSettings { iterations: 8, ..Default::default() };
        let n = mesh.apply_cloth_brush(Vec3::ZERO, 2.0, 1.0, BrushFalloff::Smooth, &settings, 0.016);
        assert!(n > 0);
        // With gravity pulling down, the average Y should decrease.
        let avg_y: f32 = mesh.vertices.values().map(|v| v.position.y).sum::<f32>()
            / mesh.vertices.len() as f32;
        assert!(avg_y < 0.0, "cloth gravity should pull vertices downward; avg_y={}", avg_y);
    }

    #[test]
    fn test_floor_collision_prevents_going_below() {
        let mut mesh = Primitives::create_cube(0.5);
        let settings = ClothSculptSettings {
            gravity: Vec3::new(0.0, -50.0, 0.0),
            floor_y: -1.0,
            floor_enabled: true,
            iterations: 20,
            ..Default::default()
        };
        mesh.apply_cloth_brush(Vec3::ZERO, 2.0, 1.0, BrushFalloff::Smooth, &settings, 0.05);
        let min_y = mesh.vertices.values().map(|v| v.position.y).fold(f32::MAX, f32::min);
        assert!(min_y >= -1.0 - 1e-4, "floor collision failed; min_y={}", min_y);
    }

    #[test]
    fn test_pin_cloth_region_sets_mask() {
        let mut mesh = Primitives::create_cube(2.0);
        let n = mesh.pin_cloth_region(Vec3::ZERO, 2.0);
        assert!(n > 0);
        let all_pinned = mesh.vertices.values().filter(|v| {
            (v.position).length() <= 2.0
        }).all(|v| v.sculpt_mask >= 1.0);
        assert!(all_pinned);
    }
}
