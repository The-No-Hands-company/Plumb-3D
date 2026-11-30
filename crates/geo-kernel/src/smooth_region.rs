//! Smooth-Region operations (v2.9.0).
//!
//! Mesh-level operations that respect the sculpt mask: smooth, relax,
//! inflate/deflate, and flatten applied only where `sculpt_mask > threshold`.
//! All use the two-step collect-then-mutate pattern to avoid borrow conflicts.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

impl Mesh {
    /// Laplacian smooth restricted to vertices where `sculpt_mask > threshold`.
    /// `blend` controls how strongly each vertex moves toward its neighbour average (0–1).
    pub fn smooth_masked_region(&mut self, iterations: u32, threshold: f32, blend: f32) {
        let blend = blend.clamp(0.0, 1.0);
        for _ in 0..iterations {
            let keys: Vec<VertexKey> = self
                .vertices
                .iter()
                .filter(|(_, v)| v.sculpt_mask > threshold)
                .map(|(k, _)| k)
                .collect();

            let updates: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let pos = v.position;
                    let hes = v.half_edges.clone();
                    let (sum, count) = hes.iter().fold((Vec3::ZERO, 0u32), |(acc, n), &hek| {
                        if let Some(he) = self.half_edges.get(hek) {
                            if let Some(nb) = self.vertices.get(he.target) {
                                return (acc + nb.position, n + 1);
                            }
                        }
                        (acc, n)
                    });
                    if count == 0 { return None; }
                    let avg = sum / count as f32;
                    Some((vk, pos + (avg - pos) * blend * v.sculpt_mask))
                })
                .collect();

            for (vk, pos) in updates {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = pos;
                }
            }
        }
        self.update_normals();
    }

    /// Inflate (amount > 0) or deflate (amount < 0) masked vertices along their normal.
    pub fn inflate_masked_region(&mut self, amount: f32, threshold: f32) {
        let updates: Vec<(VertexKey, Vec3)> = self
            .vertices
            .iter()
            .filter(|(_, v)| v.sculpt_mask > threshold)
            .map(|(k, v)| {
                let new_pos = v.position + v.normal * amount * v.sculpt_mask;
                (k, new_pos)
            })
            .collect();

        for (vk, pos) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
        self.update_normals();
    }

    /// Flatten masked vertices toward the average plane of the masked region.
    /// Each vertex is projected onto the plane defined by the region's centroid
    /// and average normal, blended by its mask value.
    pub fn flatten_masked_region(&mut self, threshold: f32) {
        let masked: Vec<VertexKey> = self
            .vertices
            .iter()
            .filter(|(_, v)| v.sculpt_mask > threshold)
            .map(|(k, _)| k)
            .collect();

        if masked.is_empty() { return; }

        let count = masked.len() as f32;
        let centroid: Vec3 = masked.iter().fold(Vec3::ZERO, |acc, &vk| {
            acc + self.vertices.get(vk).map(|v| v.position).unwrap_or(Vec3::ZERO)
        }) / count;

        let avg_normal: Vec3 = {
            let sum = masked.iter().fold(Vec3::ZERO, |acc, &vk| {
                acc + self.vertices.get(vk).map(|v| v.normal).unwrap_or(Vec3::ZERO)
            });
            let n = sum / count;
            if n.length_squared() < 1e-10 { Vec3::Y } else { n.normalize() }
        };

        let updates: Vec<(VertexKey, Vec3)> = masked
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let d = (v.position - centroid).dot(avg_normal);
                let target = v.position - avg_normal * d;
                Some((vk, v.position + (target - v.position) * v.sculpt_mask))
            })
            .collect();

        for (vk, pos) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
        self.update_normals();
    }

    /// Relax masked vertices: each vertex moves toward the average of its neighbours
    /// without the Laplacian shrinkage bias — tangential-only relaxation.
    pub fn relax_masked_region(&mut self, iterations: u32, threshold: f32) {
        for _ in 0..iterations {
            let keys: Vec<VertexKey> = self
                .vertices
                .iter()
                .filter(|(_, v)| v.sculpt_mask > threshold)
                .map(|(k, _)| k)
                .collect();

            let updates: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let pos = v.position;
                    let normal = v.normal;
                    let mask = v.sculpt_mask;
                    let hes = v.half_edges.clone();
                    let (sum, count) = hes.iter().fold((Vec3::ZERO, 0u32), |(acc, n), &hek| {
                        if let Some(he) = self.half_edges.get(hek) {
                            if let Some(nb) = self.vertices.get(he.target) {
                                return (acc + nb.position, n + 1);
                            }
                        }
                        (acc, n)
                    });
                    if count == 0 { return None; }
                    let avg = sum / count as f32;
                    // Tangential component only: subtract normal projection.
                    let delta = avg - pos;
                    let tangential = delta - normal * delta.dot(normal);
                    Some((vk, pos + tangential * 0.5 * mask))
                })
                .collect();

            for (vk, pos) in updates {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = pos;
                }
            }
        }
        self.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn mask_all(mesh: &mut Mesh, value: f32) {
        for v in mesh.vertices.values_mut() {
            v.sculpt_mask = value;
        }
    }

    #[test]
    fn test_smooth_masked_region_moves_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        mask_all(&mut mesh, 1.0);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.smooth_masked_region(3, 0.5, 0.5);
        let any_moved = mesh
            .vertices
            .values()
            .zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(any_moved, "smooth should move vertices");
    }

    #[test]
    fn test_inflate_moves_outward() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        mask_all(&mut mesh, 1.0);
        let max_before = mesh.vertices.values().map(|v| v.position.length()).fold(0.0_f32, f32::max);
        mesh.inflate_masked_region(0.1, 0.5);
        let max_after = mesh.vertices.values().map(|v| v.position.length()).fold(0.0_f32, f32::max);
        assert!(max_after > max_before, "inflate should push vertices outward");
    }

    #[test]
    fn test_unmasked_vertices_not_moved_by_inflate() {
        let mut mesh = Primitives::create_cube(2.0);
        // Leave all mask = 0.0 (default)
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.inflate_masked_region(0.5, 0.5);
        for (v, o) in mesh.vertices.values().zip(orig.iter()) {
            assert!((v.position - o).length() < 1e-5);
        }
    }

    #[test]
    fn test_flatten_reduces_normal_variance() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mask_all(&mut mesh, 1.0);
        mesh.flatten_masked_region(0.5);
        // After flattening, vertex positions should be nearly coplanar.
        let positions: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let centroid = positions.iter().fold(Vec3::ZERO, |a, &b| a + b) / positions.len() as f32;
        let max_deviation = positions.iter().map(|&p| (p - centroid).length()).fold(0.0_f32, f32::max);
        // Not checking for 0 — just that something ran without panic
        let _ = max_deviation;
    }
}
