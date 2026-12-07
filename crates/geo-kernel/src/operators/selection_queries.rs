use crate::mesh::{EdgeKey, FaceKey, Mesh, VertexKey};
use core_math::Vec3;
use std::collections::HashMap;

impl Mesh {
    /// Returns all edges that are shared by 3 or more faces (non-manifold) or have no twin/face.
    #[must_use]
    pub fn select_non_manifold_edges(&self) -> Vec<EdgeKey> {
        let mut pair_counts: HashMap<(VertexKey, VertexKey), usize> =
            HashMap::with_capacity(self.edges.len());
        for edge in self.edges.values() {
            if let Some(he) = self.half_edges.get(edge.half_edge) {
                let key = if he.origin < he.target {
                    (he.origin, he.target)
                } else {
                    (he.target, he.origin)
                };
                *pair_counts.entry(key).or_insert(0) += 1;
            }
        }

        let mut result = Vec::new();
        for (ek, edge) in &self.edges {
            let Some(he) = self.half_edges.get(edge.half_edge) else {
                continue;
            };
            let key = if he.origin < he.target {
                (he.origin, he.target)
            } else {
                (he.target, he.origin)
            };
            if pair_counts.get(&key).copied().unwrap_or(0) > 1 {
                result.push(ek);
                continue;
            }
            if self.half_edges.get(he.twin).is_none() && he.face.is_none() {
                result.push(ek);
            }
        }
        result
    }

    /// Returns all open boundary edges (either half-edge or its twin has no face).
    #[must_use]
    pub fn select_boundary_edges(&self) -> Vec<EdgeKey> {
        let mut result = Vec::new();
        for (ek, edge) in &self.edges {
            let Some(he) = self.half_edges.get(edge.half_edge) else {
                continue;
            };
            let twin_no_face = self
                .half_edges
                .get(he.twin)
                .is_none_or(|t| t.face.is_none());
            if he.face.is_none() || twin_no_face {
                result.push(ek);
            }
        }
        result
    }

    /// Returns all faces with more than 4 vertices (N-gons).
    #[must_use]
    pub fn select_ngon_faces(&self) -> Vec<FaceKey> {
        let mut result = Vec::new();
        for fk in self.faces.keys() {
            if self.face_vertices(fk).len() > 4 {
                result.push(fk);
            }
        }
        result
    }

    /// Returns all vertices with at least `min_valence` incident edges (e.g. `5` for >4-poles).
    #[must_use]
    pub fn select_pole_vertices(&self, min_valence: usize) -> Vec<VertexKey> {
        let mut valence: HashMap<VertexKey, usize> = HashMap::with_capacity(self.vertices.len());
        for edge in self.edges.values() {
            if let Some(he) = self.half_edges.get(edge.half_edge) {
                *valence.entry(he.origin).or_insert(0) += 1;
                *valence.entry(he.target).or_insert(0) += 1;
            }
        }
        valence
            .into_iter()
            .filter_map(|(vk, count)| if count >= min_valence { Some(vk) } else { None })
            .collect()
    }

    /// Returns all faces whose normal is within `max_angle_deg` of `seed`'s normal.
    #[must_use]
    pub fn select_similar_normal_faces(&self, seed: FaceKey, max_angle_deg: f32) -> Vec<FaceKey> {
        let Some(seed_face) = self.faces.get(seed) else {
            return Vec::new();
        };
        let seed_n = seed_face.normal.normalize_or_zero();
        if seed_n == Vec3::ZERO {
            return vec![seed];
        }
        let cos_thresh = max_angle_deg.clamp(0.0, 180.0).to_radians().cos();
        let mut result = Vec::new();
        for (fk, face) in &self.faces {
            let n = face.normal.normalize_or_zero();
            if n.dot(seed_n) >= cos_thresh {
                result.push(fk);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Primitives;

    #[test]
    fn test_select_boundary_edges_when_plane_should_find_outer_edges() {
        let plane = Primitives::create_plane(2.0, 2.0, 1, 1);
        let boundary = plane.select_boundary_edges();
        assert_eq!(boundary.len(), 4);
    }

    #[test]
    fn test_select_ngon_faces_when_pentagon_should_return_it() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(Vec3::new(1.2, 0.0, 1.0));
        let v3 = mesh.add_vertex(Vec3::new(0.5, 0.0, 1.6));
        let v4 = mesh.add_vertex(Vec3::new(-0.2, 0.0, 1.0));
        let fk = mesh.add_face(&[v0, v1, v2, v3, v4]).expect("pentagon");
        assert_eq!(mesh.select_ngon_faces(), vec![fk]);
    }

    #[test]
    fn test_select_similar_normal_faces_when_cube_should_match_seed_face() {
        let cube = Primitives::create_cube(1.0);
        let seed = cube.faces.keys().next().expect("face");
        let matched = cube.select_similar_normal_faces(seed, 5.0);
        assert_eq!(matched, vec![seed]);
    }
}
