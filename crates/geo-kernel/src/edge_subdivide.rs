//! Sharp-Silhouette Edge Subdivide / Tessellate (v2.33.0).
//!
//! Uniformly subdivides all polygon faces into quads (with centroid + edge
//! midpoints) WITHOUT Catmull-Clark smoothing, preserving razor-sharp hard-surface
//! silhouettes while increasing sculpting vertex density.

use std::collections::HashMap;

use core_math::{Vec2, Vec3};

use crate::mesh::{FaceKey, Mesh, VertexKey};

#[derive(Clone, Debug, Default)]
pub struct FlatSubdivideResult {
    pub original_faces: usize,
    pub resulting_faces: usize,
    pub resulting_vertices: usize,
}

impl Mesh {
    /// Performs one pass of flat (non-smoothing) quad subdivision in-place,
    /// preserving hard-surface silhouettes, UVs, masks, and polypaint colors.
    pub fn flat_subdivide_once(&mut self) -> FlatSubdivideResult {
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let original_faces = face_keys.len();
        if original_faces == 0 {
            return FlatSubdivideResult::default();
        }

        let mut snapshots: Vec<(Vec<VertexKey>, u32)> = Vec::with_capacity(original_faces);
        for &fk in &face_keys {
            let vks = self.face_vertices(fk);
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            if vks.len() >= 3 {
                snapshots.push((vks, mat));
            }
        }
        for &fk in &face_keys {
            self.delete_face(fk);
        }

        let mut edge_midpoints: HashMap<(VertexKey, VertexKey), VertexKey> = HashMap::new();

        for (vks, mat) in snapshots {
            let n = vks.len();
            let mut center_pos = Vec3::ZERO;
            let mut center_uv = Vec2::ZERO;
            let mut center_mask = 0.0_f32;
            let mut center_col = [0.0_f32; 4];

            for &vk in &vks {
                if let Some(v) = self.vertices.get(vk) {
                    center_pos += v.position;
                    center_uv += v.uv;
                    center_mask += v.sculpt_mask;
                    for c in 0..4 {
                        center_col[c] += v.color[c];
                    }
                }
            }
            let nf = n as f32;
            center_pos /= nf;
            center_uv /= nf;
            center_mask /= nf;
            for c in &mut center_col {
                *c /= nf;
            }

            let center_vk = self.add_vertex_with_uv(center_pos, center_uv);
            if let Some(cv) = self.vertices.get_mut(center_vk) {
                cv.sculpt_mask = center_mask;
                cv.color = center_col;
            }

            let mut mids = Vec::with_capacity(n);
            for i in 0..n {
                let a = vks[i];
                let b = vks[(i + 1) % n];
                let key = if a < b { (a, b) } else { (b, a) };
                let mid_vk = if let Some(&existing) = edge_midpoints.get(&key) {
                    existing
                } else {
                    let va = self.vertices.get(a).cloned();
                    let vb = self.vertices.get(b).cloned();
                    let (pos, uv, mask, col) = match (va, vb) {
                        (Some(va), Some(vb)) => (
                            (va.position + vb.position) * 0.5,
                            (va.uv + vb.uv) * 0.5,
                            (va.sculpt_mask + vb.sculpt_mask) * 0.5,
                            [
                                (va.color[0] + vb.color[0]) * 0.5,
                                (va.color[1] + vb.color[1]) * 0.5,
                                (va.color[2] + vb.color[2]) * 0.5,
                                (va.color[3] + vb.color[3]) * 0.5,
                            ],
                        ),
                        _ => (Vec3::ZERO, Vec2::ZERO, 0.0, [0.8, 0.8, 0.8, 1.0]),
                    };
                    let mvk = self.add_vertex_with_uv(pos, uv);
                    if let Some(mv) = self.vertices.get_mut(mvk) {
                        mv.sculpt_mask = mask;
                        mv.color = col;
                    }
                    edge_midpoints.insert(key, mvk);
                    mvk
                };
                mids.push(mid_vk);
            }

            for i in 0..n {
                let v_curr = vks[i];
                let mid_next = mids[i];
                let mid_prev = mids[(i + n - 1) % n];
                if let Ok(qfk) = self.add_face(&[v_curr, mid_next, center_vk, mid_prev]) {
                    if let Some(qf) = self.faces.get_mut(qfk) {
                        qf.material_id = mat;
                    }
                }
            }
        }

        self.update_normals();
        FlatSubdivideResult {
            original_faces,
            resulting_faces: self.faces.len(),
            resulting_vertices: self.vertices.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_flat_subdivide_cube_preserves_corners() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.flat_subdivide_once();
        assert_eq!(res.original_faces, 6);
        assert_eq!(res.resulting_faces, 24);
        assert_eq!(res.resulting_vertices, 26);
    }
}
