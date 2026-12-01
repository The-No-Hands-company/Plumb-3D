//! Shell / Solidify Thickness Generator (v2.30.0).
//!
//! Converts an open surface shell (such as extracted masks, garments, or armor plates)
//! into a watertight solid with configurable thickness, normal offset bias, and
//! stitched boundary rim quads.

use std::collections::HashMap;

use crate::mesh::{Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct SolidifySettings {
    /// Total shell thickness in world units.
    pub thickness: f32,
    /// Offset bias in [-1.0, 1.0]: -1.0 = inward, 0.0 = centered, 1.0 = outward.
    pub offset_bias: f32,
    /// Stitch open boundary loops with watertight rim quads.
    pub fill_rim: bool,
}

impl Default for SolidifySettings {
    fn default() -> Self {
        Self {
            thickness: 0.1,
            offset_bias: 0.0,
            fill_rim: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SolidifyResult {
    pub outer_faces: usize,
    pub inner_faces: usize,
    pub rim_faces: usize,
    pub total_vertices: usize,
}

impl Mesh {
    /// Solidifies this mesh in-place into a thick shell with optional boundary rim stitching.
    pub fn solidify_shell(&mut self, settings: &SolidifySettings) -> SolidifyResult {
        self.update_normals();
        let thick = settings.thickness.abs().max(1e-4);
        let bias = settings.offset_bias.clamp(-1.0, 1.0);
        let outer_dist = thick * (0.5 + 0.5 * bias);
        let inner_dist = -thick * (0.5 - 0.5 * bias);

        // Collect open boundary edges (twin half-edges with face == None) before mutating.
        let boundary_edges: Vec<(VertexKey, VertexKey)> = if settings.fill_rim {
            self.half_edges
                .iter()
                .filter(|(_, he)| he.face.is_none())
                .map(|(_, he)| (he.origin, he.target))
                .collect()
        } else {
            Vec::new()
        };

        let orig_vks: Vec<VertexKey> = self.vertices.keys().collect();
        let orig_fks: Vec<_> = self.faces.keys().collect();

        // Snapshot face data before mutating.
        let mut face_snapshots: Vec<(Vec<VertexKey>, u32)> = Vec::with_capacity(orig_fks.len());
        for &fk in &orig_fks {
            let vks = self.face_vertices(fk);
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            if vks.len() >= 3 {
                face_snapshots.push((vks, mat));
            }
        }

        // Create inner vertex duplicates and shift outer vertices.
        let mut inner_map: HashMap<VertexKey, VertexKey> = HashMap::with_capacity(orig_vks.len());
        for &vk in &orig_vks {
            let Some(v) = self.vertices.get(vk).cloned() else {
                continue;
            };
            let n = v.normal.normalize_or_zero();
            let inner_pos = v.position + n * inner_dist;
            let outer_pos = v.position + n * outer_dist;

            if let Some(ov) = self.vertices.get_mut(vk) {
                ov.position = outer_pos;
            }
            let ivk = self.add_vertex_with_uv(inner_pos, v.uv);
            if let Some(iv) = self.vertices.get_mut(ivk) {
                iv.sculpt_mask = v.sculpt_mask;
                iv.color = v.color;
            }
            inner_map.insert(vk, ivk);
        }

        // Add inner shell faces with reversed winding.
        let outer_faces = face_snapshots.len();
        let mut inner_faces = 0;
        for (vks, mat) in &face_snapshots {
            let mut rev_inner: Vec<VertexKey> = vks
                .iter()
                .rev()
                .filter_map(|vk| inner_map.get(vk).copied())
                .collect();
            if rev_inner.len() >= 3 {
                if let Ok(nfk) = self.add_face(&rev_inner) {
                    if let Some(nf) = self.faces.get_mut(nfk) {
                        nf.material_id = *mat;
                    }
                    inner_faces += 1;
                }
            }
            rev_inner.clear();
        }

        // Stitch boundary edges with rim quads.
        let mut rim_faces = 0;
        if settings.fill_rim {
            for &(o0, o1) in &boundary_edges {
                if let (Some(&i0), Some(&i1)) = (inner_map.get(&o0), inner_map.get(&o1)) {
                    if self.add_face(&[o0, o1, i1, i0]).is_ok() {
                        rim_faces += 1;
                    }
                }
            }
        }

        self.update_normals();
        SolidifyResult {
            outer_faces,
            inner_faces,
            rim_faces,
            total_vertices: self.vertices.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Vec3;

    #[test]
    fn test_solidify_open_quad_creates_watertight_box() {
        let mut m = Mesh::new();
        let v0 = m.add_vertex(Vec3::new(-1.0, 0.0, -1.0));
        let v1 = m.add_vertex(Vec3::new(1.0, 0.0, -1.0));
        let v2 = m.add_vertex(Vec3::new(1.0, 0.0, 1.0));
        let v3 = m.add_vertex(Vec3::new(-1.0, 0.0, 1.0));
        m.add_face(&[v0, v1, v2, v3]).unwrap();

        let res = m.solidify_shell(&SolidifySettings {
            thickness: 0.4,
            offset_bias: 0.0,
            fill_rim: true,
        });

        assert_eq!(res.outer_faces, 1);
        assert_eq!(res.inner_faces, 1);
        assert_eq!(res.rim_faces, 4);
        assert_eq!(m.faces.len(), 6);
        assert_eq!(m.vertices.len(), 8);
    }
}
