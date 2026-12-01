//! Planar Face Inset & Recessed/Raised Cap Generator (v2.35.0).
//!
//! Insets unmasked faces (or faces matching a specific `material_id`) toward
//! each face's centroid, optionally extruding the inner cap along the face
//! normal by `depth` and stitching border quads.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh};

#[derive(Clone, Debug)]
pub struct FaceInsetSettings {
    /// Inset ratio in [0.05, 0.85] toward face centroid.
    pub inset_ratio: f32,
    /// Normal depth offset for the inner cap (positive = raised, negative = recessed).
    pub depth: f32,
    /// Optional polygroup `material_id` filter; `None` applies to all unmasked faces.
    pub target_material_id: Option<u32>,
}

impl Default for FaceInsetSettings {
    fn default() -> Self {
        Self {
            inset_ratio: 0.2,
            depth: 0.0,
            target_material_id: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct FaceInsetResult {
    pub inset_faces: usize,
    pub rim_quads: usize,
}

impl Mesh {
    /// Insets eligible faces in-place, generating inner caps and connecting border quads.
    pub fn inset_faces_region(&mut self, settings: &FaceInsetSettings) -> FaceInsetResult {
        self.update_normals();
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        let ratio = settings.inset_ratio.clamp(0.05, 0.85);
        let mut inset_faces = 0usize;
        let mut rim_quads = 0usize;

        for fk in fks {
            let Some(face) = self.faces.get(fk) else {
                continue;
            };
            let mat_id = face.material_id;
            if let Some(req_mat) = settings.target_material_id {
                if mat_id != req_mat {
                    continue;
                }
            }
            let face_n = face.normal.normalize_or_zero();
            let vks = self.face_vertices(fk);
            let n = vks.len();
            if n < 3 {
                continue;
            }
            if vks
                .iter()
                .all(|&vk| self.vertices.get(vk).is_some_and(|v| v.sculpt_mask >= 0.5))
            {
                continue;
            }

            let mut centroid = Vec3::ZERO;
            for &vk in &vks {
                if let Some(v) = self.vertices.get(vk) {
                    centroid += v.position;
                }
            }
            centroid /= n as f32;

            // Delete original face first so outer edges are free for rim quads.
            self.delete_face(fk);

            let mut inner_vks = Vec::with_capacity(n);
            for &vk in &vks {
                let Some(v) = self.vertices.get(vk).cloned() else {
                    continue;
                };
                let p = v.position.lerp(centroid, ratio) + face_n * settings.depth;
                let ivk = self.add_vertex_with_uv(p, v.uv);
                if let Some(iv) = self.vertices.get_mut(ivk) {
                    iv.sculpt_mask = v.sculpt_mask;
                    iv.color = v.color;
                }
                inner_vks.push(ivk);
            }

            if inner_vks.len() == n {
                if let Ok(cfk) = self.add_face(&inner_vks) {
                    if let Some(cf) = self.faces.get_mut(cfk) {
                        cf.material_id = mat_id;
                    }
                    inset_faces += 1;
                }
                for i in 0..n {
                    let o0 = vks[i];
                    let o1 = vks[(i + 1) % n];
                    let i1 = inner_vks[(i + 1) % n];
                    let i0 = inner_vks[i];
                    if let Ok(rfk) = self.add_face(&[o0, o1, i1, i0]) {
                        if let Some(rf) = self.faces.get_mut(rfk) {
                            rf.material_id = mat_id;
                        }
                        rim_quads += 1;
                    }
                }
            }
        }

        if inset_faces > 0 {
            self.update_normals();
        }

        FaceInsetResult {
            inset_faces,
            rim_quads,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_inset_cube_faces() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.inset_faces_region(&FaceInsetSettings {
            inset_ratio: 0.25,
            depth: -0.1,
            target_material_id: None,
        });
        assert_eq!(res.inset_faces, 6);
        assert_eq!(res.rim_quads, 24);
        assert_eq!(cube.faces.len(), 30);
    }
}
