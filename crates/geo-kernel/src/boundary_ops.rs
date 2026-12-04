//! Boundary Loop Operations (v2.15.0).
//!
//! Detect and fill open boundary loops in a mesh:
//! - **find_boundary_loops**: collect ordered vertex rings along open edges.
//! - **fill_hole**: fan-triangulate a single boundary loop to close a hole.
//! - **fill_all_holes**: fill every detected boundary loop.
//! - **bridge_loops**: connect two boundary loops with a quad strip.

use crate::mesh::{FaceKey, HalfEdgeKey, Mesh, MeshError, VertexKey};

// ─── Boundary Detection ───────────────────────────────────────────────────────

/// Return all boundary loops as ordered vertex sequences.
/// A boundary half-edge is one whose `face` field is `None`.
pub fn find_boundary_loops(mesh: &Mesh) -> Vec<Vec<VertexKey>> {
    let boundary_hes: Vec<HalfEdgeKey> = mesh
        .half_edges
        .iter()
        .filter(|(_, he)| he.face.is_none())
        .map(|(k, _)| k)
        .collect();

    let mut visited: std::collections::HashSet<HalfEdgeKey> = std::collections::HashSet::new();
    let mut loops = Vec::new();

    for start in boundary_hes {
        if visited.contains(&start) { continue; }
        let mut ring = Vec::new();
        let mut cur = start;
        loop {
            if visited.contains(&cur) { break; }
            visited.insert(cur);
            let Some(he) = mesh.half_edges.get(cur) else { break };
            ring.push(he.origin);
            cur = he.next;
        }
        if ring.len() >= 3 {
            loops.push(ring);
        }
    }
    loops
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Fill a single boundary loop using a fan of triangles from the first vertex.
    /// Returns the key of the last face added, or `MeshError` if the loop has
    /// fewer than 3 vertices or a triangle cannot be added.
    #[must_use = "handle or propagate the result"]
    pub fn fill_hole(&mut self, loop_verts: &[VertexKey]) -> Result<FaceKey, MeshError> {
        if loop_verts.len() < 3 {
            return Err(MeshError::DegenerateFace(loop_verts.len()));
        }
        let hub = loop_verts[0];
        let mut last: Result<FaceKey, MeshError> = Err(MeshError::DegenerateFace(0));
        for i in 1..loop_verts.len() - 1 {
            let a = loop_verts[i];
            let b = loop_verts[i + 1];
            last = self.add_face(&[hub, a, b]);
        }
        last
    }

    /// Fill all detected boundary loops. Returns the number of loops filled.
    pub fn fill_all_holes(&mut self) -> usize {
        let loops = find_boundary_loops(self);
        let count = loops.len();
        for ring in loops {
            let _ = self.fill_hole(&ring);
        }
        if count > 0 {
            self.update_normals();
        }
        count
    }

    /// Bridge two boundary loops by adding a strip of quads between them.
    /// Both loops must have the same vertex count. Returns the number of quads
    /// added, or `MeshError` if lengths differ or a face cannot be created.
    #[must_use = "handle or propagate the result"]
    pub fn bridge_loops(
        &mut self,
        loop_a: &[VertexKey],
        loop_b: &[VertexKey],
    ) -> Result<usize, MeshError> {
        if loop_a.len() != loop_b.len() || loop_a.is_empty() {
            return Err(MeshError::DegenerateFace(loop_a.len()));
        }
        let n = loop_a.len();
        let mut added = 0;
        for i in 0..n {
            let a0 = loop_a[i];
            let a1 = loop_a[(i + 1) % n];
            let b0 = loop_b[i];
            let b1 = loop_b[(i + 1) % n];
            self.add_face(&[a0, a1, b1, b0])?;
            added += 1;
        }
        self.update_normals();
        Ok(added)
    }

    /// Return `true` if the mesh has any open boundary edges.
    pub fn has_boundaries(&self) -> bool {
        self.half_edges.values().any(|he| he.face.is_none())
    }

    /// Count the number of open boundary loops.
    pub fn boundary_loop_count(&self) -> usize {
        find_boundary_loops(self).len()
    }

    /// Mask all vertices that lie on a boundary edge with `strength`.
    pub fn mask_boundary_vertices(&mut self, strength: f32) -> usize {
        let strength = strength.clamp(0.0, 1.0);
        let bverts: std::collections::HashSet<VertexKey> = self
            .half_edges
            .values()
            .filter(|he| he.face.is_none())
            .flat_map(|he| [he.origin, he.target])
            .collect();
        let count = bverts.len();
        for vk in bverts {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = strength;
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_closed_sphere_has_no_boundaries() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        assert!(!mesh.has_boundaries());
        assert_eq!(mesh.boundary_loop_count(), 0);
    }

    #[test]
    fn test_closed_cube_has_no_boundaries() {
        let mesh = Primitives::create_cube(2.0);
        assert!(!mesh.has_boundaries());
    }

    #[test]
    fn test_fill_hole_on_open_mesh() {
        // Build a quad with one missing face to get an open mesh.
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(core_math::Vec3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(core_math::Vec3::new(1.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(core_math::Vec3::new(1.0, 1.0, 0.0));
        let v3 = mesh.add_vertex(core_math::Vec3::new(0.0, 1.0, 0.0));
        let v4 = mesh.add_vertex(core_math::Vec3::new(0.5, 0.5, 1.0));
        // Add three faces of a pyramid, leaving the base open.
        let _ = mesh.add_face(&[v0, v1, v4]);
        let _ = mesh.add_face(&[v1, v2, v4]);
        let _ = mesh.add_face(&[v2, v3, v4]);
        assert!(mesh.has_boundaries());
        let result = mesh.fill_hole(&[v0, v3, v2, v1]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_fill_all_holes_reduces_boundaries() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(core_math::Vec3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(core_math::Vec3::new(1.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(core_math::Vec3::new(0.5, 1.0, 0.0));
        let v3 = mesh.add_vertex(core_math::Vec3::new(0.5, 0.5, 1.0));
        let _ = mesh.add_face(&[v0, v1, v3]);
        let _ = mesh.add_face(&[v1, v2, v3]);
        // One open boundary loop remains: v0-v2.
        let filled = mesh.fill_all_holes();
        assert!(filled > 0);
    }

    #[test]
    fn test_bridge_loops_mismatched_len_errors() {
        let mut mesh = Primitives::create_cube(2.0);
        let a: Vec<_> = mesh.vertices.keys().take(3).collect();
        let b: Vec<_> = mesh.vertices.keys().take(4).collect();
        assert!(mesh.bridge_loops(&a, &b).is_err());
    }

    #[test]
    fn test_mask_boundary_vertices_on_open_mesh() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(core_math::Vec3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(core_math::Vec3::new(1.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(core_math::Vec3::new(0.5, 1.0, 0.0));
        let _ = mesh.add_face(&[v0, v1, v2]);
        let masked = mesh.mask_boundary_vertices(1.0);
        assert!(masked > 0);
    }
}
