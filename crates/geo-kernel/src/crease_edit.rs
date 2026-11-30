//! Crease Weight Editor (v2.14.0).
//!
//! Operations for editing `crease_weight` on edges and vertices:
//! - **spread_crease_weight**: diffuse high crease weights to neighbouring edges.
//! - **auto_crease_by_curvature**: set crease weight proportional to estimated
//!   mean curvature magnitude (complement to `auto_crease_by_angle`).
//! - **invert_crease_weights**: 1.0 − weight for all edges and vertices.
//! - **normalize_crease_weights**: rescale all weights to [0, 1].
//! - **threshold_crease_weights**: binarise to 0 or 1 at a given threshold.
//! - **crease_from_mask**: copy sculpt_mask → vertex crease_weight.

use core_math::Vec3;

use crate::mesh::{EdgeKey, Mesh, VertexKey};

impl Mesh {
    /// Diffuse crease weights outward from sharp edges via Laplacian averaging.
    /// Each iteration propagates weight to adjacent edges through shared vertices.
    pub fn spread_crease_weight(&mut self, iterations: u32, factor: f32) {
        let factor = factor.clamp(0.0, 1.0);
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();

        for _ in 0..iterations {
            // Collect per-vertex max crease from adjacent edges (immutable pass).
            let vert_max: Vec<(VertexKey, f32)> = {
                use std::collections::HashMap;
                let mut vmap: HashMap<VertexKey, f32> = HashMap::new();
                for &ek in &edge_keys {
                    let cw = self.edges.get(ek).map(|e| e.crease_weight).unwrap_or(0.0);
                    if cw <= 0.0 { continue; }
                    if let Some(edge) = self.edges.get(ek) {
                        if let Some(he) = self.half_edges.get(edge.half_edge) {
                            let e = vmap.entry(he.origin).or_insert(0.0);
                            *e = e.max(cw);
                            let e = vmap.entry(he.target).or_insert(0.0);
                            *e = e.max(cw);
                        }
                    }
                }
                vmap.into_iter().collect()
            };

            // Spread: for each edge, blend crease_weight toward the max crease
            // of its endpoint vertices.
            for &ek in &edge_keys {
                let (origin, target, existing_cw) = {
                    let Some(edge) = self.edges.get(ek) else { continue };
                    let Some(he) = self.half_edges.get(edge.half_edge) else { continue };
                    (he.origin, he.target, edge.crease_weight)
                };
                let v_cw = vert_max.iter()
                    .find(|(vk, _)| *vk == origin || *vk == target)
                    .map(|(_, w)| *w)
                    .unwrap_or(0.0);
                let new_cw = existing_cw + (v_cw - existing_cw) * factor;
                if let Some(edge) = self.edges.get_mut(ek) {
                    edge.crease_weight = new_cw.clamp(0.0, 1.0);
                    if edge.crease_weight > 0.01 {
                        edge.is_sharp = true;
                    }
                }
            }
        }
    }

    /// Set `crease_weight` proportional to estimated mean curvature at each vertex.
    /// High curvature → high crease weight. `strength` ∈ [0, 1] scales the result.
    pub fn auto_crease_by_curvature(&mut self, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        // Compute per-vertex curvature estimate (Laplacian magnitude).
        let curvatures: Vec<(VertexKey, f32)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let pos = v.position;
                let hes = v.half_edges.clone();
                let mut sum = Vec3::ZERO;
                let mut count = 0;
                for hek in hes {
                    if let Some(he) = self.half_edges.get(hek) {
                        if let Some(nb) = self.vertices.get(he.target) {
                            sum += nb.position;
                            count += 1;
                        }
                    }
                }
                if count == 0 { return None; }
                let laplacian = sum / count as f32 - pos;
                Some((vk, laplacian.length()))
            })
            .collect();

        // Normalise curvatures to [0, 1].
        let max_c = curvatures.iter().map(|(_, c)| *c).fold(0.0_f32, f32::max);
        if max_c < 1e-9 { return; }

        // Apply to vertex crease weight.
        for (vk, c) in &curvatures {
            let cw = (c / max_c) * strength;
            if let Some(v) = self.vertices.get_mut(*vk) {
                v.crease_weight = cw;
            }
        }

        // Propagate to edges: set edge crease_weight to max of endpoint vertices.
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();
        for ek in edge_keys {
            let (cw_a, cw_b) = {
                let Some(edge) = self.edges.get(ek) else { continue };
                let Some(he) = self.half_edges.get(edge.half_edge) else { continue };
                let cw_a = self.vertices.get(he.origin).map(|v| v.crease_weight).unwrap_or(0.0);
                let cw_b = self.vertices.get(he.target).map(|v| v.crease_weight).unwrap_or(0.0);
                (cw_a, cw_b)
            };
            let cw = cw_a.max(cw_b);
            if let Some(edge) = self.edges.get_mut(ek) {
                edge.crease_weight = cw;
                edge.is_sharp = cw > 0.5;
            }
        }
    }

    /// Invert all edge and vertex crease weights: `1.0 − weight`.
    pub fn invert_crease_weights(&mut self) {
        for edge in self.edges.values_mut() {
            edge.crease_weight = 1.0 - edge.crease_weight;
            edge.is_sharp = edge.crease_weight > 0.5;
        }
        for v in self.vertices.values_mut() {
            v.crease_weight = 1.0 - v.crease_weight;
        }
    }

    /// Rescale all crease weights so the maximum is 1.0 and the minimum is 0.0.
    pub fn normalize_crease_weights(&mut self) {
        let max_e = self.edges.values().map(|e| e.crease_weight).fold(0.0_f32, f32::max);
        let min_e = self.edges.values().map(|e| e.crease_weight).fold(f32::MAX, f32::min);
        let range = (max_e - min_e).max(1e-9);
        for edge in self.edges.values_mut() {
            edge.crease_weight = (edge.crease_weight - min_e) / range;
        }
        let max_v = self.vertices.values().map(|v| v.crease_weight).fold(0.0_f32, f32::max);
        let min_v = self.vertices.values().map(|v| v.crease_weight).fold(f32::MAX, f32::min);
        let range_v = (max_v - min_v).max(1e-9);
        for v in self.vertices.values_mut() {
            v.crease_weight = (v.crease_weight - min_v) / range_v;
        }
    }

    /// Binarise all crease weights: values ≥ `threshold` → 1.0, below → 0.0.
    pub fn threshold_crease_weights(&mut self, threshold: f32) {
        for edge in self.edges.values_mut() {
            if edge.crease_weight >= threshold {
                edge.crease_weight = 1.0;
                edge.is_sharp = true;
            } else {
                edge.crease_weight = 0.0;
                edge.is_sharp = false;
            }
        }
        for v in self.vertices.values_mut() {
            v.crease_weight = if v.crease_weight >= threshold { 1.0 } else { 0.0 };
        }
    }

    /// Copy `sculpt_mask` values to `crease_weight` on vertices, then propagate
    /// the max to adjacent edges. Useful for painting crease weight interactively
    /// using the standard mask brush.
    pub fn crease_from_mask(&mut self) {
        // Copy mask → vertex crease_weight.
        for v in self.vertices.values_mut() {
            v.crease_weight = v.sculpt_mask;
        }
        // Propagate to edges.
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();
        for ek in edge_keys {
            let cw = {
                let Some(edge) = self.edges.get(ek) else { continue };
                let Some(he) = self.half_edges.get(edge.half_edge) else { continue };
                let cw_a = self.vertices.get(he.origin).map(|v| v.crease_weight).unwrap_or(0.0);
                let cw_b = self.vertices.get(he.target).map(|v| v.crease_weight).unwrap_or(0.0);
                cw_a.max(cw_b)
            };
            if let Some(edge) = self.edges.get_mut(ek) {
                edge.crease_weight = cw;
                edge.is_sharp = cw > 0.5;
            }
        }
    }

    /// Set all edge and vertex crease weights to 0.0 (clear all creases).
    pub fn clear_crease_weights(&mut self) {
        for edge in self.edges.values_mut() {
            edge.crease_weight = 0.0;
            edge.is_sharp = false;
        }
        for v in self.vertices.values_mut() {
            v.crease_weight = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_clear_crease_weights() {
        let mut mesh = Primitives::create_cube(2.0);
        for e in mesh.edges.values_mut() { e.crease_weight = 1.0; e.is_sharp = true; }
        mesh.clear_crease_weights();
        for e in mesh.edges.values() {
            assert_eq!(e.crease_weight, 0.0);
            assert!(!e.is_sharp);
        }
    }

    #[test]
    fn test_threshold_crease_weights_binarises() {
        let mut mesh = Primitives::create_cube(2.0);
        for (i, e) in mesh.edges.values_mut().enumerate() {
            e.crease_weight = if i % 2 == 0 { 0.8 } else { 0.2 };
        }
        mesh.threshold_crease_weights(0.5);
        for e in mesh.edges.values() {
            assert!(e.crease_weight == 0.0 || e.crease_weight == 1.0);
        }
    }

    #[test]
    fn test_invert_crease_weights_round_trip() {
        let mut mesh = Primitives::create_cube(2.0);
        for e in mesh.edges.values_mut() { e.crease_weight = 0.3; }
        mesh.invert_crease_weights();
        for e in mesh.edges.values() {
            assert!((e.crease_weight - 0.7).abs() < 1e-5);
        }
        mesh.invert_crease_weights(); // back to 0.3
        for e in mesh.edges.values() {
            assert!((e.crease_weight - 0.3).abs() < 1e-5);
        }
    }

    #[test]
    fn test_auto_crease_by_curvature_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        mesh.auto_crease_by_curvature(1.0);
        let any_nonzero = mesh.edges.values().any(|e| e.crease_weight > 0.0);
        assert!(any_nonzero);
    }

    #[test]
    fn test_crease_from_mask_copies_mask() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 0.6; }
        mesh.crease_from_mask();
        for v in mesh.vertices.values() {
            assert!((v.crease_weight - 0.6).abs() < 1e-5);
        }
    }
}
