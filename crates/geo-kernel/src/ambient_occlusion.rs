//! Ambient Occlusion Bake (v2.18.0).
//!
//! CPU-side per-vertex AO bake using hemisphere ray-casting. Slower than GPU bake
//! but requires no render pipeline and produces results that can be baked into
//! sculpt masks or vertex colours.
//!
//! The ray casting uses a cosine-weighted hemisphere oriented along the vertex
//! normal. Each ray is checked against all mesh faces (simple ray-triangle test).
//! For dense meshes prefer low ray counts (8–16) during sculpting; use 64–128
//! for a final bake.
//!
//! Output is a `Vec<f32>` in vertex-key order (via `vertices.values()`), where
//! 0.0 = fully occluded and 1.0 = fully open sky.

use core_math::Vec3;
use rayon::prelude::*;
use std::collections::HashMap;

use crate::mesh::{Mesh, VertexKey};
use crate::mesh_bvh::MeshBvh;

// ─── LCG for hemisphere sampling ─────────────────────────────────────────────

fn lcg(s: &mut u32) -> f32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*s >> 9) | 0x3F800000) as f32 - 1.0
}

fn cosine_hemisphere(normal: Vec3, s: &mut u32) -> Vec3 {
    // Reject-sample a point in hemisphere oriented along `normal`.
    let r1 = lcg(s) * 2.0 - 1.0;
    let r2 = lcg(s) * 2.0 - 1.0;
    let r3 = lcg(s).abs();
    let raw = Vec3::new(r1, r2, r3);
    let raw_len = raw.length();
    let raw = if raw_len > 1e-9 { raw / raw_len } else { Vec3::Y };
    // Flip if on wrong side of normal.
    if raw.dot(normal) < 0.0 { raw * -1.0 } else { raw }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Bake per-vertex ambient occlusion. `rays` is the hemisphere sample count
    /// (8 = fast preview, 64 = quality). `bias` offsets ray origin along normal
    /// to avoid self-intersection (default 0.001).
    ///
    /// Returns a map from `VertexKey` to AO value ∈ [0.0, 1.0].
    pub fn bake_ambient_occlusion(
        &self, rays: u32, bias: f32,
    ) -> HashMap<VertexKey, f32> {
        if self.vertices.is_empty() || rays == 0 {
            return HashMap::new();
        }
        let bvh = MeshBvh::build(self);
        let verts: Vec<(VertexKey, Vec3, Vec3)> = self
            .vertices
            .iter()
            .map(|(vk, v)| (vk, v.position, v.normal))
            .collect();

        verts
            .par_iter()
            .enumerate()
            .map(|(idx, &(vk, pos, normal))| {
                let mut seed = 12345_u32.wrapping_add((idx as u32).wrapping_mul(747796405));
                let origin = pos + normal * bias;
                let mut unoccluded = 0u32;
                for _ in 0..rays {
                    let dir = cosine_hemisphere(normal, &mut seed);
                    let hit = bvh
                        .raycast_local(origin, dir, false)
                        .is_some_and(|(t, _, _)| t > bias);
                    if !hit {
                        unoccluded += 1;
                    }
                }
                (vk, unoccluded as f32 / rays as f32)
            })
            .collect()
    }

    /// Apply baked AO to `sculpt_mask` — occluded vertices (low AO) get
    /// a higher mask value. `strength` scales the effect (0–1).
    pub fn apply_ao_to_mask(&mut self, rays: u32, bias: f32, strength: f32) {
        let ao = self.bake_ambient_occlusion(rays, bias);
        for (vk, ao_val) in ao {
            if let Some(v) = self.vertices.get_mut(vk) {
                // Occluded (low AO) → higher mask (more protected from brush).
                let occ = (1.0 - ao_val) * strength;
                v.sculpt_mask = (v.sculpt_mask + occ).clamp(0.0, 1.0);
            }
        }
    }

    /// Multiply vertex colour by AO, darkening occluded areas (cavity effect).
    pub fn apply_ao_to_color(&mut self, rays: u32, bias: f32) {
        let ao = self.bake_ambient_occlusion(rays, bias);
        for (vk, ao_val) in ao {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.color[0] *= ao_val;
                v.color[1] *= ao_val;
                v.color[2] *= ao_val;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    
    use crate::primitives::Primitives;

    #[test]
    fn test_ao_bake_values_in_range() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let ao = mesh.bake_ambient_occlusion(8, 0.001);
        assert_eq!(ao.len(), mesh.vertices.len());
        for &v in ao.values() {
            assert!((0.0..=1.0).contains(&v), "AO out of range: {}", v);
        }
    }

    #[test]
    fn test_ao_sphere_mostly_open() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        // A convex sphere should have high AO (mostly unoccluded).
        let ao = mesh.bake_ambient_occlusion(16, 0.001);
        let avg = ao.values().sum::<f32>() / ao.len() as f32;
        assert!(avg > 0.5, "sphere should be mostly unoccluded, avg AO: {}", avg);
    }

    #[test]
    fn test_apply_ao_to_mask_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        mesh.apply_ao_to_mask(8, 0.001, 0.5);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }

    #[test]
    fn test_apply_ao_to_color_no_overflow() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        for v in mesh.vertices.values_mut() { v.color = [1.0, 1.0, 1.0, 1.0]; }
        mesh.apply_ao_to_color(8, 0.001);
        // A convex sphere has no self-occlusion, so AO ≈ 1.0 everywhere — colours
        // stay at 1.0. The test just confirms no value exceeds [0,1].
        for v in mesh.vertices.values() {
            for c in &v.color[..3] {
                assert!(*c >= 0.0 && *c <= 1.0 + 1e-4, "colour out of range: {}", c);
            }
        }
    }
}
