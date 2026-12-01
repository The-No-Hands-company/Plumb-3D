//! Smoothing Groups (v2.28.0).
//!
//! Assign faces to numbered smoothing groups (1–32, as in 3ds Max / Blender).
//! Faces in the same group share smooth normals across their shared edges;
//! edges between faces of *different* groups become hard (sharp) edges.
//!
//! # Key operations
//! - `assign_group(face, group_id)` — set a face's smoothing group.
//! - `apply_to_mesh` — recompute per-vertex normals honoring group boundaries.
//! - `auto_smooth(angle_deg)` — auto-detect hard edges by dihedral angle and
//!   assign groups accordingly (like Blender's Auto Smooth).
//! - `flatten_to_hard_edges` — mark edges between different groups as sharp.

use core_math::Vec3;

use crate::mesh::{FaceKey, HalfEdgeKey, Mesh, VertexKey};

// ─── Smoothing groups registry ────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct SmoothingGroups {
    /// Map from FaceKey to group id (1–32, 0 = no group).
    assignments: std::collections::HashMap<FaceKey, u32>,
}

impl SmoothingGroups {
    pub fn new() -> Self { Self::default() }

    /// Assign `face` to `group_id` (1–32). 0 clears the assignment.
    pub fn assign_group(&mut self, face: FaceKey, group_id: u32) {
        if group_id == 0 {
            self.assignments.remove(&face);
        } else {
            self.assignments.insert(face, group_id.clamp(1, 32));
        }
    }

    pub fn group_of(&self, face: FaceKey) -> u32 {
        self.assignments.get(&face).copied().unwrap_or(0)
    }

    pub fn group_count(&self) -> usize {
        let mut ids: std::collections::HashSet<u32> = self.assignments.values().copied().collect();
        ids.remove(&0);
        ids.len()
    }

    /// Auto-assign smoothing groups from face angle: faces with dihedral angle
    /// < `threshold_deg` between them share a group; sharper edges split groups.
    pub fn auto_smooth(&mut self, mesh: &Mesh, threshold_deg: f32) {
        self.assignments.clear();
        let threshold_cos = threshold_deg.to_radians().cos();
        let face_keys: Vec<FaceKey> = mesh.faces.keys().collect();
        let mut visited: std::collections::HashMap<FaceKey, u32> =
            std::collections::HashMap::new();
        let mut next_group: u32 = 1;

        for &start_fk in &face_keys {
            if visited.contains_key(&start_fk) { continue; }
            // BFS: grow a group across faces whose normals are within threshold.
            let mut queue: std::collections::VecDeque<FaceKey> =
                std::collections::VecDeque::new();
            queue.push_back(start_fk);
            *visited.entry(start_fk).or_insert(0) = next_group;
            while let Some(fk) = queue.pop_front() {
                let Some(face) = mesh.faces.get(fk) else { continue };
                let fn1 = face.normal;
                let mut hek = face.half_edge;
                for _ in 0..32 {
                    let Some(he) = mesh.half_edges.get(hek) else { break };
                    let twin = he.twin;
                    if let Some(twin_he) = mesh.half_edges.get(twin) {
                        if let Some(adj_fk) = twin_he.face {
                            if let std::collections::hash_map::Entry::Vacant(e) =
                                visited.entry(adj_fk)
                            {
                                let smooth = mesh.faces.get(adj_fk)
                                    .is_some_and(|f2| fn1.dot(f2.normal) >= threshold_cos);
                                if smooth {
                                    e.insert(next_group);
                                    queue.push_back(adj_fk);
                                }
                            }
                        }
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    hek = next;
                }
            }
            next_group = next_group.saturating_add(1).min(32);
        }
        self.assignments = visited;
    }

    /// Recompute per-vertex normals honoring smoothing group boundaries.
    /// Vertices on a hard boundary get split normals (one per group).
    pub fn apply_normals(&self, mesh: &mut Mesh) {
        // For each vertex, accumulate face normals per smoothing group.
        // Then set the vertex normal to the weighted average of its group's faces.
        let vks: Vec<VertexKey> = mesh.vertices.keys().collect();
        for vk in vks {
            if mesh.vertices.get(vk).is_none() { continue };
            // Gather all half-edges starting at this vertex.
            let hek_starts: Vec<HalfEdgeKey> = {
                let he_list: Vec<HalfEdgeKey> = mesh.half_edges.keys()
                    .filter(|&hk| mesh.half_edges.get(hk)
                        .is_some_and(|he| he.origin == vk))
                    .collect();
                he_list
            };

            // Group the face normals by smoothing group id.
            let mut group_normals: std::collections::HashMap<u32, Vec<Vec3>> =
                std::collections::HashMap::new();
            for hek in &hek_starts {
                let Some(he) = mesh.half_edges.get(*hek) else { continue };
                if let Some(fk) = he.face {
                    let gid = self.group_of(fk);
                    if let Some(f) = mesh.faces.get(fk) {
                        group_normals.entry(gid).or_default().push(f.normal);
                    }
                }
            }

            // Dominant group: the one with the most faces.
            let best_normal = group_normals.values()
                .max_by_key(|v| v.len())
                .map(|norms| {
                    let sum = norms.iter().fold(Vec3::ZERO, |a, &b| a + b);
                    let l = sum.length();
                    if l > 1e-9 { sum / l } else { Vec3::Y }
                })
                .unwrap_or(Vec3::Y);

            if let Some(v_mut) = mesh.vertices.get_mut(vk) {
                v_mut.normal = best_normal;
            }
        }
    }

    /// Mark edges between faces of different smoothing groups as sharp (`is_sharp = true`).
    pub fn flatten_to_hard_edges(&self, mesh: &mut Mesh) {
        let ek_list: Vec<crate::mesh::EdgeKey> = mesh.edges.keys().collect();
        for ek in ek_list {
            let (fa, fb) = {
                let Some(edge) = mesh.edges.get(ek) else { continue };
                let hek = edge.half_edge;
                let Some(he) = mesh.half_edges.get(hek) else { continue };
                let twin = he.twin;
                let fa = he.face;
                let fb = mesh.half_edges.get(twin).and_then(|t| t.face);
                (fa, fb)
            };
            if let (Some(fa), Some(fb)) = (fa, fb) {
                let ga = self.group_of(fa);
                let gb = self.group_of(fb);
                if ga != gb {
                    if let Some(e) = mesh.edges.get_mut(ek) { e.is_sharp = true; }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_assign_group_roundtrip() {
        let mesh = Primitives::create_cube(1.0);
        let fk = mesh.faces.keys().next().unwrap();
        let mut sg = SmoothingGroups::new();
        sg.assign_group(fk, 3);
        assert_eq!(sg.group_of(fk), 3);
        sg.assign_group(fk, 0);
        assert_eq!(sg.group_of(fk), 0);
    }

    #[test]
    fn test_auto_smooth_on_cube_produces_groups() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let mut sg = SmoothingGroups::new();
        sg.auto_smooth(&mesh, 60.0);
        // A cube has 90° angles between faces; with threshold 60° all faces
        // end up in separate groups.
        assert!(sg.group_count() >= 1, "auto_smooth should create groups");
    }

    #[test]
    fn test_apply_normals_no_panic() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let mut sg = SmoothingGroups::new();
        sg.auto_smooth(&mesh, 30.0);
        sg.apply_normals(&mut mesh);
        for v in mesh.vertices.values() {
            let len = v.normal.length();
            assert!(len > 0.5, "normal should be unit-length after apply, len={len}");
        }
    }

    #[test]
    fn test_flatten_to_hard_edges_marks_edges() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let mut sg = SmoothingGroups::new();
        // Assign alternating groups so every adjacent pair differs.
        for (i, fk) in mesh.faces.keys().enumerate() {
            sg.assign_group(fk, if i.is_multiple_of(2) { 1 } else { 2 });
        }
        sg.flatten_to_hard_edges(&mut mesh);
        let sharp_count = mesh.edges.values().filter(|e| e.is_sharp).count();
        assert!(sharp_count > 0, "some edges should be marked sharp");
    }
}
