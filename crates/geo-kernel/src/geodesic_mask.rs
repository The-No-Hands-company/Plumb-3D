//! Geodesic Distance Masking (v2.11.0).
//!
//! Dijkstra shortest-path geodesic distance on the mesh graph (edge lengths as
//! weights). Used to create smooth gradient masks radiating from a seed vertex,
//! or to select topological shells at a given ring depth.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::mesh::{Mesh, VertexKey};

// ─── Priority queue entry ─────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
struct State {
    dist: f32,
    key: VertexKey,
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Min-heap via inverted comparison.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.dist.partial_cmp(&self.dist).unwrap_or(Ordering::Equal)
    }
}

// ─── Dijkstra ────────────────────────────────────────────────────────────────

/// Compute geodesic distances from `source` to all reachable vertices.
/// Returns a `Vec` of `(VertexKey, distance)` for every vertex reached within
/// `max_dist`, sorted by distance ascending.
pub fn geodesic_distances(
    mesh: &Mesh,
    source: VertexKey,
    max_dist: f32,
) -> Vec<(VertexKey, f32)> {
    use slotmap::SecondaryMap;
    let mut dist: SecondaryMap<VertexKey, f32> = SecondaryMap::new();
    let mut heap: BinaryHeap<State> = BinaryHeap::new();

    dist.insert(source, 0.0);
    heap.push(State { dist: 0.0, key: source });

    while let Some(State { dist: d, key: u }) = heap.pop() {
        if d > max_dist { continue; }
        if dist.get(u).map(|&best| d > best).unwrap_or(false) {
            continue;
        }
        let Some(v_u) = mesh.vertices.get(u) else { continue };
        for &hek in &v_u.half_edges {
            let Some(he) = mesh.half_edges.get(hek) else { continue };
            let nb_key = he.target;
            let Some(v_nb) = mesh.vertices.get(nb_key) else { continue };
            let edge_len = (v_nb.position - v_u.position).length();
            let new_d = d + edge_len;
            if new_d <= max_dist {
                let best = dist.get(nb_key).copied().unwrap_or(f32::MAX);
                if new_d < best {
                    dist.insert(nb_key, new_d);
                    heap.push(State { dist: new_d, key: nb_key });
                }
            }
        }
    }

    let mut result: Vec<(VertexKey, f32)> = dist.into_iter().collect();
    result.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
    result
}

impl Mesh {
    /// Fill `sculpt_mask` with a smooth gradient from 1.0 at `source` to 0.0
    /// at `max_dist`. Vertices outside `max_dist` are set to 0.0.
    pub fn mask_by_geodesic_distance(&mut self, source: VertexKey, max_dist: f32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);

        // Reset all masks first.
        for v in self.vertices.values_mut() {
            v.sculpt_mask = 0.0;
        }

        let dists = geodesic_distances(self, source, max_dist);
        for (vk, d) in dists {
            let t = 1.0 - (d / max_dist).clamp(0.0, 1.0);
            let smooth_t = t * t * (3.0 - 2.0 * t);
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = smooth_t * strength;
            }
        }
    }

    /// Set `sculpt_mask = 1.0` on the topological ring at exactly `ring` hops
    /// from `source` (BFS ring selection). All other vertices get mask 0.0.
    pub fn mask_geodesic_ring(&mut self, source: VertexKey, ring: u32) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = 0.0;
        }

        // BFS to find ring-distance vertices.
        let mut visited: Vec<VertexKey> = vec![source];
        let mut frontier: Vec<VertexKey> = vec![source];

        for _ in 0..ring {
            let mut next_frontier: Vec<VertexKey> = Vec::new();
            for &vk in &frontier {
                let Some(v) = self.vertices.get(vk) else { continue };
                for &hek in &v.half_edges {
                    let Some(he) = self.half_edges.get(hek) else { continue };
                    let nb = he.target;
                    if !visited.contains(&nb) {
                        visited.push(nb);
                        next_frontier.push(nb);
                    }
                }
            }
            frontier = next_frontier;
        }

        for vk in frontier {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = 1.0;
            }
        }
    }

    /// Find the vertex closest (by Euclidean distance) to `world_pos`.
    /// Used to pick a geodesic seed from a mouse click.
    #[must_use]
    pub fn nearest_vertex(&self, world_pos: core_math::Vec3) -> Option<VertexKey> {
        self.vertices
            .iter()
            .min_by(|(_, a), (_, b)| {
                let da = (a.position - world_pos).length_squared();
                let db = (b.position - world_pos).length_squared();
                da.partial_cmp(&db).unwrap_or(Ordering::Equal)
            })
            .map(|(k, _)| k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_geodesic_distances_source_is_zero() {
        let mesh = Primitives::create_cube(2.0);
        let src = mesh.vertices.keys().next().unwrap();
        let dists = geodesic_distances(&mesh, src, 100.0);
        let src_dist = dists.iter().find(|(k, _)| *k == src).map(|(_, d)| *d);
        assert_eq!(src_dist, Some(0.0));
    }

    #[test]
    fn test_geodesic_distances_all_non_negative() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let src = mesh.vertices.keys().next().unwrap();
        for (_, d) in geodesic_distances(&mesh, src, 10.0) {
            assert!(d >= 0.0);
        }
    }

    #[test]
    fn test_mask_by_geodesic_sets_source_to_one() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let src = mesh.vertices.keys().next().unwrap();
        mesh.mask_by_geodesic_distance(src, 10.0, 1.0);
        let src_mask = mesh.vertices[src].sculpt_mask;
        assert!((src_mask - 1.0).abs() < 0.01, "source mask should be ~1.0, got {}", src_mask);
    }

    #[test]
    fn test_mask_geodesic_ring_binarises() {
        let mut mesh = Primitives::create_cube(2.0);
        let src = mesh.vertices.keys().next().unwrap();
        mesh.mask_geodesic_ring(src, 1);
        for v in mesh.vertices.values() {
            assert!(v.sculpt_mask == 0.0 || v.sculpt_mask == 1.0);
        }
    }

    #[test]
    fn test_nearest_vertex_returns_closest() {
        let mesh = Primitives::create_cube(2.0);
        let first_vk = mesh.vertices.keys().next().unwrap();
        let pos = mesh.vertices[first_vk].position;
        let found = mesh.nearest_vertex(pos).unwrap();
        assert_eq!(found, first_vk);
    }
}
