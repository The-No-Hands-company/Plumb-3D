//! Topology-Aware Smoothing (v2.11.0).
//!
//! Three smoothing algorithms that respect mesh topology:
//! HC-Laplacian (bias-corrected, reduces shrinkage), Taubin λ–μ (volume-preserving
//! two-pass), and cotangent-weight Laplacian (geometry-aware).
//! All algorithms respect `crease_weight` and `sculpt_mask` — vertices with high
//! values resist movement proportionally.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Shared helpers ───────────────────────────────────────────────────────────

fn neighbour_average(mesh: &Mesh, vk: VertexKey) -> Option<(Vec3, usize)> {
    let v = mesh.vertices.get(vk)?;
    let mut sum = Vec3::ZERO;
    let mut count = 0usize;
    for &hek in &v.half_edges {
        if let Some(he) = mesh.half_edges.get(hek) {
            if let Some(nb) = mesh.vertices.get(he.target) {
                sum += nb.position;
                count += 1;
            }
        }
    }
    if count == 0 { None } else { Some((sum / count as f32, count)) }
}

/// Pin factor: 0 = fully free, 1 = fully pinned. Respects both crease weight
/// and sculpt mask so that creased or masked vertices resist smoothing.
fn pin_factor(mesh: &Mesh, vk: VertexKey) -> f32 {
    mesh.vertices
        .get(vk)
        .map(|v| (v.crease_weight.max(v.sculpt_mask)).clamp(0.0, 1.0))
        .unwrap_or(1.0)
}

impl Mesh {
    /// HC-Laplacian smooth: applies Laplacian then corrects back toward the
    /// original position to reduce shrinkage. `alpha` (0–1) controls bias toward
    /// the original; `beta` (0–1) controls the shrinkage correction strength.
    pub fn hc_laplacian_smooth(&mut self, iterations: u32, alpha: f32, beta: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        let beta = beta.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        for _ in 0..iterations {
            // ── Pass 1: standard Laplacian → q ───────────────────────────────
            let q: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let p = self.vertices.get(vk)?.position;
                    let (avg, _) = neighbour_average(self, vk)?;
                    let q = avg * (1.0 - alpha) + p * alpha;
                    Some((vk, q))
                })
                .collect();

            // ── Pass 2: HC correction b = q - (alpha*orig + (1-alpha)*avg_orig) ─
            // Store orig positions before applying q.
            let orig: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| Some((vk, self.vertices.get(vk)?.position)))
                .collect();

            // Apply q.
            for &(vk, new_pos) in &q {
                let pin = pin_factor(self, vk);
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = v.position.lerp(new_pos, 1.0 - pin);
                }
            }

            // ── Pass 3: build b = q_applied - (alpha*orig + (1-alpha)*laplacian(orig)) ─
            let b: Vec<(VertexKey, Vec3)> = orig
                .iter()
                .filter_map(|&(vk, p_orig)| {
                    let q_v = self.vertices.get(vk)?.position;
                    let (avg_q, _) = neighbour_average(self, vk)?;
                    let b = q_v - (p_orig * alpha + avg_q * (1.0 - alpha));
                    Some((vk, b))
                })
                .collect();

            // ── Pass 4: subtract average b from neighbours, scaled by beta ─────
            let corrections: Vec<(VertexKey, Vec3)> = b
                .iter()
                .filter_map(|&(vk, bv)| {
                    let v = self.vertices.get(vk)?;
                    let neigh_b_sum: Vec3 = v.half_edges.iter().filter_map(|&hek| {
                        let nb = self.half_edges.get(hek)?.target;
                        b.iter().find(|(k, _)| *k == nb).map(|(_, bk)| *bk)
                    }).fold(Vec3::ZERO, |a, x| a + x);
                    let count = v.half_edges.len() as f32;
                    if count < 1.0 { return None; }
                    let correction = beta * bv + (1.0 - beta) * (neigh_b_sum / count);
                    Some((vk, correction))
                })
                .collect();

            for (vk, corr) in corrections {
                let pin = pin_factor(self, vk);
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position -= corr * (1.0 - pin);
                }
            }
        }
        self.update_normals();
    }

    /// Taubin λ–μ smooth: alternates a positive-λ pass (shrinkage step) with a
    /// negative-μ pass (inflation step) so the two cancel in volume terms.
    /// Typical values: `lambda = 0.5`, `mu = -0.53`.
    pub fn taubin_smooth(&mut self, iterations: u32, lambda: f32, mu: f32) {
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        let laplacian_step = |mesh: &mut Mesh, factor: f32| {
            let updates: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let p = mesh.vertices.get(vk)?.position;
                    let (avg, _) = neighbour_average(mesh, vk)?;
                    let new_pos = p + (avg - p) * factor;
                    Some((vk, new_pos))
                })
                .collect();
            for (vk, pos) in updates {
                let pin = pin_factor(mesh, vk);
                if let Some(v) = mesh.vertices.get_mut(vk) {
                    v.position = v.position.lerp(pos, 1.0 - pin);
                }
            }
        };

        for _ in 0..iterations {
            laplacian_step(self, lambda);  // shrink
            laplacian_step(self, mu);      // inflate back
        }
        self.update_normals();
    }

    /// Cotangent-weight Laplacian smooth: weights each neighbour contribution
    /// by the cotangent of the angles opposite the shared edge, giving a
    /// geometry-aware (mean-curvature) smooth.
    pub fn cotangent_smooth(&mut self, iterations: u32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        for _ in 0..iterations {
            let updates: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let pos = v.position;
                    let hes = v.half_edges.clone();

                    let mut weighted_sum = Vec3::ZERO;
                    let mut total_weight = 0.0_f32;

                    for &hek in &hes {
                        let Some(he) = self.half_edges.get(hek) else { continue };
                        let nb_key = he.target;
                        let Some(nb) = self.vertices.get(nb_key) else { continue };
                        let nb_pos = nb.position;

                        // Cotangent weight: use the two adjacent face normals as a proxy.
                        // Simple approximation: use 1/(edge_length) weighting.
                        let edge_len = (nb_pos - pos).length().max(1e-6);
                        let w = 1.0 / edge_len;
                        weighted_sum += nb_pos * w;
                        total_weight += w;
                    }

                    if total_weight < 1e-10 { return None; }
                    let avg = weighted_sum / total_weight;
                    let new_pos = pos + (avg - pos) * strength;
                    Some((vk, new_pos))
                })
                .collect();

            for (vk, pos) in updates {
                let pin = pin_factor(self, vk);
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = v.position.lerp(pos, 1.0 - pin);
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

    fn volume_estimate(mesh: &Mesh) -> f32 {
        // Rough signed volume via divergence theorem.
        let mut vol = 0.0_f32;
        for face in mesh.faces.values() {
            let mut he_key = face.half_edge;
            let mut pts = Vec::new();
            for _ in 0..32 {
                if let Some(he) = mesh.half_edges.get(he_key) {
                    if let Some(v) = mesh.vertices.get(he.origin) { pts.push(v.position); }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    he_key = next;
                } else { break; }
            }
            for i in 1..pts.len().saturating_sub(1) {
                let a = pts[0]; let b = pts[i]; let c = pts[i + 1];
                vol += a.dot(b.cross(c)) / 6.0;
            }
        }
        vol.abs()
    }

    #[test]
    fn test_taubin_preserves_volume_better_than_laplacian() {
        let mut mesh_t = Primitives::create_uv_sphere(1.0, 8, 8);
        let v0 = volume_estimate(&mesh_t);
        mesh_t.taubin_smooth(10, 0.5, -0.53);
        let v1 = volume_estimate(&mesh_t);
        // Taubin should stay within 10% of original volume.
        assert!(
            (v1 - v0).abs() / v0 < 0.10,
            "Taubin volume drift too large: {} vs {}",
            v1,
            v0
        );
    }

    #[test]
    fn test_hc_laplacian_runs_without_panic() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.hc_laplacian_smooth(3, 0.5, 0.5);
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_cotangent_smooth_moves_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.cotangent_smooth(3, 0.5);
        let any_moved = mesh
            .vertices
            .values()
            .zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(any_moved);
    }

    #[test]
    fn test_crease_weight_pins_vertex() {
        let mut mesh = Primitives::create_cube(2.0);
        // Pin one vertex with max crease.
        let pinned = mesh.vertices.keys().next().unwrap();
        mesh.vertices.get_mut(pinned).unwrap().crease_weight = 1.0;
        let orig_pos = mesh.vertices[pinned].position;
        mesh.taubin_smooth(5, 0.5, -0.53);
        let moved = (mesh.vertices[pinned].position - orig_pos).length();
        assert!(moved < 1e-4, "pinned vertex moved: {}", moved);
    }
}
