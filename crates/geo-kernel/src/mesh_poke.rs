//! Mesh Poke & Star-Split (v2.32.0).
//!
//! Splits faces by inserting a centroid vertex (optionally offset along the
//! face normal to create spikes, scales, rivets, or quilted cushions) and
//! fanning radial triangles around the center vertex.

use core_math::{Vec2, Vec3};

use crate::mesh::{FaceKey, Mesh};

#[derive(Clone, Debug)]
pub struct PokeSettings {
    /// Normal offset for the inserted center vertex (0.0 = flat planar poke).
    pub offset: f32,
    /// Only poke faces where at least one vertex has `sculpt_mask < 0.5`.
    pub respect_mask: bool,
}

impl Default for PokeSettings {
    fn default() -> Self {
        Self {
            offset: 0.0,
            respect_mask: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PokeResult {
    pub poked_faces: usize,
    pub created_triangles: usize,
    pub created_vertices: usize,
}

impl Mesh {
    /// Pokes all eligible faces in-place, inserting a centroid vertex and fanning triangles.
    pub fn poke_faces(&mut self, settings: &PokeSettings) -> PokeResult {
        self.update_normals();
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        let mut poked_faces = 0;
        let mut created_triangles = 0;
        let mut created_vertices = 0;

        for fk in fks {
            let vks = self.face_vertices(fk);
            let n = vks.len();
            if n < 3 {
                continue;
            }
            if settings.respect_mask
                && vks
                    .iter()
                    .all(|&vk| self.vertices.get(vk).is_some_and(|v| v.sculpt_mask >= 0.5))
            {
                continue;
            }

            let mut centroid = Vec3::ZERO;
            let mut avg_uv = Vec2::ZERO;
            let mut avg_mask = 0.0_f32;
            for &vk in &vks {
                if let Some(v) = self.vertices.get(vk) {
                    centroid += v.position;
                    avg_uv += v.uv;
                    avg_mask += v.sculpt_mask;
                }
            }
            centroid /= n as f32;
            avg_uv /= n as f32;
            avg_mask /= n as f32;

            let face_normal = self.faces.get(fk).map_or(Vec3::Y, |f| f.normal);
            let mat_id = self.faces.get(fk).map_or(0, |f| f.material_id);
            let center_pos = centroid + face_normal * settings.offset;

            self.delete_face(fk);

            let cvk = self.add_vertex_with_uv(center_pos, avg_uv);
            if let Some(cv) = self.vertices.get_mut(cvk) {
                cv.sculpt_mask = avg_mask;
            }
            created_vertices += 1;
            poked_faces += 1;

            for i in 0..n {
                let v0 = vks[i];
                let v1 = vks[(i + 1) % n];
                if let Ok(tfk) = self.add_face(&[v0, v1, cvk]) {
                    if let Some(tf) = self.faces.get_mut(tfk) {
                        tf.material_id = mat_id;
                    }
                    created_triangles += 1;
                }
            }
        }

        if poked_faces > 0 {
            self.update_normals();
        }

        PokeResult {
            poked_faces,
            created_triangles,
            created_vertices,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_poke_cube_faces() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.poke_faces(&PokeSettings {
            offset: 0.25,
            respect_mask: false,
        });
        assert_eq!(res.poked_faces, 6);
        assert_eq!(res.created_vertices, 6);
        assert_eq!(res.created_triangles, 24);
        assert_eq!(cube.faces.len(), 24);
        assert_eq!(cube.vertices.len(), 14);
    }
}
