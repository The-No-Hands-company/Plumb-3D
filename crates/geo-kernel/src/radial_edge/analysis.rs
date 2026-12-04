use std::collections::{HashSet, VecDeque};

use super::builder::RadialEdgeBuilder;
use super::types::{RadialEdgeMesh, RadialFaceHandle};
use crate::mesh::Mesh;

/// Comprehensive topological diagnostic metrics for a `RadialEdgeMesh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialEdgeAudit {
    /// Total vertex count.
    pub vertex_count: usize,
    /// Total physical edge count.
    pub edge_count: usize,
    /// Total face count.
    pub face_count: usize,
    /// Edges incident to exactly 2 faces (strictly 2-manifold).
    pub manifold_edges: usize,
    /// Edges incident to exactly 1 face (open boundary).
    pub boundary_edges: usize,
    /// Edges incident to 3 or more faces (non-manifold junction).
    pub non_manifold_edges: usize,
    /// Edges with 0 incident faces (wire edges).
    pub wire_edges: usize,
    /// Vertices with no incident edges or faces.
    pub isolated_vertices: usize,
    /// True if the mesh has zero non-manifold junction edges and zero wire edges.
    pub is_2_manifold: bool,
}

impl RadialEdgeMesh {
    /// Audits the mesh topology, classifying every edge into manifold, boundary, non-manifold, or wire.
    pub fn audit_topology(&self) -> RadialEdgeAudit {
        let mut manifold_edges = 0;
        let mut boundary_edges = 0;
        let mut non_manifold_edges = 0;
        let mut wire_edges = 0;

        for edge in &self.edges {
            match edge.use_count {
                0 => wire_edges += 1,
                1 => boundary_edges += 1,
                2 => manifold_edges += 1,
                _ => non_manifold_edges += 1,
            }
        }

        let mut isolated_vertices = 0;
        for vert in &self.vertices {
            if vert.first_edge_use.is_none() {
                isolated_vertices += 1;
            }
        }

        let is_2_manifold = (non_manifold_edges == 0) && (wire_edges == 0);

        RadialEdgeAudit {
            vertex_count: self.vertices.len(),
            edge_count: self.edges.len(),
            face_count: self.faces.len(),
            manifold_edges,
            boundary_edges,
            non_manifold_edges,
            wire_edges,
            isolated_vertices,
            is_2_manifold,
        }
    }

    /// Converts an existing 2-manifold `Mesh` into a `RadialEdgeMesh`.
    pub fn from_mesh(mesh: &Mesh) -> Self {
        let mut builder = RadialEdgeBuilder::new();

        // 1. Add all vertices
        let mut key_to_handle = std::collections::HashMap::new();
        for (vk, v) in &mesh.vertices {
            let handle = builder.add_vertex(v.position);
            key_to_handle.insert(vk, handle);
        }

        // 2. Add all faces
        for (_, f) in &mesh.faces {
            let mut face_verts = Vec::new();
            let mut curr = f.half_edge;
            let first = curr;
            loop {
                let he = &mesh.half_edges[curr];
                face_verts.push(key_to_handle[&he.origin]);
                curr = he.next;
                if curr == first {
                    break;
                }
            }
            if face_verts.len() >= 3 {
                // Skip degenerate faces during mesh-to-radial-edge conversion.
                let _ = builder.add_face(&face_verts);
            }
        }

        builder.build()
    }

    /// Converts this `RadialEdgeMesh` into a 2-manifold `Mesh`.
    ///
    /// Fails with an informative error if the mesh contains non-manifold edges ($N > 2$ faces).
    #[must_use = "handle or propagate the result"]
    pub fn to_mesh(&self) -> Result<Mesh, String> {
        let audit = self.audit_topology();
        if !audit.is_2_manifold {
            return Err(format!(
                "Cannot convert non-manifold RadialEdgeMesh to 2-manifold Mesh: {} non-manifold edges and {} wire edges detected. Use split_to_manifold_shells() instead.",
                audit.non_manifold_edges, audit.wire_edges
            ));
        }

        let mut bmesh = Mesh::new();
        let mut v_map = Vec::with_capacity(self.vertices.len());
        for v in &self.vertices {
            v_map.push(bmesh.add_vertex(v.position));
        }

        for (f_idx, _) in self.faces.iter().enumerate() {
            let face_handle = RadialFaceHandle(f_idx);
            let verts = self.face_vertices(face_handle);
            let bmesh_verts: Vec<_> = verts.iter().map(|vh| v_map[vh.0]).collect();
            bmesh
                .add_face(&bmesh_verts)
                .map_err(|e| format!("Failed to add face {}: {:?}", f_idx, e))?;
        }

        Ok(bmesh)
    }

    /// Splits a non-manifold `RadialEdgeMesh` into independent 2-manifold `Mesh` shells.
    ///
    /// Non-manifold junction edges are unstitched, duplicating boundary vertices and edges
    /// so that each resulting shell adheres strictly to 2-manifold topology.
    pub fn split_to_manifold_shells(&self) -> Vec<Mesh> {
        let mut visited_faces = HashSet::new();
        let mut shells = Vec::new();

        // Group faces into connected components that only traverse manifold (use_count == 2) edges
        for (start_face_idx, _) in self.faces.iter().enumerate() {
            let start_f = RadialFaceHandle(start_face_idx);
            if visited_faces.contains(&start_f) {
                continue;
            }

            let mut component_faces = Vec::new();
            let mut queue = VecDeque::new();
            queue.push_back(start_f);
            visited_faces.insert(start_f);

            while let Some(curr_f) = queue.pop_front() {
                component_faces.push(curr_f);

                // Explore adjacent faces through manifold edges only
                let edge_uses = self.loop_edge_uses(self.faces[curr_f.0].outer_loop);
                for eu_h in edge_uses {
                    let edge_h = self.edge_uses[eu_h.0].edge;
                    let edge = &self.edges[edge_h.0];

                    // Only traverse through strictly manifold edges (use_count == 2)
                    if edge.use_count == 2 {
                        let cycle = self.edge_radial_cycle(edge_h);
                        for other_eu in cycle {
                            if other_eu != eu_h {
                                if let Some(adj_f) = self.edge_uses[other_eu.0].face {
                                    if visited_faces.insert(adj_f) {
                                        queue.push_back(adj_f);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Construct an independent Mesh for this component
            let mut shell_bmesh = Mesh::new();
            let mut local_v_map = std::collections::HashMap::new();

            for &f_h in &component_faces {
                let verts = self.face_vertices(f_h);
                let mut bmesh_face_verts = Vec::with_capacity(verts.len());

                for v_h in verts {
                    let bv_h = *local_v_map.entry(v_h.0).or_insert_with(|| {
                        let pos = self.vertices[v_h.0].position;
                        shell_bmesh.add_vertex(pos)
                    });
                    bmesh_face_verts.push(bv_h);
                }

                let _ = shell_bmesh.add_face(&bmesh_face_verts);
            }

            if !shell_bmesh.faces.is_empty() {
                shells.push(shell_bmesh);
            }
        }

        shells
    }
}
