//! Mirror & Weld Across Symmetry Plane (v2.31.0).
//!
//! Bisects a mesh along the chosen coordinate axis (X, Y, or Z), mirrors the
//! kept half with reversed face winding, and welds center-plane seam vertices
//! within `weld_tolerance` to produce a 100% symmetric watertight mesh.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::mesh_bisect::BisectSettings;
use crate::stroke::Axis3D;

#[derive(Clone, Debug)]
pub struct MirrorWeldSettings {
    pub axis: Axis3D,
    /// Keep positive side (`true`) or negative side (`false`) before mirroring.
    pub keep_positive: bool,
    /// Snap/weld tolerance for vertices lying on the mirror plane.
    pub weld_tolerance: f32,
}

impl Default for MirrorWeldSettings {
    fn default() -> Self {
        Self {
            axis: Axis3D::X,
            keep_positive: true,
            weld_tolerance: 1e-3,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MirrorWeldResult {
    pub welded_seam_vertices: usize,
    pub total_vertices: usize,
    pub total_faces: usize,
}

impl Mesh {
    /// Bisects, mirrors, and welds this mesh in-place across the specified axis.
    pub fn mirror_and_weld(&mut self, settings: &MirrorWeldSettings) -> MirrorWeldResult {
        let plane_normal = match settings.axis {
            Axis3D::X => Vec3::X,
            Axis3D::Y => Vec3::Y,
            Axis3D::Z => Vec3::Z,
        };

        // 1. Bisect without capping so the seam stays open for welding.
        self.bisect_plane(&BisectSettings {
            plane_origin: Vec3::ZERO,
            plane_normal,
            fill_cap: false,
            keep_positive: settings.keep_positive,
        });

        let tol = settings.weld_tolerance.max(1e-5);
        let orig_vks: Vec<VertexKey> = self.vertices.keys().collect();
        let orig_fks: Vec<_> = self.faces.keys().collect();

        let mut face_snapshots: Vec<(Vec<VertexKey>, u32)> = Vec::with_capacity(orig_fks.len());
        for fk in orig_fks {
            let vks = self.face_vertices(fk);
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            if vks.len() >= 3 {
                face_snapshots.push((vks, mat));
            }
        }

        // 2. Build mirror vertex map, reusing seam vertices within `weld_tolerance`.
        let mut mirror_map: HashMap<VertexKey, VertexKey> = HashMap::with_capacity(orig_vks.len());
        let mut welded_seam_vertices = 0;

        for vk in orig_vks {
            let Some(v) = self.vertices.get(vk).cloned() else {
                continue;
            };
            let coord = match settings.axis {
                Axis3D::X => v.position.x,
                Axis3D::Y => v.position.y,
                Axis3D::Z => v.position.z,
            };

            if coord.abs() <= tol {
                // Snap to exact symmetry plane and weld.
                if let Some(sv) = self.vertices.get_mut(vk) {
                    match settings.axis {
                        Axis3D::X => sv.position.x = 0.0,
                        Axis3D::Y => sv.position.y = 0.0,
                        Axis3D::Z => sv.position.z = 0.0,
                    }
                }
                mirror_map.insert(vk, vk);
                welded_seam_vertices += 1;
            } else {
                let mirrored_pos = match settings.axis {
                    Axis3D::X => Vec3::new(-v.position.x, v.position.y, v.position.z),
                    Axis3D::Y => Vec3::new(v.position.x, -v.position.y, v.position.z),
                    Axis3D::Z => Vec3::new(v.position.x, v.position.y, -v.position.z),
                };
                let mvk = self.add_vertex_with_uv(mirrored_pos, v.uv);
                if let Some(mv) = self.vertices.get_mut(mvk) {
                    mv.sculpt_mask = v.sculpt_mask;
                    mv.color = v.color;
                }
                mirror_map.insert(vk, mvk);
            }
        }

        // 3. Add mirrored faces with reversed winding.
        for (vks, mat) in face_snapshots {
            let rev_mirrored: Vec<VertexKey> = vks
                .iter()
                .rev()
                .filter_map(|vk| mirror_map.get(vk).copied())
                .collect();
            if rev_mirrored.len() >= 3 {
                if let Ok(mfk) = self.add_face(&rev_mirrored) {
                    if let Some(mf) = self.faces.get_mut(mfk) {
                        mf.material_id = mat;
                    }
                }
            }
        }

        self.update_normals();
        MirrorWeldResult {
            welded_seam_vertices,
            total_vertices: self.vertices.len(),
            total_faces: self.faces.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_mirror_and_weld_cube_x() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.mirror_and_weld(&MirrorWeldSettings {
            axis: Axis3D::X,
            keep_positive: true,
            weld_tolerance: 1e-3,
        });
        assert!(res.welded_seam_vertices >= 4);
        assert!(res.total_vertices >= 12);
        assert_eq!(res.total_faces, 10);
    }
}
