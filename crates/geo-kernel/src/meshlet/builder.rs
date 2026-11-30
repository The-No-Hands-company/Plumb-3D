use super::types::{Meshlet, MeshletClusterMesh};
use crate::mesh::Mesh;
use core_math::Vec3;
use std::collections::{HashMap, HashSet};

/// Configuration parameters for meshlet partitioning
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshletConfig {
    /// Maximum number of unique vertices per cluster (Nanite/DirectX 12 mesh shader standard: 64)
    pub max_vertices: usize,
    /// Maximum number of micro-triangles per cluster (Nanite/DirectX 12 mesh shader standard: 128)
    pub max_triangles: usize,
}

impl Default for MeshletConfig {
    fn default() -> Self {
        Self {
            max_vertices: 64,
            max_triangles: 128,
        }
    }
}

/// Meshlet cluster builder producing localized clusters with bounding spheres and normal cones
pub struct MeshletBuilder;

impl MeshletBuilder {
    /// Builds a `MeshletClusterMesh` from a 2-manifold BMesh
    pub fn build_from_mesh(mesh: &Mesh, config: MeshletConfig) -> MeshletClusterMesh {
        let (positions, triangles) = Self::extract_triangles(mesh);
        Self::build_from_triangles(&positions, &triangles, config)
    }

    /// Builds a `MeshletClusterMesh` from raw flat vertex positions and indexed triangle indices
    pub fn build_from_triangles(
        positions: &[Vec3],
        triangles: &[[u32; 3]],
        config: MeshletConfig,
    ) -> MeshletClusterMesh {
        if triangles.is_empty() || positions.is_empty() {
            return MeshletClusterMesh::new();
        }

        let max_v = config.max_vertices.clamp(8, 256);
        let max_t = config.max_triangles.clamp(8, 512);

        // Precompute triangle normals and centroids
        let mut face_normals = Vec::with_capacity(triangles.len());
        let mut face_centroids = Vec::with_capacity(triangles.len());
        for t in triangles {
            let p0 = positions[t[0] as usize];
            let p1 = positions[t[1] as usize];
            let p2 = positions[t[2] as usize];
            let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
            let c = (p0 + p1 + p2) * (1.0 / 3.0);
            face_normals.push(if n.length_squared() > 1e-6 {
                n
            } else {
                Vec3::Y
            });
            face_centroids.push(c);
        }

        // Build vertex-to-triangle adjacency for greedy topological clustering
        let mut v_to_tri: HashMap<u32, Vec<usize>> = HashMap::new();
        for (tri_idx, t) in triangles.iter().enumerate() {
            for &v in t {
                v_to_tri.entry(v).or_default().push(tri_idx);
            }
        }

        let mut visited = vec![false; triangles.len()];
        let mut meshlets = Vec::new();

        for start_tri in 0..triangles.len() {
            if visited[start_tri] {
                continue;
            }

            let mut cluster_triangles: Vec<usize> = Vec::new();
            let mut unique_vertices: HashSet<u32> = HashSet::new();
            let mut candidates: Vec<usize> = vec![start_tri];

            while let Some(tri_idx) = candidates.pop() {
                if visited[tri_idx] {
                    continue;
                }

                let t = triangles[tri_idx];
                // Check if adding this triangle exceeds max vertices or max triangles
                let mut added_verts = 0;
                for &v in &t {
                    if !unique_vertices.contains(&v) {
                        added_verts += 1;
                    }
                }

                if unique_vertices.len() + added_verts > max_v || cluster_triangles.len() >= max_t {
                    continue;
                }

                // Accept triangle into current cluster
                visited[tri_idx] = true;
                cluster_triangles.push(tri_idx);
                for &v in &t {
                    unique_vertices.insert(v);
                }

                // Add adjacent neighbor triangles that share vertices
                for &v in &t {
                    if let Some(adj) = v_to_tri.get(&v) {
                        for &adj_tri in adj {
                            if !visited[adj_tri] {
                                candidates.push(adj_tri);
                            }
                        }
                    }
                }

                if cluster_triangles.len() >= max_t || unique_vertices.len() >= max_v {
                    break;
                }
            }

            if cluster_triangles.is_empty() {
                continue;
            }

            // Assemble Meshlet struct
            let meshlet =
                Self::create_meshlet(positions, triangles, &cluster_triangles, &face_normals);
            meshlets.push(meshlet);
        }

        MeshletClusterMesh {
            meshlets,
            total_triangles: triangles.len(),
            total_vertices: positions.len(),
        }
    }

    fn create_meshlet(
        positions: &[Vec3],
        all_triangles: &[[u32; 3]],
        cluster_triangle_indices: &[usize],
        face_normals: &[Vec3],
    ) -> Meshlet {
        let mut vert_map: HashMap<u32, u8> = HashMap::new();
        let mut vertices: Vec<u32> = Vec::new();
        let mut micro_triangles: Vec<[u8; 3]> = Vec::with_capacity(cluster_triangle_indices.len());

        let mut sum_normal = Vec3::ZERO;
        let mut cluster_positions = Vec::new();

        for &tri_idx in cluster_triangle_indices {
            let t = all_triangles[tri_idx];
            let mut local_t = [0u8; 3];

            for (i, &g_v) in t.iter().enumerate() {
                let local_idx = *vert_map.entry(g_v).or_insert_with(|| {
                    let next_id = vertices.len() as u8;
                    vertices.push(g_v);
                    cluster_positions.push(positions[g_v as usize]);
                    next_id
                });
                local_t[i] = local_idx;
            }

            micro_triangles.push(local_t);
            sum_normal += face_normals[tri_idx];
        }

        // Bounding Sphere: Centroid + Max Euclidean Distance
        let mut center = Vec3::ZERO;
        for &p in &cluster_positions {
            center += p;
        }
        if !cluster_positions.is_empty() {
            center *= 1.0 / cluster_positions.len() as f32;
        }

        let mut radius: f32 = 0.0;
        for &p in &cluster_positions {
            radius = radius.max((p - center).length());
        }

        // Normal Cone: Normalized Average Normal + Minimum Dot Product Cutoff
        let cone_axis = if sum_normal.length_squared() > 1e-6 {
            sum_normal.normalize()
        } else {
            Vec3::Y
        };

        let mut min_dot: f32 = 1.0;
        for &tri_idx in cluster_triangle_indices {
            let n = face_normals[tri_idx];
            min_dot = min_dot.min(cone_axis.dot(n));
        }

        Meshlet {
            vertices,
            triangles: micro_triangles,
            bounding_sphere: ([center.x, center.y, center.z], radius),
            normal_cone: (
                [cone_axis.x, cone_axis.y, cone_axis.z],
                min_dot.clamp(-1.0, 1.0),
            ),
        }
    }

    /// Extracts triangulated positions and index triplets from a Mesh
    pub fn extract_triangles(mesh: &Mesh) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let mut positions = Vec::with_capacity(mesh.vertices.len());
        let mut key_to_idx = HashMap::new();

        for (vk, v) in &mesh.vertices {
            key_to_idx.insert(vk, positions.len() as u32);
            positions.push(v.position);
        }

        let mut triangles = Vec::new();
        for fk in mesh.faces.keys() {
            let fverts = mesh.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            // Fan triangulation for convex polygons
            let v0 = key_to_idx[&fverts[0]];
            for i in 1..(fverts.len() - 1) {
                let v1 = key_to_idx[&fverts[i]];
                let v2 = key_to_idx[&fverts[i + 1]];
                triangles.push([v0, v1, v2]);
            }
        }

        (positions, triangles)
    }
}
