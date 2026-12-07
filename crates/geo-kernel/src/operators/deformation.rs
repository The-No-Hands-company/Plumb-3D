use crate::mesh::{EdgeKey, Mesh, MeshError, VertexKey};
use core_math::Vec3;
use std::collections::{HashMap, HashSet};

impl Mesh {
    #[must_use = "handle or propagate the result"]
    pub fn slide_edges(&mut self, edges: &[EdgeKey], factor: f32) -> Result<(), MeshError> {
        let edge_set: HashSet<EdgeKey> = edges.iter().copied().collect();
        if edge_set.is_empty() || factor.abs() < 1e-5 {
            return Ok(());
        }

        // Collect all vertices belonging to selected edges
        let mut sliding_verts = HashSet::new();
        for &ek in &edge_set {
            if let Some(edge) = self.edges.get(ek) {
                let he = &self.half_edges[edge.half_edge];
                sliding_verts.insert(he.origin);
                sliding_verts.insert(he.target);
            }
        }

        let vert_list: Vec<VertexKey> = sliding_verts.into_iter().collect();
        self.slide_vertices_internal(&vert_list, &edge_set, factor)
    }

    /// Slides selected vertices along their incident edges by `factor` in [-1.0, 1.0].
    #[must_use = "handle or propagate the result"]
    pub fn slide_vertices(&mut self, vertices: &[VertexKey], factor: f32) -> Result<(), MeshError> {
        let empty_edge_set = HashSet::new();
        self.slide_vertices_internal(vertices, &empty_edge_set, factor)
    }

    fn slide_vertices_internal(
        &mut self,
        vertices: &[VertexKey],
        excluded_edges: &HashSet<EdgeKey>,
        factor: f32,
    ) -> Result<(), MeshError> {
        let t = factor.clamp(-0.99, 0.99);
        if t.abs() < 1e-5 {
            return Ok(());
        }

        let mut displacements: HashMap<VertexKey, (Vec3, core_math::Vec2)> = HashMap::new();

        for &vk in vertices {
            if let Some(v) = self.vertices.get(vk) {
                let mut rail_neighbors = Vec::new();
                for &he_k in &v.half_edges {
                    let he = &self.half_edges[he_k];
                    let ek = he.edge;
                    if !excluded_edges.contains(&ek) {
                        let target_vk = if he.origin == vk {
                            he.target
                        } else {
                            he.origin
                        };
                        if target_vk != vk && !rail_neighbors.contains(&target_vk) {
                            rail_neighbors.push(target_vk);
                        }
                    }
                }

                if rail_neighbors.is_empty() {
                    continue;
                }

                // Determine transverse reference direction across the sliding edge loop
                let mut loop_tangent = Vec3::ZERO;
                for &he_k in &v.half_edges {
                    let he = &self.half_edges[he_k];
                    if excluded_edges.contains(&he.edge) {
                        let other_vk = if he.origin == vk {
                            he.target
                        } else {
                            he.origin
                        };
                        if let Some(other_v) = self.vertices.get(other_vk) {
                            let dir = (other_v.position - v.position).normalize_or_zero();
                            if loop_tangent == Vec3::ZERO {
                                loop_tangent = dir;
                            } else {
                                loop_tangent = (loop_tangent - dir).normalize_or_zero();
                            }
                        }
                    }
                }

                let transverse = v.normal.cross(loop_tangent).normalize_or_zero();

                // Select target neighbor consistently aligned with the transverse direction
                let target_neighbor = if rail_neighbors.len() >= 2
                    && transverse.length_squared() > 1e-4
                {
                    if t >= 0.0 {
                        rail_neighbors
                            .iter()
                            .copied()
                            .max_by(|&a, &b| {
                                let da = (self.vertices[a].position - v.position).dot(transverse);
                                let db = (self.vertices[b].position - v.position).dot(transverse);
                                da.total_cmp(&db)
                            })
                            .unwrap_or(rail_neighbors[0])
                    } else {
                        rail_neighbors
                            .iter()
                            .copied()
                            .min_by(|&a, &b| {
                                let da = (self.vertices[a].position - v.position).dot(transverse);
                                let db = (self.vertices[b].position - v.position).dot(transverse);
                                da.total_cmp(&db)
                            })
                            .unwrap_or(rail_neighbors[0])
                    }
                } else if rail_neighbors.len() >= 2 {
                    if t >= 0.0 {
                        rail_neighbors[0]
                    } else {
                        rail_neighbors[1]
                    }
                } else {
                    rail_neighbors[0]
                };

                let pos_target = self.vertices[target_neighbor].position;
                let uv_target = self.vertices[target_neighbor].uv;
                let alpha = t.abs();
                let new_pos = v.position + (pos_target - v.position) * alpha;
                let new_uv = v.uv + (uv_target - v.uv) * alpha;
                displacements.insert(vk, (new_pos, new_uv));
            }
        }

        for (vk, (new_pos, new_uv)) in displacements {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = new_pos;
                v.uv = new_uv;
            }
        }

        self.update_normals();
        Ok(())
    }

    /// Displaces vertices along their computed vertex normals by `offset` (Blender Alt+S Shrink/Fatten).
    #[must_use = "handle or propagate the result"]
    pub fn shrink_fatten(&mut self, vertices: &[VertexKey], offset: f32) -> Result<(), MeshError> {
        if offset.abs() < 1e-7 || vertices.is_empty() {
            return Ok(());
        }

        for &vk in vertices {
            if let Some(v) = self.vertices.get_mut(vk) {
                let n = v.normal.normalize_or_zero();
                v.position += n * offset;
            } else {
                return Err(MeshError::InvalidVertex(vk));
            }
        }

        self.update_normals();
        Ok(())
    }

    /// Applies Laplacian umbrella relaxation/smoothing on selected vertices (Laplacian Relax).
    /// `factor`: blend factor towards the centroid of 1-ring neighbors (typically 0.1 - 0.5).
    /// `iterations`: number of smoothing passes.
    #[must_use = "handle or propagate the result"]
    pub fn relax_vertices(
        &mut self,
        vertices: &[VertexKey],
        iterations: usize,
        factor: f32,
    ) -> Result<(), MeshError> {
        if vertices.is_empty() || iterations == 0 || factor.abs() < 1e-6 {
            return Ok(());
        }

        for _ in 0..iterations {
            let mut new_positions = Vec::with_capacity(vertices.len());

            for &vk in vertices {
                let v = self.vertices.get(vk).ok_or(MeshError::InvalidVertex(vk))?;
                let neighbors = self.vertex_neighbors(vk);
                if neighbors.is_empty() {
                    continue;
                }

                let mut neighbor_sum = Vec3::ZERO;
                for &n_key in &neighbors {
                    neighbor_sum += self.vertices[n_key].position;
                }
                let centroid = neighbor_sum / (neighbors.len() as f32);
                let relaxed = v.position + (centroid - v.position) * factor.clamp(0.0, 1.0);
                new_positions.push((vk, relaxed));
            }

            for (vk, new_pos) in new_positions {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = new_pos;
                }
            }
        }

        self.update_normals();
        Ok(())
    }

    /// Projects `vertices` toward a sphere centered at their centroid (`factor` in `0.0..=1.0`).
    #[must_use = "handle or propagate the result"]
    pub fn to_sphere(&mut self, vertices: &[VertexKey], factor: f32) -> Result<(), MeshError> {
        if vertices.is_empty() || !factor.is_finite() {
            return Ok(());
        }
        let t = factor.clamp(0.0, 1.0);
        let mut center = Vec3::ZERO;
        let mut count = 0usize;
        for &vk in vertices {
            if let Some(v) = self.vertices.get(vk) {
                center += v.position;
                count += 1;
            }
        }
        if count < 2 {
            return Ok(());
        }
        center /= count as f32;

        let mut avg_radius = 0.0_f32;
        for &vk in vertices {
            if let Some(v) = self.vertices.get(vk) {
                avg_radius += (v.position - center).length();
            }
        }
        avg_radius /= count as f32;
        if avg_radius < 1e-6 {
            return Ok(());
        }

        for &vk in vertices {
            if let Some(v) = self.vertices.get_mut(vk) {
                let dir = (v.position - center).normalize_or_zero();
                if dir != Vec3::ZERO {
                    let target = center + dir * avg_radius;
                    v.position = v.position.lerp(target, t);
                }
            }
        }
        self.update_normals();
        Ok(())
    }

    /// Flattens `vertices` onto their centroid plane along `axis` (`Some(0/1/2)` for X/Y/Z, or `None` for average normal).
    #[must_use = "handle or propagate the result"]
    pub fn flatten_vertices(
        &mut self,
        vertices: &[VertexKey],
        axis: Option<usize>,
    ) -> Result<(), MeshError> {
        if vertices.len() < 2 {
            return Ok(());
        }
        let mut center = Vec3::ZERO;
        let mut avg_normal = Vec3::ZERO;
        let mut count = 0usize;
        for &vk in vertices {
            if let Some(v) = self.vertices.get(vk) {
                center += v.position;
                avg_normal += v.normal;
                count += 1;
            }
        }
        if count < 2 {
            return Ok(());
        }
        center /= count as f32;

        let plane_normal = match axis {
            Some(0) => Vec3::X,
            Some(1) => Vec3::Y,
            Some(2) => Vec3::Z,
            _ => {
                let n = avg_normal.normalize_or_zero();
                if n == Vec3::ZERO {
                    Vec3::Y
                } else {
                    n
                }
            }
        };

        for &vk in vertices {
            if let Some(v) = self.vertices.get_mut(vk) {
                let d = (v.position - center).dot(plane_normal);
                v.position -= plane_normal * d;
            }
        }
        self.update_normals();
        Ok(())
    }

    /// Deterministically jitters `vertices` by up to `amplitude` meters using a hash of `(index, seed)`.
    #[must_use = "handle or propagate the result"]
    pub fn randomize_vertices(
        &mut self,
        vertices: &[VertexKey],
        amplitude: f32,
        seed: u64,
    ) -> Result<(), MeshError> {
        if vertices.is_empty() || !amplitude.is_finite() || amplitude == 0.0 {
            return Ok(());
        }
        for (i, &vk) in vertices.iter().enumerate() {
            if let Some(v) = self.vertices.get_mut(vk) {
                let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed;
                let mut next_f = || {
                    h = h.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    let u = ((h >> 33) as f32) / (u32::MAX as f32);
                    u * 2.0 - 1.0
                };
                let delta = Vec3::new(next_f(), next_f(), next_f()) * amplitude;
                if delta.is_finite() {
                    v.position += delta;
                }
            }
        }
        self.update_normals();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::Primitives;

    #[test]
    fn test_to_sphere_when_cube_should_equalize_vertex_radii() {
        let mut cube = Primitives::create_cube(2.0);
        let verts: Vec<_> = cube.vertices.keys().collect();
        cube.to_sphere(&verts, 1.0).expect("to_sphere");
        let radii: Vec<f32> = cube.vertices.values().map(|v| v.position.length()).collect();
        let first = radii[0];
        for r in radii {
            assert!((r - first).abs() < 1e-4);
        }
    }

    #[test]
    fn test_flatten_vertices_when_y_axis_should_coplanarize_y() {
        let mut cube = Primitives::create_cube(2.0);
        let verts: Vec<_> = cube.vertices.keys().collect();
        cube.flatten_vertices(&verts, Some(1)).expect("flatten Y");
        for v in cube.vertices.values() {
            assert!(v.position.y.abs() < 1e-4);
        }
    }
}
