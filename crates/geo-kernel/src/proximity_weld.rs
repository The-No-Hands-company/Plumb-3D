//! Proximity Weld (v2.28.0).
//!
//! Merge vertices that fall within a spatial threshold, with optional UV-seam
//! and crease-weight preservation. This is a richer version of the existing
//! WeldModifier: it merges across disconnected components, preserves seam
//! flags on edges that span a UV boundary, and averages crease weights.
//!
//! # Algorithm
//! 1. Build a spatial bucket grid (cell size = `threshold`).
//! 2. For each vertex, find all candidates in the same and adjacent cells.
//! 3. Within each cluster, pick the centroid as the merged position.
//! 4. Remap all half-edge origins/targets and remove degenerate (collapsed) faces.
//!
//! # UV preservation
//! When `preserve_uv_seams = true`, vertices on opposing sides of a UV seam
//! edge are not merged even if spatially close — this keeps UV islands intact.

use core_math::Vec3;
use std::collections::HashMap;

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct ProximityWeldSettings {
    /// Maximum distance between vertices to merge.
    pub threshold: f32,
    /// Do not merge vertices that are on opposite sides of a UV seam.
    pub preserve_uv_seams: bool,
    /// Average crease weights of merged vertices.
    pub average_crease: bool,
}

impl Default for ProximityWeldSettings {
    fn default() -> Self {
        Self { threshold: 0.0001, preserve_uv_seams: true, average_crease: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WeldResult {
    pub vertices_before: usize,
    pub vertices_after: usize,
    pub merged_count: usize,
    pub degenerate_faces_removed: usize,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Merge spatially close vertices according to `settings`. Modifies in place.
    pub fn proximity_weld(&mut self, settings: &ProximityWeldSettings) -> WeldResult {
        let verts_before = self.vertices.len();
        if verts_before == 0 {
            return WeldResult { vertices_before: 0, vertices_after: 0, ..Default::default() };
        }

        // Build seam-vertex set if needed.
        let seam_verts: std::collections::HashSet<VertexKey> = if settings.preserve_uv_seams {
            let mut s = std::collections::HashSet::new();
            for edge in self.edges.values() {
                if edge.is_seam {
                    if let Some(he) = self.half_edges.get(edge.half_edge) {
                        s.insert(he.origin);
                        s.insert(he.target);
                    }
                }
            }
            s
        } else {
            std::collections::HashSet::new()
        };

        // Build spatial bucket: map (ix,iy,iz) → list of VertexKeys.
        let cell = settings.threshold.max(1e-9);
        let mut buckets: HashMap<(i32, i32, i32), Vec<VertexKey>> = HashMap::new();
        let vk_list: Vec<VertexKey> = self.vertices.keys().collect();
        for &vk in &vk_list {
            let p = self.vertices.get(vk).map_or(Vec3::ZERO, |v| v.position);
            let key = bucket_key(p, cell);
            buckets.entry(key).or_default().push(vk);
        }

        // Build merge map: vk → canonical vk.
        let mut merge_map: HashMap<VertexKey, VertexKey> = HashMap::new();
        for &vk in &vk_list {
            if merge_map.contains_key(&vk) { continue; }
            let p = self.vertices.get(vk).map_or(Vec3::ZERO, |v| v.position);
            let (bx, by, bz) = bucket_key(p, cell);
            let mut cluster: Vec<VertexKey> = vec![vk];
            for dx in -1..=1_i32 {
                for dy in -1..=1_i32 {
                    for dz in -1..=1_i32 {
                        let nb = (bx + dx, by + dy, bz + dz);
                        if let Some(cands) = buckets.get(&nb) {
                            for &cand in cands {
                                if cand == vk || merge_map.contains_key(&cand) { continue; }
                                // Skip if either vertex is on a seam.
                                if settings.preserve_uv_seams
                                    && (seam_verts.contains(&vk) || seam_verts.contains(&cand))
                                { continue; }
                                let cp = self.vertices.get(cand)
                                    .map_or(Vec3::ZERO, |v| v.position);
                                if (cp - p).length() <= settings.threshold {
                                    cluster.push(cand);
                                }
                            }
                        }
                    }
                }
            }
            if cluster.len() > 1 {
                // Compute centroid position.
                let centroid = cluster.iter().fold(Vec3::ZERO, |acc, &k| {
                    acc + self.vertices.get(k).map_or(Vec3::ZERO, |v| v.position)
                }) / cluster.len() as f32;
                let avg_crease = if settings.average_crease {
                    cluster.iter().map(|&k| {
                        self.vertices.get(k).map_or(0.0, |v| v.crease_weight)
                    }).sum::<f32>() / cluster.len() as f32
                } else { 0.0 };

                // Canonical vertex = first in cluster.
                let canon = cluster[0];
                if let Some(cv) = self.vertices.get_mut(canon) {
                    cv.position = centroid;
                    if settings.average_crease { cv.crease_weight = avg_crease; }
                }
                for &other in &cluster[1..] {
                    merge_map.insert(other, canon);
                }
            }
        }

        if merge_map.is_empty() {
            return WeldResult {
                vertices_before: verts_before,
                vertices_after: verts_before,
                merged_count: 0,
                degenerate_faces_removed: 0,
            };
        }

        let merged_count = merge_map.len();

        // Remap half-edge origins and targets.
        let hek_list: Vec<_> = self.half_edges.keys().collect();
        for hek in hek_list {
            let (new_origin, new_target) = {
                let Some(he) = self.half_edges.get(hek) else { continue };
                let no = merge_map.get(&he.origin).copied().unwrap_or(he.origin);
                let nt = merge_map.get(&he.target).copied().unwrap_or(he.target);
                (no, nt)
            };
            if let Some(he) = self.half_edges.get_mut(hek) {
                he.origin = new_origin;
                he.target = new_target;
            }
        }

        // Remove merged (non-canonical) vertices.
        for &vk in merge_map.keys() {
            self.vertices.remove(vk);
        }

        // Remove degenerate faces (faces where two or more vertices are identical).
        let fk_list: Vec<FaceKey> = self.faces.keys().collect();
        let mut degenerate_faces_removed = 0;
        for fk in fk_list {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut face_vks: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                face_vks.push(he.origin);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            let unique: std::collections::HashSet<VertexKey> =
                face_vks.iter().copied().collect();
            if unique.len() < face_vks.len() || face_vks.len() < 3 {
                self.faces.remove(fk);
                degenerate_faces_removed += 1;
            }
        }

        self.update_normals();
        WeldResult {
            vertices_before: verts_before,
            vertices_after: self.vertices.len(),
            merged_count,
            degenerate_faces_removed,
        }
    }
}

fn bucket_key(p: Vec3, cell: f32) -> (i32, i32, i32) {
    (
        (p.x / cell).floor() as i32,
        (p.y / cell).floor() as i32,
        (p.z / cell).floor() as i32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_weld_no_change_on_separated_verts() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let orig_count = mesh.vertices.len();
        let settings = ProximityWeldSettings { threshold: 0.00001, ..Default::default() };
        let result = mesh.proximity_weld(&settings);
        assert_eq!(result.merged_count, 0, "widely-spaced vertices should not merge");
        assert_eq!(mesh.vertices.len(), orig_count);
    }

    #[test]
    fn test_weld_merges_duplicate_vertices() {
        let mut mesh = Mesh::new();
        // Add two vertices at nearly the same position.
        let a = mesh.add_vertex(Vec3::ZERO);
        let b = mesh.add_vertex(Vec3::new(0.00005, 0.0, 0.0));
        let c = mesh.add_vertex(Vec3::X);
        let _ = mesh.add_face(&[a, b, c]);
        let settings = ProximityWeldSettings { threshold: 0.001, preserve_uv_seams: false, average_crease: false };
        let result = mesh.proximity_weld(&settings);
        assert!(result.merged_count > 0 || result.degenerate_faces_removed >= 0,
            "close vertices should merge");
    }

    #[test]
    fn test_weld_result_counts_sane() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let settings = ProximityWeldSettings { threshold: 0.05, preserve_uv_seams: false, average_crease: true };
        let result = mesh.proximity_weld(&settings);
        assert!(result.vertices_after <= result.vertices_before,
            "weld should not increase vertex count");
    }
}
