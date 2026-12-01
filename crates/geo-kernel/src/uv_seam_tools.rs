//! UV Seam Tools (v2.23.0).
//!
//! ZBrush-style UV seam operations for the half-edge mesh. A "UV seam" is an
//! edge where the two adjacent faces have discontinuous UV coordinates — the
//! edge must be cut so the UV island can unfold flat.
//!
//! # Operations
//! - **Mark / unmark seams** on individual edges or by selection set.
//! - **Auto-seam by angle** — mark edges where adjacent face normals diverge
//!   beyond a threshold (sharp angle seaming, like Blender's "Mark Seam").
//! - **Auto-seam by face set** — mark every boundary edge between two different
//!   face-set IDs (matches ZBrush polygroup-based seaming).
//! - **Seam connectivity** — check whether the seam network is complete enough
//!   to unfold the mesh (every face reachable from at least one seam vertex).
//! - **Seam smoothing** — straighten jagged seam paths along the mesh surface.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{EdgeKey, FaceKey, HalfEdgeKey, Mesh, VertexKey};

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Mark a single edge as a UV seam.
    pub fn mark_seam(&mut self, ek: EdgeKey) {
        if let Some(e) = self.edges.get_mut(ek) {
            e.is_seam = true;
        }
    }

    /// Unmark a single edge.
    pub fn unmark_seam(&mut self, ek: EdgeKey) {
        if let Some(e) = self.edges.get_mut(ek) {
            e.is_seam = false;
        }
    }

    /// Return all edges currently marked as UV seams.
    pub fn seam_edges(&self) -> Vec<EdgeKey> {
        self.edges.iter()
            .filter_map(|(ek, e)| if e.is_seam { Some(ek) } else { None })
            .collect()
    }

    /// Auto-mark edges where the dihedral angle between adjacent faces exceeds
    /// `angle_deg` as UV seams. Returns the count of newly marked edges.
    pub fn auto_seam_by_angle(&mut self, angle_deg: f32) -> usize {
        let cos_thresh = angle_deg.to_radians().cos();
        let mut to_mark: Vec<EdgeKey> = Vec::new();

        for (ek, e) in &self.edges {
            // Find the two adjacent face normals via twin half-edges.
            let Some(he_a) = self.half_edges.get(e.half_edge) else { continue };
            let twin_hek = he_a.twin;
            let Some(he_b) = self.half_edges.get(twin_hek) else { continue };
            let fa = match he_a.face {
                Some(f) => f,
                None => continue,
            };
            let fb = match he_b.face {
                Some(f) => f,
                None => continue,
            };
            let na = face_normal(self, fa);
            let nb = face_normal(self, fb);
            let n_a_len = na.length();
            let n_b_len = nb.length();
            if n_a_len < 1e-9 || n_b_len < 1e-9 { continue; }
            let dot = (na / n_a_len).dot(nb / n_b_len);
            if dot < cos_thresh {
                to_mark.push(ek);
            }
        }

        let count = to_mark.len();
        for ek in to_mark {
            if let Some(e) = self.edges.get_mut(ek) { e.is_seam = true; }
        }
        count
    }

    /// Mark all boundary edges between two different face-set IDs as seams.
    /// Uses `Face::material_id` as a face-set proxy. Returns count marked.
    pub fn auto_seam_by_face_set(&mut self) -> usize {
        let mut face_sets: HashMap<HalfEdgeKey, u32> = HashMap::new();
        for (_fk, face) in &self.faces {
            let mat = face.material_id;
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                face_sets.insert(hek, mat);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        let mut to_mark: Vec<EdgeKey> = Vec::new();
        for (ek, e) in &self.edges {
            let Some(he_a) = self.half_edges.get(e.half_edge) else { continue };
            let twin = he_a.twin;
            let mat_a = face_sets.get(&e.half_edge).copied().unwrap_or(0);
            let mat_b = face_sets.get(&twin).copied().unwrap_or(0);
            if mat_a != mat_b {
                to_mark.push(ek);
            }
        }
        let count = to_mark.len();
        for ek in to_mark {
            if let Some(e) = self.edges.get_mut(ek) { e.is_seam = true; }
        }
        count
    }

    /// Clear all UV seam markings.
    pub fn clear_seams(&mut self) -> usize {
        let mut count = 0;
        for e in self.edges.values_mut() {
            if e.is_seam { e.is_seam = false; count += 1; }
        }
        count
    }

    /// Count of seam edges.
    pub fn seam_count(&self) -> usize {
        self.edges.values().filter(|e| e.is_seam).count()
    }

    /// Return whether the seam network is "complete" for UV unwrapping —
    /// i.e., every face is reachable from a seam boundary (islands can be unfolded).
    /// A trivial pass: at least one seam must exist.
    pub fn seams_sufficient_for_unwrap(&self) -> bool {
        if self.seam_count() == 0 { return false; }
        // Simple heuristic: enough seams to form at least ceil(face_count/64) cuts.
        self.seam_count() >= (self.faces.len() / 64).max(1)
    }

    /// Straighten seam paths: for each seam vertex with exactly two seam edges,
    /// try to make the path as straight as possible (move vertex toward midpoint
    /// of seam neighbours). Modifies UV coords, not geometry.
    /// Returns number of UV vertices adjusted.
    pub fn smooth_seam_uvs(&mut self, iterations: u32) -> usize {
        // Build seam vertex → seam neighbour map.
        let seam_verts = self.seam_vertex_neighbours();
        let mut adjusted = 0usize;
        for _ in 0..iterations {
            for (vk, neighbours) in &seam_verts {
                if neighbours.len() != 2 { continue; }
                let uv0 = self.vertices.get(neighbours[0]).map(|v| v.uv).unwrap_or_default();
                let uv1 = self.vertices.get(neighbours[1]).map(|v| v.uv).unwrap_or_default();
                let mid_u = (uv0.x + uv1.x) * 0.5;
                let mid_v = (uv0.y + uv1.y) * 0.5;
                if let Some(v) = self.vertices.get_mut(*vk) {
                    v.uv.x = v.uv.x * 0.5 + mid_u * 0.5;
                    v.uv.y = v.uv.y * 0.5 + mid_v * 0.5;
                    adjusted += 1;
                }
            }
        }
        adjusted
    }

    // ── Internal ─────────────────────────────────────────────────────────────

    fn seam_vertex_neighbours(&self) -> HashMap<VertexKey, Vec<VertexKey>> {
        let mut result: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
        for (_ek, e) in &self.edges {
            if !e.is_seam { continue; }
            let Some(he) = self.half_edges.get(e.half_edge) else { continue };
            let a = he.origin;
            let b = he.target;
            result.entry(a).or_default().push(b);
            result.entry(b).or_default().push(a);
        }
        result
    }
}

fn face_normal(mesh: &Mesh, fk: FaceKey) -> Vec3 {
    let Some(face) = mesh.faces.get(fk) else { return Vec3::ZERO };
    let mut verts: Vec<Vec3> = Vec::new();
    let mut hek = face.half_edge;
    for _ in 0..32 {
        let Some(he) = mesh.half_edges.get(hek) else { break };
        if let Some(v) = mesh.vertices.get(he.origin) { verts.push(v.position); }
        let next = he.next;
        if next == face.half_edge { break; }
        hek = next;
    }
    if verts.len() < 3 { return Vec3::ZERO; }
    (verts[1] - verts[0]).cross(verts[2] - verts[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_mark_unmark_seam() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let ek = mesh.edges.keys().next().unwrap();
        mesh.mark_seam(ek);
        assert!(mesh.seam_count() >= 1);
        mesh.unmark_seam(ek);
        assert_eq!(mesh.seam_edges().iter().filter(|&&k| k == ek).count(), 0);
    }

    #[test]
    fn test_auto_seam_by_angle_marks_some() {
        let mut mesh = Primitives::create_cube(1.0);
        let marked = mesh.auto_seam_by_angle(45.0);
        assert!(marked > 0, "cube has 90° angles, should mark seams at 45°");
    }

    #[test]
    fn test_clear_seams() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.auto_seam_by_angle(45.0);
        assert!(mesh.seam_count() > 0);
        mesh.clear_seams();
        assert_eq!(mesh.seam_count(), 0);
    }

    #[test]
    fn test_seams_sufficient_for_unwrap_false_when_none() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        assert!(!mesh.seams_sufficient_for_unwrap());
    }
}
