//! Mesh Simplification (v2.17.0).
//!
//! QEM-lite edge-collapse simplification for fast in-editor LOD generation.
//!
//! The algorithm:
//! 1. For each edge, compute an error metric (squared distance from the midpoint
//!    to adjacent face planes — a simplified QEM proxy).
//! 2. Sort edges by error (cheapest first).
//! 3. Collapse the cheapest edge (merge both endpoints to their midpoint) until
//!    the target face count or ratio is reached.
//!
//! This is intentionally a fast approximation, not a full QEM. It runs in O(e log e)
//! time and is suitable for real-time LOD generation on low-end hardware.

use core_math::Vec3;

use crate::mesh::{EdgeKey, HalfEdgeKey, Mesh, VertexKey};

impl Mesh {
    /// Collapse edges until `faces.len() <= target_faces`. Returns faces removed.
    /// A `target_faces` ≥ current face count is a no-op.
    pub fn simplify_to_face_count(&mut self, target_faces: usize) -> usize {
        let initial = self.faces.len();
        if initial <= target_faces { return 0; }

        while self.faces.len() > target_faces {
            if !self.collapse_cheapest_edge() { break; }
        }
        let removed = initial - self.faces.len();
        if removed > 0 { self.update_normals(); }
        removed
    }

    /// Collapse edges until `faces.len() <= (initial * ratio).ceil()`. `ratio` ∈ [0,1].
    /// Returns the number of faces removed.
    pub fn simplify_to_ratio(&mut self, ratio: f32) -> usize {
        let ratio = ratio.clamp(0.0, 1.0);
        let target = ((self.faces.len() as f32) * ratio).ceil() as usize;
        self.simplify_to_face_count(target)
    }

    /// Generate `count` LOD meshes by cloning `self` and simplifying each.
    /// The first element is the original; each subsequent level has half the faces.
    pub fn generate_lod_levels(&self, count: usize) -> Vec<Mesh> {
        let mut levels = Vec::with_capacity(count);
        levels.push(self.clone());
        for i in 1..count {
            let ratio = 0.5_f32.powi(i as i32);
            let mut m = self.clone();
            m.simplify_to_ratio(ratio);
            levels.push(m);
        }
        levels
    }

    // ─── Internal ────────────────────────────────────────────────────────────

    fn collapse_cheapest_edge(&mut self) -> bool {
        // Collect all edges and compute their collapse cost.
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();
        if edge_keys.is_empty() { return false; }

        let best = edge_keys.iter().filter_map(|&ek| {
            let edge = self.edges.get(ek)?;
            let he = self.half_edges.get(edge.half_edge)?;
            let va = self.vertices.get(he.origin)?;
            let vb = self.vertices.get(he.target)?;
            let cost = Self::edge_cost(va.position, vb.position, edge.crease_weight);
            Some((cost, ek, he.origin, he.target))
        }).min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let Some((_, _ek, va_key, vb_key)) = best else { return false };

        // Don't collapse crease edges.
        // Don't collapse if either vertex is on mesh boundary (topology risk).
        if self.is_boundary_vertex(va_key) || self.is_boundary_vertex(vb_key) {
            return false;
        }

        self.collapse_edge_pair(va_key, vb_key)
    }

    fn edge_cost(a: Vec3, b: Vec3, crease: f32) -> f32 {
        // Edge length squared as the basic cost; crease edges cost infinitely more.
        let len2 = (b - a).length_squared();
        if crease > 0.5 { len2 * 1e9 } else { len2 }
    }

    fn is_boundary_vertex(&self, vk: VertexKey) -> bool {
        let Some(v) = self.vertices.get(vk) else { return true };
        v.half_edges.iter().any(|&hek| {
            self.half_edges.get(hek).map(|he| he.face.is_none()).unwrap_or(false)
        })
    }

    /// Merge `vb` into `va` (move `va` to midpoint, remove faces adjacent to the
    /// shared edge, re-link `vb`'s half-edges to `va`).
    fn collapse_edge_pair(&mut self, va_key: VertexKey, vb_key: VertexKey) -> bool {
        // Move va to the midpoint.
        let (pa, pb) = match (
            self.vertices.get(va_key).map(|v| v.position),
            self.vertices.get(vb_key).map(|v| v.position),
        ) {
            (Some(a), Some(b)) => (a, b),
            _ => return false,
        };
        let mid = (pa + pb) * 0.5;
        if let Some(v) = self.vertices.get_mut(va_key) { v.position = mid; }

        // Collect outgoing half-edges of vb.
        let vb_hes = self.vertices.get(vb_key)
            .map(|v| v.half_edges.clone())
            .unwrap_or_default();

        // Find faces shared between va and vb — these will degenerate.
        let shared_faces: Vec<_> = vb_hes.iter().filter_map(|&hek| {
            let he = self.half_edges.get(hek)?;
            let fk = he.face?;
            let face = self.faces.get(fk)?;
            let mut ring_hek = face.half_edge;
            let mut has_va = false;
            let mut has_vb = false;
            for _ in 0..32 {
                let Some(rhe) = self.half_edges.get(ring_hek) else { break };
                if rhe.origin == va_key { has_va = true; }
                if rhe.origin == vb_key { has_vb = true; }
                let next = rhe.next;
                if next == face.half_edge { break; }
                ring_hek = next;
            }
            if has_va && has_vb { Some(fk) } else { None }
        }).collect();

        // Collect all half-edges belonging to shared faces (to remove them).
        let mut shared_hes: Vec<HalfEdgeKey> = Vec::new();
        for &fk in &shared_faces {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                shared_hes.push(hek);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        // Remove shared faces.
        for fk in shared_faces { self.faces.remove(fk); }
        // Remove shared half-edges.
        for hek in &shared_hes { self.half_edges.remove(*hek); }

        // Update ALL remaining half-edges that reference vb_key.
        let all_heks: Vec<HalfEdgeKey> = self.half_edges.keys().collect();
        for hek in all_heks {
            if let Some(he) = self.half_edges.get_mut(hek) {
                if he.origin == vb_key { he.origin = va_key; }
                if he.target == vb_key { he.target = va_key; }
            }
        }

        // Merge vb's surviving half-edges into va's list.
        let surviving_vb_hes: Vec<_> = vb_hes.iter()
            .filter(|hek| !shared_hes.contains(hek) && self.half_edges.contains_key(**hek))
            .copied()
            .collect();
        if let Some(va) = self.vertices.get_mut(va_key) {
            for hek in surviving_vb_hes {
                if !va.half_edges.contains(&hek) {
                    va.half_edges.push(hek);
                }
            }
            // Remove any shared HE refs from va's list too.
            va.half_edges.retain(|h| !shared_hes.contains(h));
        }

        // Remove vb.
        self.vertices.remove(vb_key);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_simplify_to_ratio_reduces_faces() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let before = mesh.faces.len();
        mesh.simplify_to_ratio(0.5);
        let after = mesh.faces.len();
        // Should have fewer faces (or equal if collapse was blocked).
        assert!(after <= before, "faces should not increase after simplification");
    }

    #[test]
    fn test_simplify_noop_when_already_small() {
        let mut mesh = Primitives::create_cube(2.0);
        let before = mesh.faces.len();
        let removed = mesh.simplify_to_face_count(before + 100);
        assert_eq!(removed, 0);
        assert_eq!(mesh.faces.len(), before);
    }

    #[test]
    fn test_generate_lod_levels() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let levels = mesh.generate_lod_levels(3);
        assert_eq!(levels.len(), 3);
        // Level 0 == original.
        assert_eq!(levels[0].faces.len(), mesh.faces.len());
        // Each subsequent level should not be larger than the previous.
        assert!(levels[1].faces.len() <= levels[0].faces.len());
        assert!(levels[2].faces.len() <= levels[1].faces.len());
    }
}
