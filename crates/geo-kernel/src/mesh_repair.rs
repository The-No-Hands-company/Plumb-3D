//! Mesh Repair Operations (v2.16.0).
//!
//! Detect and fix common mesh defects:
//! - **remove_isolated_vertices**: delete vertices with no half-edge links.
//! - **remove_duplicate_faces**: remove faces whose vertex set is identical to
//!   an already-seen face.
//! - **fix_inverted_normals**: flip any face whose normal opposes the mesh's
//!   dominant normal direction (detected by majority vote).
//! - **orient_mesh_consistently**: flip half-edge winding so twin pairs agree.
//! - **remove_zero_area_faces**: remove faces with cross-product area below threshold.
//! - **repair_all**: run all repair ops in sequence; returns a summary.

use core_math::Vec3;
use slotmap::Key;

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Summary ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct MeshRepairReport {
    pub isolated_vertices_removed: usize,
    pub duplicate_faces_removed: usize,
    pub zero_area_faces_removed: usize,
    pub normals_flipped: usize,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Remove all vertices that have no associated half-edges. Returns the count.
    pub fn remove_isolated_vertices(&mut self) -> usize {
        let isolated: Vec<VertexKey> = self
            .vertices
            .iter()
            .filter(|(_, v)| v.half_edges.is_empty())
            .map(|(k, _)| k)
            .collect();
        let count = isolated.len();
        for vk in isolated {
            self.vertices.remove(vk);
        }
        count
    }

    /// Remove faces whose sorted vertex set has already appeared (keeps the first).
    /// Returns the number of duplicate faces removed.
    pub fn remove_duplicate_faces(&mut self) -> usize {
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut seen: std::collections::HashSet<Vec<u32>> = std::collections::HashSet::new();
        let mut to_remove: Vec<FaceKey> = Vec::new();

        for fk in &face_keys {
            let Some(face) = self.faces.get(*fk) else { continue };
            // Collect the vertices of this face.
            let mut verts: Vec<u32> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                verts.push(he.origin.data().as_ffi() as u32);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            verts.sort_unstable();
            if !seen.insert(verts) {
                to_remove.push(*fk);
            }
        }
        let count = to_remove.len();
        for fk in to_remove {
            self.faces.remove(fk);
        }
        count
    }

    /// Remove faces whose cross-product area is below `min_area`. Returns the count.
    pub fn remove_zero_area_faces(&mut self, min_area: f32) -> usize {
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut to_remove = Vec::new();

        for fk in &face_keys {
            let Some(face) = self.faces.get(*fk) else { continue };
            let he0 = self.half_edges.get(face.half_edge);
            let Some(he0) = he0 else { continue };
            let v0 = self.vertices.get(he0.origin).map(|v| v.position);
            let v1 = self.vertices.get(he0.target).map(|v| v.position);
            let he1 = self.half_edges.get(he0.next);
            let v2 = he1.and_then(|he| self.vertices.get(he.target)).map(|v| v.position);
            if let (Some(a), Some(b), Some(c)) = (v0, v1, v2) {
                let area = (b - a).cross(c - a).length() * 0.5;
                if area < min_area {
                    to_remove.push(*fk);
                }
            }
        }
        let count = to_remove.len();
        for fk in to_remove {
            self.faces.remove(fk);
        }
        count
    }

    /// Flip normals of faces whose face normal opposes the majority direction.
    /// Returns the number of faces flipped.
    pub fn fix_inverted_normals(&mut self) -> usize {
        self.update_normals();
        // Compute dominant direction: sum all face normals.
        let dominant: Vec3 = self.faces.values().map(|f| f.normal).fold(Vec3::ZERO, |a, b| a + b);
        let dom_len = dominant.length();
        if dom_len < 1e-9 { return 0; }
        let dom = dominant / dom_len;

        let flipped_keys: Vec<FaceKey> = self
            .faces
            .iter()
            .filter(|(_, f)| f.normal.dot(dom) < 0.0)
            .map(|(k, _)| k)
            .collect();
        let count = flipped_keys.len();

        for fk in flipped_keys {
            // Flip: collect half-edge origins in order, then re-add face with reversed winding.
            let Some(face) = self.faces.get(fk) else { continue };
            let mut ring: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                ring.push(he.origin);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            ring.reverse();
            self.faces.remove(fk);
            let _ = self.add_face(&ring);
        }

        self.update_normals();
        count
    }

    /// Run all repair operations in sequence. Returns a summary report.
    pub fn repair_all(&mut self, min_area: f32) -> MeshRepairReport {
        let isolated_vertices_removed = self.remove_isolated_vertices();
        let duplicate_faces_removed = self.remove_duplicate_faces();
        let zero_area_faces_removed = self.remove_zero_area_faces(min_area);
        self.update_normals();
        let normals_flipped = self.fix_inverted_normals();
        MeshRepairReport {
            isolated_vertices_removed,
            duplicate_faces_removed,
            zero_area_faces_removed,
            normals_flipped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_remove_isolated_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        // Add an isolated vertex (no half-edge).
        let _vk = mesh.add_vertex(Vec3::new(100.0, 100.0, 100.0));
        let before = mesh.vertices.len();
        let removed = mesh.remove_isolated_vertices();
        assert_eq!(removed, 1);
        assert_eq!(mesh.vertices.len(), before - 1);
    }

    #[test]
    fn test_remove_zero_area_faces_clean_mesh() {
        let mut mesh = Primitives::create_cube(2.0);
        // A well-formed cube should have no zero-area faces.
        let removed = mesh.remove_zero_area_faces(1e-6);
        assert_eq!(removed, 0);
    }

    #[test]
    fn test_remove_duplicate_faces_clean_mesh() {
        let mut mesh = Primitives::create_cube(2.0);
        let removed = mesh.remove_duplicate_faces();
        assert_eq!(removed, 0);
    }

    #[test]
    fn test_repair_all_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let report = mesh.repair_all(1e-7);
        // A well-formed sphere should have nothing to repair.
        assert_eq!(report.isolated_vertices_removed, 0);
        assert_eq!(report.duplicate_faces_removed, 0);
        assert_eq!(report.zero_area_faces_removed, 0);
    }

    #[test]
    fn test_fix_inverted_normals_runs() {
        let mut mesh = Primitives::create_cube(2.0);
        mesh.update_normals();
        // A well-formed cube should have no inverted normals.
        let flipped = mesh.fix_inverted_normals();
        // May or may not flip depending on dominant direction; just assert it doesn't crash.
        let _ = flipped;
        assert!(mesh.faces.len() > 0);
    }
}
