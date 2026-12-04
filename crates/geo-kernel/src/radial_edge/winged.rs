use core_math::Vec3;
use std::collections::HashMap;

use crate::mesh::Mesh;

/// A vertex in Baumgart's 1975 Winged-Edge representation.
#[derive(Debug, Clone, PartialEq)]
pub struct WingedVertex {
    /// 3D position coordinate.
    pub position: Vec3,
    /// One incident winged-edge starting or ending at this vertex.
    pub incident_edge: Option<usize>,
}

/// A polygonal face in Baumgart's Winged-Edge representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WingedFace {
    /// One bounding winged-edge belonging to this face.
    pub incident_edge: usize,
}

/// Baumgart's Classic 1975 Winged-Edge Data Structure.
///
/// Stores all topological adjacency directly on the undirected edge struct:
/// two endpoint vertices, two incident faces (left and right), and four predecessor/successor
/// neighbor edges in clockwise and counter-clockwise orientation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WingedEdge {
    /// Origin vertex (start).
    pub v_start: usize,
    /// Destination vertex (end).
    pub v_end: usize,
    /// Left incident face (if any).
    pub f_left: Option<usize>,
    /// Right incident face (if any).
    pub f_right: Option<usize>,
    /// Predecessor edge around the left face.
    pub e_pred_left: usize,
    /// Successor edge around the left face.
    pub e_succ_left: usize,
    /// Predecessor edge around the right face.
    pub e_pred_right: usize,
    /// Successor edge around the right face.
    pub e_succ_right: usize,
}

/// A 2-manifold polygonal mesh represented using Baumgart's 1975 Winged-Edge structure.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WingedEdgeMesh {
    /// Dense vertex list.
    pub vertices: Vec<WingedVertex>,
    /// Dense edge list with full winged adjacency.
    pub edges: Vec<WingedEdge>,
    /// Dense face list.
    pub faces: Vec<WingedFace>,
}

impl WingedEdgeMesh {
    /// Creates a new empty `WingedEdgeMesh`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Converts a 2-manifold `Mesh` into a classic `WingedEdgeMesh`.
    pub fn from_mesh(mesh: &Mesh) -> Self {
        let mut winged = Self::new();

        // 1. Copy vertices and map keys to contiguous indices
        let mut key_to_idx = HashMap::new();
        for (vk, v) in &mesh.vertices {
            let idx = winged.vertices.len();
            winged.vertices.push(WingedVertex {
                position: v.position,
                incident_edge: None,
            });
            key_to_idx.insert(vk, idx);
        }

        // 2. Identify undirected edges and incident faces
        // Map (min(v0, v1), max(v0, v1)) -> edge_idx
        let mut edge_map: HashMap<(usize, usize), usize> = HashMap::new();

        for (_, e) in &mesh.edges {
            let he = &mesh.half_edges[e.half_edge];
            let v0 = key_to_idx[&he.origin];
            let twin = &mesh.half_edges[he.twin];
            let v1 = key_to_idx[&twin.origin];

            let key = if v0 < v1 { (v0, v1) } else { (v1, v0) };
            let edge_idx = winged.edges.len();
            winged.edges.push(WingedEdge {
                v_start: v0,
                v_end: v1,
                f_left: None,
                f_right: None,
                e_pred_left: edge_idx,
                e_succ_left: edge_idx,
                e_pred_right: edge_idx,
                e_succ_right: edge_idx,
            });
            edge_map.insert(key, edge_idx);

            if winged.vertices[v0].incident_edge.is_none() {
                winged.vertices[v0].incident_edge = Some(edge_idx);
            }
            if winged.vertices[v1].incident_edge.is_none() {
                winged.vertices[v1].incident_edge = Some(edge_idx);
            }
        }

        // 3. For each face, determine edge sequence and assign left/right + predecessors/successors
        for (f_idx, (_, f)) in mesh.faces.iter().enumerate() {
            let mut face_edges = Vec::new();
            let mut face_orientations = Vec::new(); // true if along v_start -> v_end (left)

            let mut curr = f.half_edge;
            let first = curr;
            loop {
                let he = &mesh.half_edges[curr];
                let v_orig = key_to_idx[&he.origin];
                let twin = &mesh.half_edges[he.twin];
                let v_dest = key_to_idx[&twin.origin];

                let key = if v_orig < v_dest {
                    (v_orig, v_dest)
                } else {
                    (v_dest, v_orig)
                };
                let e_idx = edge_map[&key];
                face_edges.push(e_idx);

                let along_edge = winged.edges[e_idx].v_start == v_orig;
                face_orientations.push(along_edge);

                curr = he.next;
                if curr == first {
                    break;
                }
            }

            let m = face_edges.len();
            if m < 3 {
                continue;
            }

            winged.faces.push(WingedFace {
                incident_edge: face_edges[0],
            });

            for i in 0..m {
                let e_curr = face_edges[i];
                let e_prev = face_edges[(i + m - 1) % m];
                let e_next = face_edges[(i + 1) % m];
                let is_left = face_orientations[i];

                let edge_mut = &mut winged.edges[e_curr];
                if is_left {
                    edge_mut.f_left = Some(f_idx);
                    edge_mut.e_pred_left = e_prev;
                    edge_mut.e_succ_left = e_next;
                } else {
                    edge_mut.f_right = Some(f_idx);
                    edge_mut.e_pred_right = e_prev;
                    edge_mut.e_succ_right = e_next;
                }
            }
        }

        winged
    }

    /// Traverses and returns all edges circulating around a face in clockwise/counter-clockwise order.
    pub fn face_edges(&self, f_idx: usize) -> Vec<usize> {
        let face = match self.faces.get(f_idx) {
            Some(f) => f,
            None => return Vec::new(),
        };

        let start_edge = face.incident_edge;
        let mut edges = Vec::new();
        let mut curr_edge = start_edge;

        for _ in 0..self.edges.len() {
            edges.push(curr_edge);
            let edge = &self.edges[curr_edge];

            // Branching based on Baumgart's left/right face classification
            let next_edge = if edge.f_left == Some(f_idx) {
                edge.e_succ_left
            } else if edge.f_right == Some(f_idx) {
                edge.e_succ_right
            } else {
                break;
            };

            if next_edge == start_edge {
                break;
            }
            curr_edge = next_edge;
        }

        edges
    }

    /// Traverses and returns all edges incident to a given vertex.
    pub fn vertex_edges(&self, v_idx: usize) -> Vec<usize> {
        let mut incident = Vec::new();
        for (e_idx, edge) in self.edges.iter().enumerate() {
            if edge.v_start == v_idx || edge.v_end == v_idx {
                incident.push(e_idx);
            }
        }
        incident
    }

    /// Converts this `WingedEdgeMesh` back into a 2-manifold `Mesh`.
    #[must_use = "handle or propagate the result"]
    pub fn to_mesh(&self) -> Result<Mesh, String> {
        let mut bmesh = Mesh::new();
        let mut v_map = Vec::with_capacity(self.vertices.len());
        for v in &self.vertices {
            v_map.push(bmesh.add_vertex(v.position));
        }

        for (f_idx, _) in self.faces.iter().enumerate() {
            let edges = self.face_edges(f_idx);
            if edges.len() < 3 {
                continue;
            }

            // Extract vertex loop from ordered edge sequence
            let mut face_verts = Vec::with_capacity(edges.len());
            for &e_idx in &edges {
                let edge = &self.edges[e_idx];
                let v = if edge.f_left == Some(f_idx) {
                    edge.v_start
                } else {
                    edge.v_end
                };
                face_verts.push(v_map[v]);
            }

            bmesh
                .add_face(&face_verts)
                .map_err(|e| format!("Failed to convert winged face {}: {:?}", f_idx, e))?;
        }

        Ok(bmesh)
    }
}
