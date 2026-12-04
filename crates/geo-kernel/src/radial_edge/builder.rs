use core_math::Vec3;
use std::collections::HashMap;

use super::types::{
    RadialEdge, RadialEdgeHandle, RadialEdgeMesh, RadialEdgeUse, RadialEdgeUseHandle, RadialFace,
    RadialFaceHandle, RadialLoop, RadialLoopHandle, RadialVertex, RadialVertexHandle,
};

/// Builder utility for procedural assembly of `RadialEdgeMesh` structures.
#[derive(Debug, Default)]
pub struct RadialEdgeBuilder {
    mesh: RadialEdgeMesh,
    // Fast lookup for existing undirected edges: (min(v0, v1), max(v0, v1)) -> RadialEdgeHandle
    edge_map: HashMap<(usize, usize), RadialEdgeHandle>,
}

impl RadialEdgeBuilder {
    /// Creates a new builder with an empty mesh.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a 3D vertex to the mesh.
    pub fn add_vertex(&mut self, position: Vec3) -> RadialVertexHandle {
        let handle = RadialVertexHandle(self.mesh.vertices.len());
        self.mesh.vertices.push(RadialVertex {
            position,
            first_edge_use: None,
        });
        handle
    }

    /// Finds or creates an undirected physical edge between `v0` and `v1`.
    pub fn find_or_create_edge(
        &mut self,
        v0: RadialVertexHandle,
        v1: RadialVertexHandle,
    ) -> RadialEdgeHandle {
        let key = if v0.0 < v1.0 {
            (v0.0, v1.0)
        } else {
            (v1.0, v0.0)
        };

        if let Some(&handle) = self.edge_map.get(&key) {
            return handle;
        }

        let handle = RadialEdgeHandle(self.mesh.edges.len());
        self.mesh.edges.push(RadialEdge {
            v_start: v0,
            v_end: v1,
            first_edge_use: None,
            use_count: 0,
        });
        self.edge_map.insert(key, handle);
        handle
    }

    /// Adds an isolated wire edge (with 0 incident faces).
    pub fn add_wire_edge(
        &mut self,
        v0: RadialVertexHandle,
        v1: RadialVertexHandle,
    ) -> RadialEdgeHandle {
        self.find_or_create_edge(v0, v1)
    }

    /// Adds a polygonal face bounded by the ordered vertex slice.
    ///
    /// Correctly updates Weiler radial cycles around all shared edges, supporting
    /// non-manifold configurations where 3 or more faces meet at an edge.
    #[must_use]
    pub fn add_face(&mut self, verts: &[RadialVertexHandle]) -> Option<RadialFaceHandle> {
        let n = verts.len();
        if n < 3 {
            return None;
        }

        let face_handle = RadialFaceHandle(self.mesh.faces.len());
        let loop_handle = RadialLoopHandle(self.mesh.loops.len());

        let mut edge_use_handles = Vec::with_capacity(n);

        // First pass: create edge-use records and insert into radial cycles
        for i in 0..n {
            let v_curr = verts[i];
            let v_next = verts[(i + 1) % n];

            let edge_handle = self.find_or_create_edge(v_curr, v_next);
            let edge = &self.mesh.edges[edge_handle.0];
            let reversed = v_curr != edge.v_start;

            let eu_handle = RadialEdgeUseHandle(self.mesh.edge_uses.len());
            edge_use_handles.push(eu_handle);

            let mut edge_use = RadialEdgeUse {
                edge: edge_handle,
                face: Some(face_handle),
                loop_handle: Some(loop_handle),
                origin: v_curr,
                destination: v_next,
                radial_next: eu_handle,
                radial_prev: eu_handle,
                next_in_loop: eu_handle,
                prev_in_loop: eu_handle,
                reversed,
            };

            // Insert into the circular radial cycle around the physical edge
            let edge_mut = &mut self.mesh.edges[edge_handle.0];
            match edge_mut.first_edge_use {
                None => {
                    edge_use.radial_next = eu_handle;
                    edge_use.radial_prev = eu_handle;
                    edge_mut.first_edge_use = Some(eu_handle);
                }
                Some(head_handle) => {
                    let head_use = &self.mesh.edge_uses[head_handle.0];
                    let tail_handle = head_use.radial_prev;

                    edge_use.radial_prev = tail_handle;
                    edge_use.radial_next = head_handle;

                    self.mesh.edge_uses[tail_handle.0].radial_next = eu_handle;
                    self.mesh.edge_uses[head_handle.0].radial_prev = eu_handle;
                }
            }
            edge_mut.use_count += 1;

            // Associate with origin vertex if not yet set
            if self.mesh.vertices[v_curr.0].first_edge_use.is_none() {
                self.mesh.vertices[v_curr.0].first_edge_use = Some(eu_handle);
            }

            self.mesh.edge_uses.push(edge_use);
        }

        // Second pass: link circular next_in_loop and prev_in_loop
        for i in 0..n {
            let curr = edge_use_handles[i];
            let next = edge_use_handles[(i + 1) % n];
            let prev = edge_use_handles[(i + n - 1) % n];

            self.mesh.edge_uses[curr.0].next_in_loop = next;
            self.mesh.edge_uses[curr.0].prev_in_loop = prev;
        }

        self.mesh.loops.push(RadialLoop {
            face: face_handle,
            first_edge_use: edge_use_handles[0],
            edge_count: n,
        });

        self.mesh.faces.push(RadialFace {
            outer_loop: loop_handle,
        });

        Some(face_handle)
    }

    /// Consumes the builder and returns the completed `RadialEdgeMesh`.
    pub fn build(self) -> RadialEdgeMesh {
        self.mesh
    }
}
