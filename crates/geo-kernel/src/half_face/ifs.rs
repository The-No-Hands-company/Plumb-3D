use crate::mesh::Mesh;
use core_math::{Vec2, Vec3};
use std::collections::HashMap;

/// High-throughput Structure-of-Arrays Indexed Face Set (IFS) with lazy adjacency caches
#[derive(Debug, Clone, Default)]
pub struct IndexedFaceSet {
    /// Contiguous vertex positions (flat array)
    pub positions: Vec<Vec3>,
    /// Contiguous per-vertex or per-corner normals
    pub normals: Vec<Vec3>,
    /// Contiguous UV coordinates
    pub uvs: Vec<Vec2>,
    /// Flattened face vertex indices
    pub indices: Vec<u32>,
    /// Prefix sum offsets indicating the starting index of each polygon face
    pub face_offsets: Vec<u32>,
}

/// Lazy adjacency cache computed on demand for topological queries on an IndexedFaceSet
#[derive(Debug, Clone, Default)]
pub struct IfsAdjacencyCache {
    /// Maps each vertex index to the list of incident face indices
    pub vertex_to_faces: Vec<Vec<u32>>,
    /// Maps each face index to its adjacent neighboring face indices
    pub face_to_faces: Vec<Vec<u32>>,
}

impl IndexedFaceSet {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            face_offsets: vec![0],
        }
    }

    /// Builds an `IndexedFaceSet` directly from a 2-manifold BMesh
    pub fn from_bmesh(mesh: &Mesh) -> Self {
        let mut positions = Vec::with_capacity(mesh.vertices.len());
        let mut key_to_idx = HashMap::new();

        for (vk, v) in &mesh.vertices {
            key_to_idx.insert(vk, positions.len() as u32);
            positions.push(v.position);
        }

        let mut indices = Vec::new();
        let mut face_offsets = Vec::with_capacity(mesh.faces.len() + 1);
        face_offsets.push(0);

        for (_, f) in &mesh.faces {
            let start = indices.len() as u32;
            let mut curr = f.half_edge;
            let first = curr;

            loop {
                let he = &mesh.half_edges[curr];
                let v_idx = key_to_idx[&he.origin];
                indices.push(v_idx);
                curr = he.next;
                if curr == first {
                    break;
                }
            }

            face_offsets.push(start + (indices.len() as u32 - start));
        }

        Self {
            positions,
            normals: Vec::new(),
            uvs: Vec::new(),
            indices,
            face_offsets,
        }
    }

    /// Converts this `IndexedFaceSet` back into a 2-manifold BMesh
    pub fn to_bmesh(&self) -> Mesh {
        let mut mesh = Mesh::new();
        let mut v_keys = Vec::with_capacity(self.positions.len());

        for &p in &self.positions {
            v_keys.push(mesh.add_vertex(p));
        }

        let face_count = self.face_count();
        for f_idx in 0..face_count {
            let start = self.face_offsets[f_idx] as usize;
            let end = self.face_offsets[f_idx + 1] as usize;
            let poly_v: Vec<_> = self.indices[start..end]
                .iter()
                .map(|&idx| v_keys[idx as usize])
                .collect();
            if poly_v.len() >= 3 {
                let _ = mesh.add_face(&poly_v);
            }
        }

        mesh
    }

    /// Number of vertices in the flat array
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    /// Number of polygonal faces
    pub fn face_count(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }

    /// Returns a slice of vertex indices for the given face
    pub fn face_vertices(&self, face_idx: usize) -> &[u32] {
        if face_idx < self.face_count() {
            let start = self.face_offsets[face_idx] as usize;
            let end = self.face_offsets[face_idx + 1] as usize;
            &self.indices[start..end]
        } else {
            &[]
        }
    }

    /// Lazily constructs the vertex-to-face and face-to-face adjacency cache
    pub fn compute_adjacency_cache(&self) -> IfsAdjacencyCache {
        let mut vertex_to_faces = vec![Vec::new(); self.positions.len()];
        let face_count = self.face_count();

        for f_idx in 0..face_count {
            for &v_idx in self.face_vertices(f_idx) {
                if (v_idx as usize) < vertex_to_faces.len() {
                    vertex_to_faces[v_idx as usize].push(f_idx as u32);
                }
            }
        }

        // Build face-to-face adjacency via shared edges
        let mut face_to_faces = vec![Vec::new(); face_count];
        let mut edge_map: HashMap<(u32, u32), u32> = HashMap::new();

        for f_idx in 0..face_count {
            let f = f_idx as u32;
            let verts = self.face_vertices(f_idx);
            let n = verts.len();
            for i in 0..n {
                let u = verts[i];
                let v = verts[(i + 1) % n];
                let key = if u < v { (u, v) } else { (v, u) };

                if let Some(&other_f) = edge_map.get(&key) {
                    if other_f != f {
                        face_to_faces[f_idx].push(other_f);
                        face_to_faces[other_f as usize].push(f);
                    }
                } else {
                    edge_map.insert(key, f);
                }
            }
        }

        IfsAdjacencyCache {
            vertex_to_faces,
            face_to_faces,
        }
    }
}
