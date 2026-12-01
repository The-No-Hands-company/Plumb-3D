//! Polygroup Filter, Delete-Hidden & Mask-Delete Operations (v2.35.0).
//!
//! Provides ZBrush-style `DelHidden` / `SplitGroup` operations:
//! - `delete_masked_faces`: removes faces whose vertices are masked above threshold
//! - `keep_only_polygroup`: removes all faces not matching `group_id`
//! - `extract_polygroup_mesh`: clones a single polygroup into a standalone `Mesh`

use std::collections::HashMap;

use crate::mesh::{FaceKey, Mesh, VertexKey};

#[derive(Clone, Debug, Default)]
pub struct PolygroupFilterResult {
    pub removed_faces: usize,
    pub remaining_faces: usize,
}

impl Mesh {
    /// Deletes all faces whose vertices all have `sculpt_mask >= threshold`.
    pub fn delete_masked_faces(&mut self, threshold: f32) -> PolygroupFilterResult {
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        let mut removed_faces = 0usize;

        for fk in fks {
            let vks = self.face_vertices(fk);
            if !vks.is_empty()
                && vks
                    .iter()
                    .all(|&vk| self.vertices.get(vk).is_some_and(|v| v.sculpt_mask >= threshold))
            {
                self.delete_face(fk);
                removed_faces += 1;
            }
        }

        self.update_normals();
        PolygroupFilterResult {
            removed_faces,
            remaining_faces: self.faces.len(),
        }
    }

    /// Deletes all faces whose `material_id != keep_group_id`.
    pub fn keep_only_polygroup(&mut self, keep_group_id: u32) -> PolygroupFilterResult {
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        let mut removed_faces = 0usize;

        for fk in fks {
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            if mat != keep_group_id {
                self.delete_face(fk);
                removed_faces += 1;
            }
        }

        self.update_normals();
        PolygroupFilterResult {
            removed_faces,
            remaining_faces: self.faces.len(),
        }
    }

    /// Extracts all faces matching `group_id` into a new standalone `Mesh`.
    pub fn extract_polygroup_mesh(&self, group_id: u32) -> Mesh {
        let mut out = Mesh::new();
        let mut vmap: HashMap<VertexKey, VertexKey> = HashMap::new();

        for (fk, f) in &self.faces {
            if f.material_id != group_id {
                continue;
            }
            let vks = self.face_vertices(fk);
            let mut new_vks = Vec::with_capacity(vks.len());
            for vk in vks {
                let nvk = if let Some(&existing) = vmap.get(&vk) {
                    existing
                } else if let Some(v) = self.vertices.get(vk) {
                    let inserted = out.add_vertex_with_uv(v.position, v.uv);
                    if let Some(nv) = out.vertices.get_mut(inserted) {
                        nv.sculpt_mask = v.sculpt_mask;
                        nv.color = v.color;
                    }
                    vmap.insert(vk, inserted);
                    inserted
                } else {
                    continue;
                };
                new_vks.push(nvk);
            }
            if new_vks.len() >= 3 {
                if let Ok(nfk) = out.add_face(&new_vks) {
                    if let Some(nf) = out.faces.get_mut(nfk) {
                        nf.material_id = group_id;
                    }
                }
            }
        }

        out.update_normals();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polygroup_ops::PolygroupMode;
    use crate::primitives::Primitives;

    #[test]
    fn test_extract_and_keep_polygroup() {
        let mut cube = Primitives::create_cube(2.0);
        cube.auto_assign_polygroups(PolygroupMode::ByNormals);

        let extracted = cube.extract_polygroup_mesh(0);
        assert_eq!(extracted.faces.len(), 1);

        let res = cube.keep_only_polygroup(0);
        assert_eq!(res.removed_faces, 5);
        assert_eq!(res.remaining_faces, 1);
    }

    #[test]
    fn test_delete_masked_faces() {
        let mut cube = Primitives::create_cube(2.0);
        for (_, v) in &mut cube.vertices {
            if v.position.y > 0.0 {
                v.sculpt_mask = 1.0;
            }
        }
        let res = cube.delete_masked_faces(0.5);
        assert_eq!(res.removed_faces, 1);
        assert_eq!(res.remaining_faces, 5);
    }
}
