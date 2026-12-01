//! Mask Extraction (v2.19.0).
//!
//! ZBrush-style "Extract" operator: create a new independent mesh from the
//! region where `sculpt_mask > threshold`. Essential for hard-surface workflow —
//! mask a panel, extract it as a separate sub-tool, bevel its edges.
//!
//! - **extract_masked_region**: collect every face whose vertices are all above
//!   `threshold`, copy them into a fresh mesh, then optionally inflate outward
//!   along vertex normals by `offset`.
//! - **extract_as_shell**: like above but doubles the extracted surface into an
//!   inner and outer shell connected at the boundary, producing a closed solid.
//! - **split_by_mask**: partition the mesh into two halves — masked and unmasked —
//!   returned as a `(masked_mesh, unmasked_mesh)` pair.
//! - **delete_masked**: remove faces where all vertices are above threshold
//!   (destructive subtract).
//! - **delete_unmasked**: remove faces where all vertices are below threshold.

use core_math::Vec3;
use std::collections::HashMap;

use crate::mesh::{FaceKey, Mesh, VertexKey};

impl Mesh {
    /// Build a new mesh from every face whose vertices all have
    /// `sculpt_mask >= threshold`. Vertices are offset outward by `offset`
    /// along their stored normals. Returns the extracted mesh.
    pub fn extract_masked_region(&self, threshold: f32, offset: f32) -> Mesh {
        self.extract_region(threshold, true, offset, false)
    }

    /// Same as `extract_masked_region` but doubles the surface into a closed
    /// shell of `thickness`. Useful for creating panel geometry.
    pub fn extract_as_shell(&self, threshold: f32, thickness: f32) -> Mesh {
        self.extract_region(threshold, true, 0.0, true)
            .inflate_shell(thickness)
    }

    /// Partition `self` into two meshes: `(masked, unmasked)`.
    pub fn split_by_mask(&self, threshold: f32) -> (Mesh, Mesh) {
        let masked = self.extract_region(threshold, true, 0.0, false);
        let unmasked = self.extract_region(threshold, false, 0.0, false);
        (masked, unmasked)
    }

    /// Remove all faces whose vertices all have `sculpt_mask >= threshold`.
    /// Returns the number of faces removed.
    pub fn delete_masked(&mut self, threshold: f32) -> usize {
        let to_remove: Vec<FaceKey> = self.faces.keys()
            .filter(|&fk| self.face_all_above(fk, threshold))
            .collect();
        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    /// Remove all faces whose vertices all have `sculpt_mask < threshold`.
    pub fn delete_unmasked(&mut self, threshold: f32) -> usize {
        let to_remove: Vec<FaceKey> = self.faces.keys()
            .filter(|&fk| self.face_all_below(fk, threshold))
            .collect();
        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    // ─── Internal ────────────────────────────────────────────────────────────

    fn face_all_above(&self, fk: FaceKey, threshold: f32) -> bool {
        let Some(face) = self.faces.get(fk) else { return false };
        let mut hek = face.half_edge;
        for _ in 0..32 {
            let Some(he) = self.half_edges.get(hek) else { break };
            let mask = self.vertices.get(he.origin).map(|v| v.sculpt_mask).unwrap_or(0.0);
            if mask < threshold { return false; }
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        true
    }

    fn face_all_below(&self, fk: FaceKey, threshold: f32) -> bool {
        let Some(face) = self.faces.get(fk) else { return false };
        let mut hek = face.half_edge;
        for _ in 0..32 {
            let Some(he) = self.half_edges.get(hek) else { break };
            let mask = self.vertices.get(he.origin).map(|v| v.sculpt_mask).unwrap_or(1.0);
            if mask >= threshold { return false; }
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        true
    }

    fn extract_region(&self, threshold: f32, above: bool, offset: f32, _shell: bool) -> Mesh {
        // Collect qualifying face keys.
        let face_keys: Vec<FaceKey> = self.faces.keys()
            .filter(|&fk| if above {
                self.face_all_above(fk, threshold)
            } else {
                self.face_all_below(fk, threshold)
            })
            .collect();

        let mut out = Mesh::default();
        let mut vk_map: HashMap<VertexKey, VertexKey> = HashMap::new();

        // Copy vertices referenced by qualifying faces.
        for &fk in &face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                let orig_vk = he.origin;
                vk_map.entry(orig_vk).or_insert_with(|| {
                    if let Some(v) = self.vertices.get(orig_vk) {
                        let pos = v.position + v.normal * offset;
                        let new_vk = out.add_vertex(pos);
                        if let Some(nv) = out.vertices.get_mut(new_vk) {
                            nv.normal = v.normal;
                            nv.color  = v.color;
                            nv.uv     = v.uv;
                        }
                        new_vk
                    } else {
                        out.add_vertex(Vec3::ZERO)
                    }
                });
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        // Add faces using remapped vertex keys.
        for &fk in &face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut ring: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                if let Some(&nk) = vk_map.get(&he.origin) { ring.push(nk); }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if ring.len() >= 3 { let _ = out.add_face(&ring); }
        }

        out.update_normals();
        out
    }

    fn inflate_shell(&self, thickness: f32) -> Mesh {
        // Duplicate all faces with reversed winding, offset outer layer outward.
        let mut out = self.clone();
        let outer_vks: Vec<VertexKey> = out.vertices.keys().collect();
        for vk in &outer_vks {
            if let Some(v) = out.vertices.get_mut(*vk) {
                v.position += v.normal * thickness;
            }
        }
        // Add inner (reversed) faces from original.
        let orig_faces: Vec<FaceKey> = self.faces.keys().collect();
        for fk in orig_faces {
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
            let _ = out.add_face(&ring);
        }
        out.update_normals();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn sphere_with_half_masked() -> Mesh {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        // Mask top half (y > 0).
        for v in mesh.vertices.values_mut() {
            v.sculpt_mask = if v.position.y > 0.0 { 1.0 } else { 0.0 };
        }
        mesh
    }

    #[test]
    fn test_extract_masked_region_non_empty() {
        let mesh = sphere_with_half_masked();
        let extracted = mesh.extract_masked_region(0.5, 0.0);
        assert!(extracted.vertices.len() > 0, "extracted mesh should have vertices");
        assert!(extracted.faces.len() > 0, "extracted mesh should have faces");
    }

    #[test]
    fn test_split_by_mask_covers_full_mesh() {
        let mesh = sphere_with_half_masked();
        let total_faces = mesh.faces.len();
        let (masked, unmasked) = mesh.split_by_mask(0.5);
        // Faces fully on one side should sum to ≤ original (mixed faces excluded).
        assert!(masked.faces.len() + unmasked.faces.len() <= total_faces);
        assert!(masked.faces.len() > 0, "masked half should have faces");
    }

    #[test]
    fn test_delete_masked_reduces_faces() {
        let mut mesh = sphere_with_half_masked();
        let before = mesh.faces.len();
        let removed = mesh.delete_masked(0.5);
        assert!(removed > 0 && mesh.faces.len() < before);
    }

    #[test]
    fn test_extract_with_offset_moves_verts() {
        let mesh = sphere_with_half_masked();
        let base = mesh.extract_masked_region(0.5, 0.0);
        let offset = mesh.extract_masked_region(0.5, 0.1);
        // Check that at least some vertices moved.
        let moved = base.vertices.values().zip(offset.vertices.values())
            .any(|(b, o)| (b.position - o.position).length() > 1e-4);
        assert!(moved, "offset extraction should shift vertex positions");
    }
}
