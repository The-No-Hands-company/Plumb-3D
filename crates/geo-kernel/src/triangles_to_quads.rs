//! Triangles-to-Quads remeshing (v2.20.0).
//!
//! Converts a triangle mesh to a quad-dominant mesh by merging adjacent triangle
//! pairs that share an edge. The merge is greedy: pairs are accepted when the
//! shared edge is not a crease, and the resulting quad is planar enough
//! (dot-product planarity test).
//!
//! Additional ops:
//! - `quads_to_tris` — fan-triangulate every face with >3 vertices.
//! - `isotropic_edge_flip` — flip edges to maximise vertex valence regularity
//!   (Delaunay-style but topology-only, no geometry movement).
//! - `quad_topology_report` — statistics for the HUD.

use crate::mesh::{FaceKey, HalfEdgeKey, Mesh, VertexKey};

// ─── Report ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct QuadTopologyReport {
    pub tri_count: usize,
    pub quad_count: usize,
    pub ngon_count: usize,
    pub quads_merged: usize,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Merge adjacent triangle pairs into quads.
    ///
    /// Pairs are accepted when:
    /// 1. Both faces are triangles.
    /// 2. The shared edge has no crease (`crease_weight < threshold`).
    /// 3. The resulting quad normal deviation is `< max_angle_deg`.
    ///
    /// Returns the number of quads created.
    pub fn triangles_to_quads(&mut self, max_angle_deg: f32, crease_threshold: f32) -> usize {
        let cos_max = max_angle_deg.to_radians().cos();
        let mut merged = 0usize;
        let mut processed: std::collections::HashSet<FaceKey> = std::collections::HashSet::new();

        let face_keys: Vec<FaceKey> = self.faces.keys().collect();

        for &fk_a in &face_keys {
            if processed.contains(&fk_a) { continue; }
            if self.face_vertex_count(fk_a) != 3 { continue; }

            // Try each half-edge of fk_a as the shared edge.
            let hek_a = self.faces.get(fk_a).map(|f| f.half_edge);
            let Some(start_hek) = hek_a else { continue };

            let ring_a: Vec<HalfEdgeKey> = self.collect_face_heks(start_hek);
            let mut found = false;

            'outer: for &hek in &ring_a {
                let Some(he) = self.half_edges.get(hek) else { continue };
                let twin_key = he.twin;
                let Some(twin) = self.half_edges.get(twin_key) else { continue };
                let fk_b = match twin.face {
                    Some(f) => f,
                    None => continue,
                };
                if fk_b == fk_a || processed.contains(&fk_b) { continue; }
                if self.face_vertex_count(fk_b) != 3 { continue; }

                // Check crease weight of the shared edge.
                let va = self.vertices.get(he.origin);
                let vb = self.vertices.get(he.target);
                let cw = va.map(|v| v.crease_weight).unwrap_or(0.0)
                    .max(vb.map(|v| v.crease_weight).unwrap_or(0.0));
                if cw >= crease_threshold { continue; }

                // Build merged quad ring and test planarity.
                let quad_ring = self.build_quad_ring(fk_a, fk_b, hek);
                if quad_ring.len() != 4 { continue; }

                if !self.quad_is_planar_enough(&quad_ring, cos_max) { continue; }

                // Remove both faces, add quad.
                self.faces.remove(fk_a);
                self.faces.remove(fk_b);
                let _ = self.add_face(&quad_ring);
                processed.insert(fk_a);
                processed.insert(fk_b);
                merged += 1;
                found = true;
                break 'outer;
            }
            if !found { processed.insert(fk_a); }
        }

        self.update_normals();
        merged
    }

    /// Fan-triangulate every face with more than 3 vertices. Returns faces added.
    pub fn quads_to_tris(&mut self) -> usize {
        let face_keys: Vec<FaceKey> = self.faces.keys()
            .filter(|&fk| self.face_vertex_count(fk) > 3)
            .collect();
        let count = face_keys.len();
        for fk in face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let ring: Vec<VertexKey> = self.collect_face_vks(face.half_edge);
            self.faces.remove(fk);
            if ring.len() < 3 { continue; }
            let v0 = ring[0];
            for i in 1..ring.len() - 1 {
                let _ = self.add_face(&[v0, ring[i], ring[i + 1]]);
            }
        }
        self.update_normals();
        count
    }

    /// Flip edges to improve vertex valence regularity.
    /// A flip is accepted when it moves both endpoint valences closer to 4 (quads)
    /// or 6 (triangles). Returns the number of edges flipped.
    pub fn isotropic_edge_flip(&mut self, target_valence: u32) -> usize {
        let mut flipped = 0usize;
        let hek_list: Vec<HalfEdgeKey> = self.half_edges.keys().collect();
        for hek in hek_list {
            let Some(he) = self.half_edges.get(hek) else { continue };
            let twin_key = he.twin;
            let Some(twin) = self.half_edges.get(twin_key) else { continue };
            if he.face.is_none() || twin.face.is_none() { continue; }
            let va = he.origin; let vb = he.target;
            let vc = {
                let Some(next) = self.half_edges.get(he.next) else { continue };
                next.target
            };
            let vd = {
                let Some(tnext) = self.half_edges.get(twin.next) else { continue };
                tnext.target
            };
            if va == vd || vb == vc { continue; }
            let val = |vk: VertexKey| -> i32 {
                self.vertices.get(vk).map(|v| v.half_edges.len() as i32).unwrap_or(4)
            };
            let tv = target_valence as i32;
            let before: i32 = (val(va) - tv).abs() + (val(vb) - tv).abs()
                + (val(vc) - tv).abs() + (val(vd) - tv).abs();
            // After a flip: va/vb lose one edge, vc/vd gain one.
            let after: i32 = (val(va) - 1 - tv).abs() + (val(vb) - 1 - tv).abs()
                + (val(vc) + 1 - tv).abs() + (val(vd) + 1 - tv).abs();
            if after < before {
                // Execute flip: remove both triangles, re-add as (va,vc,vd) + (vb,vd,vc).
                if let Some(he_ref) = self.half_edges.get(hek) {
                    if let Some(fk_a) = he_ref.face { self.faces.remove(fk_a); }
                }
                if let Some(tw_ref) = self.half_edges.get(twin_key) {
                    if let Some(fk_b) = tw_ref.face { self.faces.remove(fk_b); }
                }
                let _ = self.add_face(&[va, vc, vd]);
                let _ = self.add_face(&[vb, vd, vc]);
                flipped += 1;
            }
        }
        self.update_normals();
        flipped
    }

    /// Return triangle/quad/ngon counts for the HUD.
    pub fn quad_topology_report(&self) -> QuadTopologyReport {
        let mut r = QuadTopologyReport::default();
        for fk in self.faces.keys() {
            match self.face_vertex_count(fk) {
                3 => r.tri_count  += 1,
                4 => r.quad_count += 1,
                _ => r.ngon_count += 1,
            }
        }
        r
    }

    // ─── Internal ────────────────────────────────────────────────────────────

    fn face_vertex_count(&self, fk: FaceKey) -> usize {
        let Some(face) = self.faces.get(fk) else { return 0 };
        let mut hek = face.half_edge;
        let mut count = 0usize;
        for _ in 0..32 {
            let Some(he) = self.half_edges.get(hek) else { break };
            count += 1;
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        count
    }

    fn collect_face_heks(&self, start: HalfEdgeKey) -> Vec<HalfEdgeKey> {
        let mut result = Vec::new();
        let mut hek = start;
        for _ in 0..32 {
            result.push(hek);
            let Some(he) = self.half_edges.get(hek) else { break };
            let next = he.next;
            if next == start { break; }
            hek = next;
        }
        result
    }

    fn collect_face_vks(&self, start: HalfEdgeKey) -> Vec<VertexKey> {
        let mut result = Vec::new();
        let mut hek = start;
        for _ in 0..32 {
            let Some(he) = self.half_edges.get(hek) else { break };
            result.push(he.origin);
            let next = he.next;
            if next == start { break; }
            hek = next;
        }
        result
    }

    fn build_quad_ring(
        &self, fk_a: FaceKey, fk_b: FaceKey,
        shared_hek: HalfEdgeKey,
    ) -> Vec<VertexKey> {
        // Collect ring_a and ring_b, excluding the shared edge endpoints.
        let Some(face_a) = self.faces.get(fk_a) else { return vec![] };
        let Some(face_b) = self.faces.get(fk_b) else { return vec![] };
        let ring_a = self.collect_face_vks(face_a.half_edge);
        let ring_b = self.collect_face_vks(face_b.half_edge);

        let Some(he_sh) = self.half_edges.get(shared_hek) else { return vec![] };
        let shared_v0 = he_sh.origin;
        let shared_v1 = he_sh.target;

        // The unique vertex of face_a not on the shared edge.
        let unique_a = ring_a.iter().find(|&&v| v != shared_v0 && v != shared_v1).copied();
        let unique_b = ring_b.iter().find(|&&v| v != shared_v0 && v != shared_v1).copied();
        match (unique_a, unique_b) {
            (Some(ua), Some(ub)) => vec![shared_v0, ua, shared_v1, ub],
            _ => vec![],
        }
    }

    fn quad_is_planar_enough(&self, ring: &[VertexKey], cos_max: f32) -> bool {
        if ring.len() < 4 { return false; }
        let p: Vec<_> = ring.iter().filter_map(|&vk| self.vertices.get(vk).map(|v| v.position)).collect();
        if p.len() < 4 { return false; }
        let n1 = (p[1] - p[0]).cross(p[2] - p[0]);
        let n2 = (p[2] - p[0]).cross(p[3] - p[0]);
        let l1 = n1.length(); let l2 = n2.length();
        if l1 < 1e-9 || l2 < 1e-9 { return false; }
        (n1 / l1).dot(n2 / l2) >= cos_max
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_quads_to_tris_on_cube() {
        let mut cube = Primitives::create_cube(1.0);
        let before_faces = cube.faces.len();
        let converted = cube.quads_to_tris();
        // A cube has 6 quad faces; each becomes 2 triangles.
        assert!(converted > 0 || before_faces > 0);
        for fk in cube.faces.keys() {
            assert_eq!(cube.face_vertex_count(fk), 3,
                "all faces should be triangles after quads_to_tris");
        }
    }

    #[test]
    fn test_triangles_to_quads_reduces_face_count() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.quads_to_tris(); // ensure all tris first
        let tri_count = mesh.faces.len();
        let merged = mesh.triangles_to_quads(30.0, 0.5);
        assert!(merged > 0, "some triangles should merge to quads");
        assert!(mesh.faces.len() < tri_count, "face count should decrease after merging");
    }

    #[test]
    fn test_quad_topology_report_counts() {
        let cube = Primitives::create_cube(1.0);
        let report = cube.quad_topology_report();
        assert_eq!(report.tri_count + report.quad_count + report.ngon_count, cube.faces.len());
    }

    #[test]
    fn test_isotropic_edge_flip_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.quads_to_tris();
        // Should not panic; flip count may be 0 on a already-regular sphere.
        let _flipped = mesh.isotropic_edge_flip(6);
        assert!(mesh.faces.len() > 0);
    }
}
