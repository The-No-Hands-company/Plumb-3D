//! Loose Parts (v2.20.0).
//!
//! Operations on disconnected components of a mesh — a workflow staple that
//! most DCCs expose as "Separate" and "Join". Essential before boolean ops,
//! for cleaning up imported geometry, and for multi-piece hard-surface assembly.
//!
//! All operations preserve vertex colours, UVs and sculpt masks.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

use core_math::Vec3;
use crate::mesh::{FaceKey, Mesh, VertexKey};

impl Mesh {
    /// Count the number of disconnected face-connected components.
    pub fn count_loose_parts(&self) -> usize {
        self.flood_fill_components().len()
    }

    /// Split `self` into one `Mesh` per face-connected component, largest first.
    /// Vertices shared between components (boundary verts) are duplicated.
    pub fn split_into_loose_parts(&self) -> Vec<Mesh> {
        let components = self.flood_fill_components();
        let mut parts: Vec<Mesh> = components.iter()
            .map(|face_set| self.submesh_from_faces(face_set))
            .collect();
        parts.sort_by_key(|m| Reverse(m.faces.len()));
        parts
    }

    /// Remove all components except the largest one (by face count).
    /// Returns the number of faces removed.
    pub fn keep_largest_part(&mut self) -> usize {
        let components = self.flood_fill_components();
        if components.len() <= 1 { return 0; }
        let largest = components.iter()
            .max_by_key(|c| c.len())
            .cloned()
            .unwrap_or_default();
        let to_remove: Vec<FaceKey> = self.faces.keys()
            .filter(|fk| !largest.contains(fk))
            .collect();
        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    /// Remove any component with fewer than `min_faces` faces.
    /// Returns the number of faces removed.
    pub fn remove_small_parts(&mut self, min_faces: usize) -> usize {
        let components = self.flood_fill_components();
        let small_faces: HashSet<FaceKey> = components.iter()
            .filter(|c| c.len() < min_faces)
            .flat_map(|c| c.iter().copied())
            .collect();
        let count = small_faces.len();
        for fk in small_faces { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    // ─── Internal ────────────────────────────────────────────────────────────

    /// BFS flood-fill over face adjacency (via shared vertices).
    fn flood_fill_components(&self) -> Vec<HashSet<FaceKey>> {
        // Build face-to-face adjacency via shared vertices.
        let mut vertex_faces: HashMap<VertexKey, Vec<FaceKey>> = HashMap::new();
        for (fk, face) in &self.faces {
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                vertex_faces.entry(he.origin).or_default().push(fk);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        let mut visited: HashSet<FaceKey> = HashSet::new();
        let mut components: Vec<HashSet<FaceKey>> = Vec::new();

        for fk in self.faces.keys() {
            if visited.contains(&fk) { continue; }
            let mut component: HashSet<FaceKey> = HashSet::new();
            let mut queue: VecDeque<FaceKey> = VecDeque::new();
            queue.push_back(fk);
            while let Some(cur) = queue.pop_front() {
                if !visited.insert(cur) { continue; }
                component.insert(cur);
                // Find neighbours via vertex sharing.
                let Some(face) = self.faces.get(cur) else { continue };
                let mut hek = face.half_edge;
                for _ in 0..32 {
                    let Some(he) = self.half_edges.get(hek) else { break };
                    if let Some(adj_faces) = vertex_faces.get(&he.origin) {
                        for &adj in adj_faces {
                            if !visited.contains(&adj) { queue.push_back(adj); }
                        }
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    hek = next;
                }
            }
            components.push(component);
        }
        components
    }

    fn submesh_from_faces(&self, face_set: &HashSet<FaceKey>) -> Mesh {
        let mut out = Mesh::default();
        let mut vk_map: HashMap<VertexKey, VertexKey> = HashMap::new();

        for &fk in face_set {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut ring: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                let orig_vk = he.origin;
                let new_vk = *vk_map.entry(orig_vk).or_insert_with(|| {
                    if let Some(v) = self.vertices.get(orig_vk) {
                        let nk = out.add_vertex(v.position);
                        if let Some(nv) = out.vertices.get_mut(nk) {
                            nv.normal = v.normal;
                            nv.color  = v.color;
                            nv.uv     = v.uv;
                            nv.sculpt_mask  = v.sculpt_mask;
                            nv.crease_weight = v.crease_weight;
                        }
                        nk
                    } else {
                        out.add_vertex(Vec3::ZERO)
                    }
                });
                ring.push(new_vk);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if ring.len() >= 3 { let _ = out.add_face(&ring); }
        }
        out.update_normals();
        out
    }
}

/// Merge a slice of meshes into one, keeping all geometry.
pub fn merge_meshes(parts: &[Mesh]) -> Mesh {
    let mut out = Mesh::default();
    for part in parts {
        let mut vk_map: HashMap<VertexKey, VertexKey> = HashMap::new();
        for (src_vk, src_v) in &part.vertices {
            let new_vk = out.add_vertex(src_v.position);
            if let Some(nv) = out.vertices.get_mut(new_vk) {
                nv.normal = src_v.normal;
                nv.color  = src_v.color;
                nv.uv     = src_v.uv;
                nv.sculpt_mask   = src_v.sculpt_mask;
                nv.crease_weight = src_v.crease_weight;
            }
            vk_map.insert(src_vk, new_vk);
        }
        for face in part.faces.values() {
            let mut ring: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = part.half_edges.get(hek) else { break };
                if let Some(&nk) = vk_map.get(&he.origin) { ring.push(nk); }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if ring.len() >= 3 {
                if let Ok(new_fk) = out.add_face(&ring) {
                    if let Some(nf) = out.faces.get_mut(new_fk) {
                        nf.material_id = face.material_id;
                    }
                }
            }
        }
        for src_vg in &part.vertex_groups {
            let dst_idx = if let Some(idx) = out.vertex_groups.iter().position(|vg| vg.name == src_vg.name) {
                idx
            } else {
                out.add_vertex_group(&src_vg.name)
            };
            for (&src_vk, &w) in &src_vg.weights {
                if let Some(&dst_vk) = vk_map.get(&src_vk) {
                    out.vertex_groups[dst_idx].set_weight(dst_vk, w);
                }
            }
        }
    }
    out.update_normals();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn two_disjoint_spheres() -> Mesh {
        let m1 = Primitives::create_uv_sphere(1.0, 6, 6);
        let m2_src = Primitives::create_uv_sphere(1.0, 6, 6);
        // Offset m2 vertices so the two spheres don't share any vertices.
        let mut m2 = m2_src.clone();
        for v in m2.vertices.values_mut() { v.position.x += 5.0; }
        m2.update_normals();
        merge_meshes(&[m1.clone(), m2])
    }

    #[test]
    fn test_count_loose_parts_disjoint() {
        let combined = two_disjoint_spheres();
        let count = combined.count_loose_parts();
        assert_eq!(count, 2, "two disjoint spheres should have 2 loose parts");
    }

    #[test]
    fn test_count_loose_parts_single() {
        let sphere = Primitives::create_uv_sphere(1.0, 6, 6);
        assert_eq!(sphere.count_loose_parts(), 1);
    }

    #[test]
    fn test_split_into_loose_parts_gives_two_meshes() {
        let combined = two_disjoint_spheres();
        let parts = combined.split_into_loose_parts();
        assert_eq!(parts.len(), 2);
        for p in &parts {
            assert!(p.faces.len() > 0 && p.vertices.len() > 0);
        }
    }

    #[test]
    fn test_keep_largest_part() {
        let combined = two_disjoint_spheres();
        let total = combined.faces.len();
        let mut mesh = combined;
        let removed = mesh.keep_largest_part();
        assert!(removed > 0 && mesh.faces.len() < total);
    }

    #[test]
    fn test_merge_roundtrip_preserves_face_count() {
        let s1 = Primitives::create_uv_sphere(1.0, 4, 4);
        let mut s2 = Primitives::create_uv_sphere(1.0, 4, 4);
        for v in s2.vertices.values_mut() { v.position.x += 5.0; }
        s2.update_normals();
        let total_faces = s1.faces.len() + s2.faces.len();
        let merged = merge_meshes(&[s1, s2]);
        assert_eq!(merged.faces.len(), total_faces);
    }
}
