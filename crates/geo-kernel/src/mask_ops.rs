//! Sculpt Mask Operations (v2.6.0).
//!
//! Grow, shrink, blur the sculpt mask; extract a masked region as a new mesh;
//! and auto-mask by surface curvature for selective sculpting workflows.

use std::collections::HashMap;

use crate::mesh::{Mesh, VertexKey};

impl Mesh {
    /// Expands the sculpt mask outward one vertex ring. Vertices adjacent to any
    /// masked vertex (mask ≥ `threshold`) receive the threshold as their new mask.
    pub fn grow_sculpt_mask(&mut self, threshold: f32) {
        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut to_grow: Vec<VertexKey> = Vec::new();

        for &vk in &vkeys {
            if let Some(v) = self.vertices.get(vk) {
                if v.sculpt_mask >= threshold {
                    continue;
                }
                let he_keys: Vec<_> = v.half_edges.iter().copied().collect();
                let masked_neighbor = he_keys.iter().any(|&hek| {
                    self.half_edges
                        .get(hek)
                        .and_then(|he| self.vertices.get(he.target))
                        .map(|nv| nv.sculpt_mask >= threshold)
                        .unwrap_or(false)
                });
                if masked_neighbor {
                    to_grow.push(vk);
                }
            }
        }

        for vk in to_grow {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = threshold;
            }
        }
    }

    /// Contracts the sculpt mask inward one vertex ring. Vertices adjacent to any
    /// unmasked vertex (mask < `threshold`) have their mask cleared to 0.
    pub fn shrink_sculpt_mask(&mut self, threshold: f32) {
        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut to_clear: Vec<VertexKey> = Vec::new();

        for &vk in &vkeys {
            if let Some(v) = self.vertices.get(vk) {
                if v.sculpt_mask < threshold {
                    continue;
                }
                let he_keys: Vec<_> = v.half_edges.iter().copied().collect();
                let unmasked_neighbor = he_keys.iter().any(|&hek| {
                    self.half_edges
                        .get(hek)
                        .and_then(|he| self.vertices.get(he.target))
                        .map(|nv| nv.sculpt_mask < threshold)
                        .unwrap_or(false)
                });
                if unmasked_neighbor {
                    to_clear.push(vk);
                }
            }
        }

        for vk in to_clear {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = 0.0;
            }
        }
    }

    /// Smooths the sculpt mask by Laplacian averaging over `iterations` passes.
    pub fn blur_sculpt_mask(&mut self, iterations: u32) {
        for _ in 0..iterations {
            let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
            let mut new_masks: Vec<(VertexKey, f32)> = Vec::with_capacity(vkeys.len());

            for &vk in &vkeys {
                if let Some(v) = self.vertices.get(vk) {
                    let he_keys: Vec<_> = v.half_edges.iter().copied().collect();
                    let mut sum = v.sculpt_mask;
                    let mut cnt = 1_usize;
                    for hek in he_keys {
                        if let Some(he) = self.half_edges.get(hek) {
                            if let Some(nv) = self.vertices.get(he.target) {
                                sum += nv.sculpt_mask;
                                cnt += 1;
                            }
                        }
                    }
                    new_masks.push((vk, sum / cnt as f32));
                }
            }

            for (vk, m) in new_masks {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.sculpt_mask = m;
                }
            }
        }
    }

    /// Returns a new mesh containing only the faces whose vertices are all masked
    /// above `threshold`. Preserves vertex colours, UVs, and normals.
    pub fn extract_masked_mesh(&self, threshold: f32) -> Mesh {
        let mut new_mesh = Mesh::default();
        let mut vk_map: HashMap<VertexKey, VertexKey> = HashMap::new();

        for (vk, v) in &self.vertices {
            if v.sculpt_mask >= threshold {
                let new_vk = new_mesh.add_vertex(v.position);
                if let Some(nv) = new_mesh.vertices.get_mut(new_vk) {
                    nv.color = v.color;
                    nv.uv = v.uv;
                    nv.normal = v.normal;
                    nv.crease_weight = v.crease_weight;
                }
                vk_map.insert(vk, new_vk);
            }
        }

        let face_keys: Vec<_> = self.faces.keys().collect();
        for fk in face_keys {
            let verts = self.face_vertices(fk);
            let mapped: Option<Vec<VertexKey>> = verts.iter().map(|vk| vk_map.get(vk).copied()).collect();
            if let Some(mapped_verts) = mapped {
                let _ = new_mesh.add_face(&mapped_verts);
            }
        }

        new_mesh.update_normals();
        new_mesh
    }

    /// Auto-masks concave surface regions by measuring vertex normal divergence
    /// relative to the 1-ring neighbourhood. High curvature → higher mask.
    /// `strength` scales the amount of masking applied (0.0–1.0).
    pub fn mask_from_curvature(&mut self, strength: f32) {
        let str = strength.clamp(0.0, 1.0);
        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut curvatures: Vec<(VertexKey, f32)> = Vec::with_capacity(vkeys.len());

        for &vk in &vkeys {
            if let Some(v) = self.vertices.get(vk) {
                let he_keys: Vec<_> = v.half_edges.iter().copied().collect();
                let mut dot_sum = 0.0_f32;
                let mut cnt = 0_usize;
                for hek in he_keys {
                    if let Some(he) = self.half_edges.get(hek) {
                        if let Some(nv) = self.vertices.get(he.target) {
                            dot_sum += v.normal.dot(nv.normal);
                            cnt += 1;
                        }
                    }
                }
                let curv = if cnt > 0 {
                    // 0 = flat, 1 = maximally curved
                    (1.0 - (dot_sum / cnt as f32).clamp(-1.0, 1.0)) * 0.5
                } else {
                    0.0
                };
                curvatures.push((vk, curv));
            }
        }

        for (vk, c) in curvatures {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = (v.sculpt_mask + c * str).clamp(0.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::primitives::Primitives;

    #[test]
    fn test_grow_then_shrink_sculpt_mask() {
        let mut mesh = Primitives::create_cube(2.0);
        // Mask one vertex manually
        let first_vk = mesh.vertices.keys().next().unwrap();
        mesh.vertices.get_mut(first_vk).unwrap().sculpt_mask = 1.0;

        let masked_before = mesh.vertices.values().filter(|v| v.sculpt_mask > 0.5).count();
        mesh.grow_sculpt_mask(0.5);
        let masked_after_grow = mesh.vertices.values().filter(|v| v.sculpt_mask > 0.5).count();
        assert!(masked_after_grow >= masked_before);

        mesh.shrink_sculpt_mask(0.5);
        let masked_after_shrink = mesh.vertices.values().filter(|v| v.sculpt_mask > 0.5).count();
        assert!(masked_after_shrink <= masked_after_grow);
    }

    #[test]
    fn test_blur_sculpt_mask_converges() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        // Set half the vertices to 1.0
        let vkeys: Vec<_> = mesh.vertices.keys().collect();
        for &vk in vkeys.iter().take(vkeys.len() / 2) {
            mesh.vertices.get_mut(vk).unwrap().sculpt_mask = 1.0;
        }
        mesh.blur_sculpt_mask(5);
        // After blurring, all values should be in [0, 1]
        assert!(mesh.vertices.values().all(|v| v.sculpt_mask >= 0.0 && v.sculpt_mask <= 1.0));
    }

    #[test]
    fn test_extract_masked_mesh_empty_when_no_mask() {
        let mesh = Primitives::create_cube(2.0);
        let extracted = mesh.extract_masked_mesh(0.5);
        assert_eq!(extracted.vertices.len(), 0);
    }

    #[test]
    fn test_mask_from_curvature() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 16, 16);
        mesh.update_normals();
        mesh.mask_from_curvature(1.0);
        let any_masked = mesh.vertices.values().any(|v| v.sculpt_mask > 0.0);
        assert!(any_masked);
    }
}
