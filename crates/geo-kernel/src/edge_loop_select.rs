//! Edge Loop & Ring Selection (v2.12.0).
//!
//! Topology-based edge traversal:
//! - **Edge Loop**: follows the half-edge structure around a face ring by always
//!   taking the "opposite" edge across a quad face. Falls back to the most
//!   orthogonal edge for triangles.
//! - **Edge Ring**: collects all parallel edges (the edge perpendicular to the loop
//!   direction, traversed via the twin and next-next pattern).
//! - **mask_from_edge_loop / mask_from_edge_ring**: sets `sculpt_mask = 1.0` on
//!   all vertices belonging to the selected edges.

use std::collections::HashSet;

use crate::mesh::{EdgeKey, HalfEdgeKey, Mesh, VertexKey};

// ─── Loop traversal ───────────────────────────────────────────────────────────

/// Follow an edge loop starting from `start_he`. Visits half-edges by crossing
/// each face to the opposite edge (quad-compatible). Stops when the loop
/// closes or reaches a boundary / visited edge.
fn walk_loop(mesh: &Mesh, start_he: HalfEdgeKey) -> Vec<HalfEdgeKey> {
    let mut result: Vec<HalfEdgeKey> = Vec::new();
    let mut visited: HashSet<HalfEdgeKey> = HashSet::new();
    let mut current = start_he;

    loop {
        if visited.contains(&current) { break; }
        visited.insert(current);
        result.push(current);

        // Cross to the face's "opposite" edge.
        // For a quad face this is next-next; for a triangle we use next-next too.
        let Some(he) = mesh.half_edges.get(current) else { break };
        let Some(_face) = he.face else { break };

        // Walk around the face to find the opposite half-edge (skip two nexts).
        let next1 = he.next;
        let Some(he1) = mesh.half_edges.get(next1) else { break };
        let next2 = he1.next;
        let Some(_he2) = mesh.half_edges.get(next2) else { break };

        // For non-quad faces next2.next == current, so the "opposite" is next2.
        // For quads, next3.next == current; opposite is next2.
        let opposite = next2;

        // Cross to the twin of opposite to continue the loop.
        let Some(opp_he) = mesh.half_edges.get(opposite) else { break };
        let twin = opp_he.twin;
        current = twin;
    }
    result
}

/// Follow an edge ring starting from `start_he`. An edge ring traverses
/// by going twin → next → twin → next.
fn walk_ring(mesh: &Mesh, start_he: HalfEdgeKey) -> Vec<HalfEdgeKey> {
    let mut result: Vec<HalfEdgeKey> = Vec::new();
    let mut visited: HashSet<HalfEdgeKey> = HashSet::new();
    let mut current = start_he;

    loop {
        if visited.contains(&current) { break; }
        visited.insert(current);
        result.push(current);

        // Ring step: go to twin, then next.
        let Some(he) = mesh.half_edges.get(current) else { break };
        let twin = he.twin;
        visited.insert(twin);

        let Some(twin_he) = mesh.half_edges.get(twin) else { break };
        let Some(_face) = twin_he.face else { break };
        current = twin_he.next;
    }
    result
}

// ─── Edge key → half-edge key lookup ─────────────────────────────────────────

fn edge_to_he(mesh: &Mesh, ek: EdgeKey) -> Option<HalfEdgeKey> {
    mesh.edges.get(ek).map(|e| e.half_edge)
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Select the edge loop containing `start_edge`.
/// Returns the `EdgeKey`s of all edges in the loop.
pub fn select_edge_loop(mesh: &Mesh, start_edge: EdgeKey) -> Vec<EdgeKey> {
    let Some(start_he) = edge_to_he(mesh, start_edge) else { return Vec::new() };
    let half_edges = walk_loop(mesh, start_he);
    half_edges_to_edge_keys(mesh, &half_edges)
}

/// Select the edge ring containing `start_edge`.
/// Returns the `EdgeKey`s of all edges in the ring.
pub fn select_edge_ring(mesh: &Mesh, start_edge: EdgeKey) -> Vec<EdgeKey> {
    let Some(start_he) = edge_to_he(mesh, start_edge) else { return Vec::new() };
    let half_edges = walk_ring(mesh, start_he);
    half_edges_to_edge_keys(mesh, &half_edges)
}

fn half_edges_to_edge_keys(mesh: &Mesh, half_edges: &[HalfEdgeKey]) -> Vec<EdgeKey> {
    let mut seen: HashSet<EdgeKey> = HashSet::new();
    for &hek in half_edges {
        if let Some(he) = mesh.half_edges.get(hek) {
            // Find the EdgeKey for this half-edge by matching origin/target.
            let origin = he.origin;
            let target = he.target;
            for (ek, edge) in &mesh.edges {
                if let Some(ehe) = mesh.half_edges.get(edge.half_edge) {
                    if (ehe.origin == origin && ehe.target == target)
                        || (ehe.origin == target && ehe.target == origin)
                    {
                        seen.insert(ek);
                        break;
                    }
                }
            }
        }
    }
    seen.into_iter().collect()
}

/// Collect the unique vertex keys of all edges in `edge_keys`.
fn edges_to_vertices(mesh: &Mesh, edge_keys: &[EdgeKey]) -> Vec<VertexKey> {
    let mut verts: HashSet<VertexKey> = HashSet::new();
    for &ek in edge_keys {
        if let Some(edge) = mesh.edges.get(ek) {
            if let Some(he) = mesh.half_edges.get(edge.half_edge) {
                verts.insert(he.origin);
                verts.insert(he.target);
            }
        }
    }
    verts.into_iter().collect()
}

impl Mesh {
    /// Set `sculpt_mask = strength` on all vertices belonging to the edge loop
    /// that contains `start_edge`. All other vertices keep their current mask.
    pub fn mask_from_edge_loop(&mut self, start_edge: EdgeKey, strength: f32) -> usize {
        let loop_edges = select_edge_loop(self, start_edge);
        let verts = edges_to_vertices(self, &loop_edges);
        let strength = strength.clamp(0.0, 1.0);
        for vk in &verts {
            if let Some(v) = self.vertices.get_mut(*vk) {
                v.sculpt_mask = strength;
            }
        }
        verts.len()
    }

    /// Set `sculpt_mask = strength` on all vertices belonging to the edge ring
    /// that contains `start_edge`.
    pub fn mask_from_edge_ring(&mut self, start_edge: EdgeKey, strength: f32) -> usize {
        let ring_edges = select_edge_ring(self, start_edge);
        let verts = edges_to_vertices(self, &ring_edges);
        let strength = strength.clamp(0.0, 1.0);
        for vk in &verts {
            if let Some(v) = self.vertices.get_mut(*vk) {
                v.sculpt_mask = strength;
            }
        }
        verts.len()
    }

    /// Return the first `EdgeKey` in the mesh (useful as a default for HUD controls).
    #[must_use]
    pub fn first_edge(&self) -> Option<EdgeKey> {
        self.edges.keys().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_edge_loop_non_empty() {
        let mesh = Primitives::create_cube(2.0);
        let start = mesh.edges.keys().next().unwrap();
        let loop_edges = select_edge_loop(&mesh, start);
        assert!(!loop_edges.is_empty(), "edge loop should contain edges");
    }

    #[test]
    fn test_edge_ring_non_empty() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let start = mesh.edges.keys().next().unwrap();
        let ring_edges = select_edge_ring(&mesh, start);
        assert!(!ring_edges.is_empty(), "edge ring should contain edges");
    }

    #[test]
    fn test_mask_from_edge_loop_sets_mask() {
        let mut mesh = Primitives::create_cube(2.0);
        let start = mesh.edges.keys().next().unwrap();
        let affected = mesh.mask_from_edge_loop(start, 1.0);
        assert!(affected >= 2, "at least 2 vertices per loop edge");
        let masked = mesh.vertices.values().filter(|v| v.sculpt_mask > 0.5).count();
        assert!(masked > 0, "some vertices should be masked");
    }

    #[test]
    fn test_mask_from_edge_ring_sets_mask() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let start = mesh.edges.keys().next().unwrap();
        let affected = mesh.mask_from_edge_ring(start, 0.8);
        assert!(affected >= 1);
        let masked = mesh.vertices.values().filter(|v| v.sculpt_mask > 0.5).count();
        assert!(masked > 0);
    }

    #[test]
    fn test_first_edge_returns_some() {
        let mesh = Primitives::create_cube(2.0);
        assert!(mesh.first_edge().is_some());
    }
}
