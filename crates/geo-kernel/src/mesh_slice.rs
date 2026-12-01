//! Mesh Slice & Polygroup Split (v2.29.0).
//!
//! Slices a mesh along an arbitrary 3D plane without discarding either half,
//! creating shared watertight boundary vertices along the intersection and
//! partitioning resulting faces into positive and negative regions.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};
use crate::mesh_bisect::BisectSettings;

#[derive(Clone, Debug)]
pub struct SliceSettings {
    /// A point on the slicing plane.
    pub plane_origin: Vec3,
    /// Normal of the slicing plane.
    pub plane_normal: Vec3,
    /// Assign distinct material IDs (0 = positive, 1 = negative) for visual/polygroup split.
    pub split_material_groups: bool,
}

impl Default for SliceSettings {
    fn default() -> Self {
        Self {
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::Y,
            split_material_groups: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SliceResult {
    /// Number of new vertices inserted along the slice plane.
    pub cut_vertex_count: usize,
    /// Number of original straddling faces split into positive/negative sub-faces.
    pub split_face_count: usize,
    /// Resulting faces on the positive side of the plane.
    pub positive_faces: Vec<FaceKey>,
    /// Resulting faces on the negative side of the plane.
    pub negative_faces: Vec<FaceKey>,
}

impl Mesh {
    /// Slices this mesh in-place along the specified plane, preserving both halves
    /// and creating shared intersection vertices along straddling edges.
    pub fn slice_plane(&mut self, settings: &SliceSettings) -> SliceResult {
        let n_len = settings.plane_normal.length();
        let plane_n = if n_len > 1e-9 {
            settings.plane_normal / n_len
        } else {
            Vec3::Y
        };
        let plane_d = plane_n.dot(settings.plane_origin);

        let vk_list: Vec<VertexKey> = self.vertices.keys().collect();
        let signed_dists: HashMap<VertexKey, f32> = vk_list
            .iter()
            .filter_map(|&vk| {
                self.vertices
                    .get(vk)
                    .map(|v| (vk, plane_n.dot(v.position) - plane_d))
            })
            .collect();

        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut edge_cuts: HashMap<(VertexKey, VertexKey), VertexKey> = HashMap::new();
        let mut cut_vertex_count = 0;
        let mut split_face_count = 0;
        let mut positive_faces = Vec::new();
        let mut negative_faces = Vec::new();

        for fk in face_keys {
            let face_vks = self.face_vertices(fk);
            if face_vks.len() < 3 {
                continue;
            }

            let dists: Vec<f32> = face_vks
                .iter()
                .map(|&vk| signed_dists.get(&vk).copied().unwrap_or(0.0))
                .collect();

            let all_pos = dists.iter().all(|&d| d >= -1e-6);
            let all_neg = dists.iter().all(|&d| d <= 1e-6);

            if all_pos && !all_neg {
                if settings.split_material_groups {
                    if let Some(f) = self.faces.get_mut(fk) {
                        f.material_id = 0;
                    }
                }
                positive_faces.push(fk);
                continue;
            }
            if all_neg {
                if settings.split_material_groups {
                    if let Some(f) = self.faces.get_mut(fk) {
                        f.material_id = 1;
                    }
                }
                negative_faces.push(fk);
                continue;
            }

            // Face straddles the slice plane: build positive and negative loops.
            let n = face_vks.len();
            let mut pos_vks = Vec::new();
            let mut neg_vks = Vec::new();

            for i in 0..n {
                let a = face_vks[i];
                let b = face_vks[(i + 1) % n];
                let da = dists[i];
                let db = dists[(i + 1) % n];

                if da >= -1e-6 {
                    pos_vks.push(a);
                }
                if da <= 1e-6 {
                    neg_vks.push(a);
                }

                if (da < -1e-6 && db > 1e-6) || (da > 1e-6 && db < -1e-6) {
                    let key = if a < b { (a, b) } else { (b, a) };
                    let cut_vk = if let Some(&existing) = edge_cuts.get(&key) {
                        existing
                    } else {
                        let t = (da / (da - db)).clamp(0.0, 1.0);
                        let va = self.vertices.get(a).cloned();
                        let vb = self.vertices.get(b).cloned();
                        let (pos, uv, mask) = match (va, vb) {
                            (Some(va), Some(vb)) => (
                                va.position.lerp(vb.position, t),
                                va.uv.lerp(vb.uv, t),
                                va.sculpt_mask + (vb.sculpt_mask - va.sculpt_mask) * t,
                            ),
                            _ => (Vec3::ZERO, core_math::Vec2::ZERO, 0.0),
                        };
                        let new_vk = self.add_vertex_with_uv(pos, uv);
                        if let Some(nv) = self.vertices.get_mut(new_vk) {
                            nv.sculpt_mask = mask;
                        }
                        edge_cuts.insert(key, new_vk);
                        cut_vertex_count += 1;
                        new_vk
                    };
                    pos_vks.push(cut_vk);
                    neg_vks.push(cut_vk);
                }
            }

            let orig_mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            self.delete_face(fk);
            split_face_count += 1;

            if pos_vks.len() >= 3 {
                if let Ok(pfk) = self.add_face(&pos_vks) {
                    if let Some(f) = self.faces.get_mut(pfk) {
                        f.material_id = if settings.split_material_groups { 0 } else { orig_mat };
                    }
                    positive_faces.push(pfk);
                }
            }
            if neg_vks.len() >= 3 {
                if let Ok(nfk) = self.add_face(&neg_vks) {
                    if let Some(f) = self.faces.get_mut(nfk) {
                        f.material_id = if settings.split_material_groups { 1 } else { orig_mat };
                    }
                    negative_faces.push(nfk);
                }
            }
        }

        self.update_normals();
        SliceResult {
            cut_vertex_count,
            split_face_count,
            positive_faces,
            negative_faces,
        }
    }

    /// Splits a mesh into two separate meshes along the given plane, optionally capping both.
    pub fn split_into_halves(&self, origin: Vec3, normal: Vec3, fill_cap: bool) -> (Mesh, Mesh) {
        let mut pos_half = self.clone();
        pos_half.bisect_plane(&BisectSettings {
            plane_origin: origin,
            plane_normal: normal,
            fill_cap,
            keep_positive: true,
        });

        let mut neg_half = self.clone();
        neg_half.bisect_plane(&BisectSettings {
            plane_origin: origin,
            plane_normal: normal,
            fill_cap,
            keep_positive: false,
        });

        (pos_half, neg_half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_slice_plane_preserves_both_halves() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.slice_plane(&SliceSettings {
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::Y,
            split_material_groups: true,
        });

        // 4 vertical edges of a 2x2x2 cube cross Y=0
        assert_eq!(res.cut_vertex_count, 4);
        assert_eq!(res.split_face_count, 4);
        assert!(!res.positive_faces.is_empty());
        assert!(!res.negative_faces.is_empty());
        // Original 6 faces: top + bottom (2) + 4 split into 8 = 10 faces
        assert_eq!(cube.faces.len(), 10);
    }

    #[test]
    fn test_split_into_halves_creates_two_meshes() {
        let cube = Primitives::create_cube(2.0);
        let (top, bottom) = cube.split_into_halves(Vec3::ZERO, Vec3::Y, true);
        assert!(!top.faces.is_empty());
        assert!(!bottom.faces.is_empty());
    }
}
