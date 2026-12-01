//! UV-Space Laplacian Relax & Pin-Border Smooth (v2.33.0).
//!
//! Relaxes 2D `Vertex::uv` coordinates across 1-ring neighborhoods while
//! optionally pinning open UV boundary / seam vertices and respecting `sculpt_mask`.

use std::collections::{HashMap, HashSet};

use core_math::Vec2;

use crate::mesh::{Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct UvSmoothSettings {
    pub iterations: usize,
    pub strength: f32,
    /// Pin vertices adjacent to boundary half-edges so UV borders stay locked.
    pub pin_borders: bool,
    pub respect_mask: bool,
}

impl Default for UvSmoothSettings {
    fn default() -> Self {
        Self {
            iterations: 4,
            strength: 0.5,
            pin_borders: true,
            respect_mask: true,
        }
    }
}

impl Mesh {
    /// Relaxes UV coordinates in-place across 1-ring neighborhoods.
    /// Returns the number of vertices whose UV coordinates were updated.
    pub fn smooth_uv_coordinates(&mut self, settings: &UvSmoothSettings) -> usize {
        if self.vertices.is_empty() {
            return 0;
        }

        let mut neighbors: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
        let mut border_verts: HashSet<VertexKey> = HashSet::new();
        for (_, he) in &self.half_edges {
            neighbors.entry(he.origin).or_default().push(he.target);
            if he.face.is_none() {
                border_verts.insert(he.origin);
                border_verts.insert(he.target);
            }
        }

        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let iters = settings.iterations.clamp(1, 32);
        let str_mag = settings.strength.clamp(0.0, 1.0);
        let mut updated = 0;

        for _ in 0..iters {
            let mut next_uvs: Vec<(VertexKey, Vec2)> = Vec::with_capacity(vkeys.len());
            for &vk in &vkeys {
                if settings.pin_borders && border_verts.contains(&vk) {
                    continue;
                }
                let Some(v) = self.vertices.get(vk) else {
                    continue;
                };
                let unmasked = if settings.respect_mask {
                    (1.0 - v.sculpt_mask).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if unmasked < 1e-4 {
                    continue;
                }
                let Some(nbrs) = neighbors.get(&vk) else {
                    continue;
                };
                if nbrs.is_empty() {
                    continue;
                }

                let mut avg_uv = Vec2::ZERO;
                let mut cnt = 0usize;
                for &nvk in nbrs {
                    if let Some(nv) = self.vertices.get(nvk) {
                        avg_uv += nv.uv;
                        cnt += 1;
                    }
                }
                if cnt == 0 {
                    continue;
                }
                avg_uv /= cnt as f32;
                let new_uv = v.uv.lerp(avg_uv, str_mag * unmasked);
                if (new_uv - v.uv).length_squared() > 1e-10 {
                    next_uvs.push((vk, new_uv));
                }
            }

            updated = updated.max(next_uvs.len());
            for (vk, uv) in next_uvs {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.uv = uv;
                }
            }
        }

        updated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Vec3;

    #[test]
    fn test_uv_smooth_relaxes_interior_vertex() {
        let mut m = Mesh::new();
        let v0 = m.add_vertex_with_uv(Vec3::new(-1.0, 0.0, -1.0), Vec2::new(0.0, 0.0));
        let v1 = m.add_vertex_with_uv(Vec3::new(1.0, 0.0, -1.0), Vec2::new(1.0, 0.0));
        let v2 = m.add_vertex_with_uv(Vec3::new(1.0, 0.0, 1.0), Vec2::new(1.0, 1.0));
        let v3 = m.add_vertex_with_uv(Vec3::new(-1.0, 0.0, 1.0), Vec2::new(0.0, 1.0));
        let vc = m.add_vertex_with_uv(Vec3::ZERO, Vec2::new(0.9, 0.1));
        m.add_face(&[v0, v1, vc]).unwrap();
        m.add_face(&[v1, v2, vc]).unwrap();
        m.add_face(&[v2, v3, vc]).unwrap();
        m.add_face(&[v3, v0, vc]).unwrap();

        let updated = m.smooth_uv_coordinates(&UvSmoothSettings {
            iterations: 5,
            strength: 0.8,
            pin_borders: true,
            respect_mask: false,
        });
        assert_eq!(updated, 1);
        let center_uv = m.vertices[vc].uv;
        assert!((center_uv.x - 0.5).abs() < 0.05);
        assert!((center_uv.y - 0.5).abs() < 0.05);
    }
}
