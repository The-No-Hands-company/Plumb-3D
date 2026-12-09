//! Extended topological selection queries: Checker Deselect and Select Linked Flat.

use crate::mesh::{FaceKey, Mesh, VertexKey};
use std::collections::{HashSet, VecDeque};

impl Mesh {
    /// Returns every `nth`-skipped subset from `selected` starting at `offset` (Blender Checker Deselect).
    #[must_use]
    pub fn checker_deselect(
        &self,
        selected: &[VertexKey],
        nth: usize,
        offset: usize,
    ) -> Vec<VertexKey> {
        let step = nth.max(2);
        selected
            .iter()
            .copied()
            .enumerate()
            .filter(|(idx, vk)| {
                self.vertices.contains_key(*vk) && (idx + offset).is_multiple_of(step)
            })
            .map(|(_, vk)| vk)
            .collect()
    }

    /// Flood-fills connected faces from `start_face` whose dihedral angle is within `max_angle_rad`.
    #[must_use]
    pub fn select_linked_flat(&self, start_face: FaceKey, max_angle_rad: f32) -> Vec<FaceKey> {
        let Some(start) = self.faces.get(start_face) else {
            return Vec::new();
        };
        let cos_thresh = max_angle_rad.clamp(0.0, std::f32::consts::PI).cos();
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut result = Vec::new();

        visited.insert(start_face);
        queue.push_back((start_face, start.normal));

        while let Some((fk, ref_norm)) = queue.pop_front() {
            result.push(fk);
            let Some(face) = self.faces.get(fk) else {
                continue;
            };
            let start_he = face.half_edge;
            let mut curr = start_he;
            loop {
                let he = &self.half_edges[curr];
                let twin = &self.half_edges[he.twin];
                if let Some(nbr_fk) = twin.face {
                    if !visited.contains(&nbr_fk) {
                        if let Some(nbr_face) = self.faces.get(nbr_fk) {
                            if ref_norm.dot(nbr_face.normal) >= cos_thresh {
                                visited.insert(nbr_fk);
                                queue.push_back((nbr_fk, nbr_face.normal));
                            }
                        }
                    }
                }
                curr = he.next;
                if curr == start_he {
                    break;
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use crate::primitives::Primitives;

    #[test]
    fn test_checker_deselect_when_cube_verts_should_keep_every_second() {
        let cube = Primitives::create_cube(1.0);
        let all: Vec<_> = cube.vertices.keys().collect();
        let kept = cube.checker_deselect(&all, 2, 0);
        assert_eq!(kept.len(), all.len() / 2);
    }

    #[test]
    fn test_select_linked_flat_when_cube_face_should_select_single_planar_side() {
        let mut cube = Primitives::create_cube(1.0);
        cube.update_normals();
        let fk = cube.faces.keys().next().expect("face");
        let flat = cube.select_linked_flat(fk, 0.05);
        assert_eq!(flat.len(), 1);
    }
}
