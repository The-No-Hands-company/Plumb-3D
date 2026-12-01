//! Polygroup Panel Loops Extruder (v2.31.0).
//!
//! Separates faces by `material_id` polygroup, insets/extrudes each panel
//! outward along its average normal, and stitches crisp recessed panel seams
//! between adjacent polygroups (ZBrush Panel Loops).

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct PanelLoopSettings {
    /// Extrusion height of each panel in world units.
    pub thickness: f32,
    /// Inset/bevel gap factor in [0.0, 0.45] toward each panel centroid.
    pub bevel_inset: f32,
}

impl Default for PanelLoopSettings {
    fn default() -> Self {
        Self {
            thickness: 0.08,
            bevel_inset: 0.12,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PanelLoopResult {
    pub panel_count: usize,
    pub extruded_faces: usize,
    pub seam_faces: usize,
}

impl Mesh {
    /// Converts polygroup (`material_id`) regions into raised, beveled panel loops.
    pub fn apply_panel_loops(&mut self, settings: &PanelLoopSettings) -> PanelLoopResult {
        self.update_normals();
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        if fks.is_empty() {
            return PanelLoopResult::default();
        }

        // Group faces by material_id.
        let mut groups: HashMap<u32, Vec<FaceKey>> = HashMap::new();
        for &fk in &fks {
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            groups.entry(mat).or_default().push(fk);
        }

        let inset = settings.bevel_inset.clamp(0.0, 0.45);
        let thick = settings.thickness;
        let mut extruded_faces = 0;
        let mut seam_faces = 0;

        for (mat_id, group_fks) in &groups {
            // Snapshot vertices of each face in this group, then delete originals so
            // base edges are free for side bevel seam quads.
            let mut snapshots: Vec<(Vec<VertexKey>, Vec<Vec3>, Vec<Vec3>)> =
                Vec::with_capacity(group_fks.len());
            for &fk in group_fks {
                let vks = self.face_vertices(fk);
                if vks.len() >= 3 {
                    let pos: Vec<Vec3> = vks
                        .iter()
                        .map(|&vk| self.vertices.get(vk).map_or(Vec3::ZERO, |v| v.position))
                        .collect();
                    let nrm: Vec<Vec3> = vks
                        .iter()
                        .map(|&vk| self.vertices.get(vk).map_or(Vec3::Y, |v| v.normal))
                        .collect();
                    snapshots.push((vks, pos, nrm));
                }
            }
            for &fk in group_fks {
                self.delete_face(fk);
            }

            for (vks, pos_list, nrm_list) in snapshots {
                let n = vks.len();
                let mut centroid = Vec3::ZERO;
                let mut avg_norm = Vec3::ZERO;
                for i in 0..n {
                    centroid += pos_list[i];
                    avg_norm += nrm_list[i];
                }
                centroid /= n as f32;
                let dir = avg_norm.normalize_or_zero();

                let mut top_vks = Vec::with_capacity(n);
                for &vk in &vks {
                    let Some(v) = self.vertices.get(vk).cloned() else {
                        continue;
                    };
                    let inset_p = v.position.lerp(centroid, inset) + dir * thick;
                    let tvk = self.add_vertex_with_uv(inset_p, v.uv);
                    if let Some(tv) = self.vertices.get_mut(tvk) {
                        tv.sculpt_mask = v.sculpt_mask;
                        tv.color = v.color;
                    }
                    top_vks.push(tvk);
                }

                if top_vks.len() == n {
                    // Add top cap face and side bevel quads.
                    if let Ok(tfk) = self.add_face(&top_vks) {
                        if let Some(tf) = self.faces.get_mut(tfk) {
                            tf.material_id = *mat_id;
                        }
                        extruded_faces += 1;
                    }
                    for i in 0..n {
                        let b0 = vks[i];
                        let b1 = vks[(i + 1) % n];
                        let t1 = top_vks[(i + 1) % n];
                        let t0 = top_vks[i];
                        if let Ok(sfk) = self.add_face(&[b0, b1, t1, t0]) {
                            if let Some(sf) = self.faces.get_mut(sfk) {
                                sf.material_id = *mat_id;
                            }
                            seam_faces += 1;
                        }
                    }
                }
            }
        }

        self.update_normals();
        PanelLoopResult {
            panel_count: groups.len(),
            extruded_faces,
            seam_faces,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_panel_loops_on_cube() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.apply_panel_loops(&PanelLoopSettings::default());
        assert_eq!(res.panel_count, 1);
        assert_eq!(res.extruded_faces, 6);
        assert_eq!(res.seam_faces, 24);
        assert_eq!(cube.faces.len(), 30);
    }
}
