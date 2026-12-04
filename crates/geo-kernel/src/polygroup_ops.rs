//! Polygroup Auto-Grouping Operations (v2.34.0).
//!
//! Automatically assigns `Face::material_id` polygroups by:
//! - Normal direction clusters (6-axis box-facing polygroups, ZBrush GroupByNormals)
//! - Connected topological islands
//! - Alternating checkerboard pattern

use std::collections::{HashMap, HashSet, VecDeque};

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PolygroupMode {
    #[default]
    ByNormals,
    ByIslands,
    Checkerboard,
}

#[derive(Clone, Debug, Default)]
pub struct PolygroupResult {
    pub group_count: usize,
    pub assigned_faces: usize,
}

impl Mesh {
    /// Assigns `material_id` polygroups across all faces using `mode`.
    pub fn auto_assign_polygroups(&mut self, mode: PolygroupMode) -> PolygroupResult {
        self.update_normals();
        let fks: Vec<FaceKey> = self.faces.keys().collect();
        if fks.is_empty() {
            return PolygroupResult::default();
        }

        let mut assigned_faces = 0usize;
        let mut used_ids: HashSet<u32> = HashSet::new();

        match mode {
            PolygroupMode::ByNormals => {
                for fk in fks {
                    let Some(f) = self.faces.get_mut(fk) else {
                        continue;
                    };
                    let n = f.normal;
                    let ax = n.x.abs();
                    let ay = n.y.abs();
                    let az = n.z.abs();
                    let id = if ax >= ay && ax >= az {
                        if n.x >= 0.0 { 0 } else { 1 }
                    } else if ay >= ax && ay >= az {
                        if n.y >= 0.0 { 2 } else { 3 }
                    } else if n.z >= 0.0 {
                        4
                    } else {
                        5
                    };
                    f.material_id = id;
                    used_ids.insert(id);
                    assigned_faces += 1;
                }
            }
            PolygroupMode::ByIslands => {
                // Build vertex -> faces adjacency for connected component flood-fill.
                let mut v_to_faces: HashMap<VertexKey, Vec<FaceKey>> = HashMap::new();
                for &fk in &fks {
                    for vk in self.face_vertices(fk) {
                        v_to_faces.entry(vk).or_default().push(fk);
                    }
                }
                let mut visited: HashSet<FaceKey> = HashSet::new();
                let mut group_id = 0u32;

                for &start in &fks {
                    if visited.contains(&start) {
                        continue;
                    }
                    let mut q = VecDeque::new();
                    q.push_back(start);
                    visited.insert(start);

                    while let Some(cur) = q.pop_front() {
                        if let Some(f) = self.faces.get_mut(cur) {
                            f.material_id = group_id;
                            assigned_faces += 1;
                        }
                        for vk in self.face_vertices(cur) {
                            if let Some(nbrs) = v_to_faces.get(&vk) {
                                for &nfk in nbrs {
                                    if visited.insert(nfk) {
                                        q.push_back(nfk);
                                    }
                                }
                            }
                        }
                    }
                    used_ids.insert(group_id);
                    group_id += 1;
                }
            }
            PolygroupMode::Checkerboard => {
                for (idx, fk) in fks.into_iter().enumerate() {
                    if let Some(f) = self.faces.get_mut(fk) {
                        let id = (idx % 2) as u32;
                        f.material_id = id;
                        used_ids.insert(id);
                        assigned_faces += 1;
                    }
                }
            }
        }

        PolygroupResult {
            group_count: used_ids.len(),
            assigned_faces,
        }
    }

    /// Computes centroid of faces sharing `material_id` (useful for polygroup queries).
    #[must_use]
    pub fn polygroup_centroid(&self, group_id: u32) -> Option<Vec3> {
        let mut sum = Vec3::ZERO;
        let mut cnt = 0usize;
        for (fk, f) in &self.faces {
            if f.material_id == group_id {
                for vk in self.face_vertices(fk) {
                    if let Some(v) = self.vertices.get(vk) {
                        sum += v.position;
                        cnt += 1;
                    }
                }
            }
        }
        if cnt > 0 {
            Some(sum / cnt as f32)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_polygroup_by_normals_and_islands() {
        let mut cube = Primitives::create_cube(2.0);
        let res_n = cube.auto_assign_polygroups(PolygroupMode::ByNormals);
        assert_eq!(res_n.group_count, 6);
        assert_eq!(res_n.assigned_faces, 6);

        let res_i = cube.auto_assign_polygroups(PolygroupMode::ByIslands);
        assert_eq!(res_i.group_count, 1);
        assert_eq!(res_i.assigned_faces, 6);
        assert!(cube.polygroup_centroid(0).is_some());
    }
}
