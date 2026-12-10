//! Mesh Symmetrize (v2.7.0).
//!
//! Copies the sculpted shape from one side of a mirror axis to the other,
//! snapping each negative-side vertex to its nearest positive-side counterpart
//! mirrored back across the axis. Useful after asymmetric sculpting.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::stroke::Axis3D;

/// Returns the signed coordinate of `v` along `axis`.
fn coord(v: Vec3, axis: Axis3D) -> f32 {
    match axis {
        Axis3D::X => v.x,
        Axis3D::Y => v.y,
        Axis3D::Z => v.z,
    }
}

/// Returns `v` mirrored across the plane perpendicular to `axis` through origin.
fn mirror(v: Vec3, axis: Axis3D) -> Vec3 {
    match axis {
        Axis3D::X => Vec3::new(-v.x, v.y, v.z),
        Axis3D::Y => Vec3::new(v.x, -v.y, v.z),
        Axis3D::Z => Vec3::new(v.x, v.y, -v.z),
    }
}

impl Mesh {
    /// Symmetrizes vertex positions: copies the positive side (coord ≥ 0) to the
    /// negative side by nearest-neighbour matching. Each negative-side vertex is
    /// snapped to the mirror of the nearest positive-side vertex.
    ///
    /// Also copies vertex colours from the matching positive-side vertex.
    pub fn sculpt_symmetrize(&mut self, axis: Axis3D) {
        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();

        // Build the positive-side vertex list (position, key) for nearest lookup.
        let positive: Vec<(VertexKey, Vec3)> = vkeys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                if coord(v.position, axis) >= 0.0 {
                    Some((vk, v.position))
                } else {
                    None
                }
            })
            .collect();

        if positive.is_empty() {
            return;
        }

        let topo_map = self.build_topological_symmetry_map(axis);
        let mut updates: Vec<(VertexKey, Vec3, [f32; 4])> = Vec::new();

        for &vk in &vkeys {
            let Some(v) = self.vertices.get(vk) else { continue };
            if coord(v.position, axis) >= 0.0 {
                continue; // positive side — keep as-is
            }
            let src_pair = topo_map
                .get(&vk)
                .and_then(|&pos_vk| self.vertices.get(pos_vk).map(|pv| (pos_vk, pv.position)))
                .or_else(|| {
                    let mirrored_pos = mirror(v.position, axis);
                    positive
                        .iter()
                        .min_by(|(_, a), (_, b)| {
                            let da = (*a - mirrored_pos).length_squared();
                            let db = (*b - mirrored_pos).length_squared();
                            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .copied()
                });
            if let Some((src_vk, src_pos)) = src_pair {
                let new_pos = mirror(src_pos, axis);
                let src_color = self.vertices.get(src_vk).map(|v| v.color).unwrap_or([1.0; 4]);
                updates.push((vk, new_pos, src_color));
            }
        }

        for (vk, pos, color) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
                v.color = color;
            }
        }

        self.update_normals();
    }

    /// Flips all vertices across the mirror plane (negates the axis coordinate).
    /// Used to view the mesh from the opposite side before Symmetrize.
    pub fn flip_axis(&mut self, axis: Axis3D) {
        for v in self.vertices.values_mut() {
            v.position = mirror(v.position, axis);
        }
        self.update_normals();
    }

    /// `O(V)` topological half-edge mirror traversal across `axis`:
    /// seeds from centerline vertices and spatial mirror pairs, then propagates
    /// across half-edge adjacency by matching mirrored neighbor directions.
    #[must_use]
    pub fn build_topological_symmetry_map(
        &self,
        axis: Axis3D,
    ) -> std::collections::HashMap<VertexKey, VertexKey> {
        use std::collections::{HashMap, VecDeque};

        let mut map: HashMap<VertexKey, VertexKey> = self.build_mirror_vertex_map(axis, 1e-3);
        let mut queue: VecDeque<(VertexKey, VertexKey)> = VecDeque::new();
        for (&vk, &mk) in &map {
            if coord(self.vertices[vk].position, axis) < 0.0 {
                queue.push_back((vk, mk));
            }
        }

        while let Some((neg_vk, pos_vk)) = queue.pop_front() {
            let neg_nbrs = self.vertex_neighbors(neg_vk);
            let pos_nbrs = self.vertex_neighbors(pos_vk);
            if neg_nbrs.len() != pos_nbrs.len() {
                continue;
            }
            for &nv in &neg_nbrs {
                if map.contains_key(&nv) {
                    continue;
                }
                let nv_mir = mirror(self.vertices[nv].position, axis);
                if let Some(&best_pv) = pos_nbrs.iter().min_by(|&&a, &&b| {
                    let da = (self.vertices[a].position - nv_mir).length_squared();
                    let db = (self.vertices[b].position - nv_mir).length_squared();
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                }) {
                    map.insert(nv, best_pv);
                    map.insert(best_pv, nv);
                    if coord(self.vertices[nv].position, axis) < 0.0 {
                        queue.push_back((nv, best_pv));
                    }
                }
            }
        }
        map
    }

    /// Builds an `O(V)` spatial-hashed mirror lookup mapping each vertex to its
    /// symmetric counterpart across `axis` within `tolerance`.
    #[must_use]
    pub fn build_mirror_vertex_map(
        &self,
        axis: Axis3D,
        tolerance: f32,
    ) -> std::collections::HashMap<VertexKey, VertexKey> {
        let tol = tolerance.max(1e-5);
        let inv_cell = 1.0 / (tol * 2.0);
        let quantize = |p: Vec3| -> (i32, i32, i32) {
            (
                (p.x * inv_cell).round() as i32,
                (p.y * inv_cell).round() as i32,
                (p.z * inv_cell).round() as i32,
            )
        };

        let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<(VertexKey, Vec3)>> =
            std::collections::HashMap::with_capacity(self.vertices.len());
        for (vk, v) in &self.vertices {
            grid.entry(quantize(v.position))
                .or_default()
                .push((vk, v.position));
        }

        let tol_sq = tol * tol;
        let mut map = std::collections::HashMap::with_capacity(self.vertices.len());
        for (vk, v) in &self.vertices {
            let mp = mirror(v.position, axis);
            let cell = quantize(mp);
            let mut best: Option<(VertexKey, f32)> = None;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let key = (cell.0 + dx, cell.1 + dy, cell.2 + dz);
                        let Some(bucket) = grid.get(&key) else {
                            continue;
                        };
                        for &(cand_vk, cand_pos) in bucket {
                            let d2 = (cand_pos - mp).length_squared();
                            if d2 <= tol_sq && best.is_none_or(|(_, bd)| d2 < bd) {
                                best = Some((cand_vk, d2));
                            }
                        }
                    }
                }
            }
            if let Some((partner, _)) = best {
                map.insert(vk, partner);
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_symmetrize_x_produces_symmetric_mesh() {
        let mut mesh = Primitives::create_cube(2.0);
        // Disturb a positive-side vertex
        let pos_vk = mesh
            .vertices
            .iter()
            .find(|(_, v)| v.position.x > 0.5)
            .map(|(k, _)| k);
        if let Some(vk) = pos_vk {
            mesh.vertices.get_mut(vk).unwrap().position.y += 0.5;
        }
        mesh.sculpt_symmetrize(Axis3D::X);

        // After symmetrize, for every negative-x vertex there should be a matching
        // positive-x vertex whose mirrored position is close.
        let neg_verts: Vec<Vec3> = mesh
            .vertices
            .values()
            .filter(|v| v.position.x < -0.1)
            .map(|v| v.position)
            .collect();
        let pos_verts: Vec<Vec3> = mesh
            .vertices
            .values()
            .filter(|v| v.position.x > 0.1)
            .map(|v| v.position)
            .collect();

        for neg in &neg_verts {
            let mirrored = Vec3::new(-neg.x, neg.y, neg.z);
            let nearest = pos_verts
                .iter()
                .map(|p| (*p - mirrored).length())
                .fold(f32::MAX, f32::min);
            assert!(nearest < 0.1, "neg vertex {:?} has no positive mirror", neg);
        }
    }

    #[test]
    fn test_flip_axis_negates_coordinate() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig_positions: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.flip_axis(Axis3D::Y);
        for (v, orig) in mesh.vertices.values().zip(orig_positions.iter()) {
            assert!((v.position.y + orig.y).abs() < 1e-5);
        }
    }
}
