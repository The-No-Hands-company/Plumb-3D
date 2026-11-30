use core_math::Vec3;

/// Handle identifying a 3D vertex in the volumetric mesh
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexHandle(pub u32);

/// Handle identifying a directed half-edge in the volumetric mesh
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HalfEdgeHandle(pub u32);

/// Handle identifying an undirected polygon face between two volumetric cells
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FaceHandle(pub u32);

/// Handle identifying a directed half-face in the volumetric mesh
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HalfFaceHandle(pub u32);

impl HalfFaceHandle {
    /// Returns the opposite twin half-face handle across this face
    #[inline]
    pub fn opposite(&self) -> Self {
        Self(self.0 ^ 1)
    }

    /// Returns the parent FaceHandle
    #[inline]
    pub fn face(&self) -> FaceHandle {
        FaceHandle(self.0 / 2)
    }
}

/// Handle identifying a 3D volumetric polyhedral cell (tetrahedron, hexahedron, Voronoi cell)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellHandle(pub u32);

/// A 3D vertex in the volumetric half-face mesh
#[derive(Debug, Clone, PartialEq)]
pub struct VolumetricVertex {
    pub position: Vec3,
    pub incident_half_edge: Option<HalfEdgeHandle>,
}

/// A directed half-edge pointing from `from_vertex` to `to_vertex`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumetricHalfEdge {
    pub from: VertexHandle,
    pub to: VertexHandle,
    pub twin: HalfEdgeHandle,
    pub incident_half_face: Option<HalfFaceHandle>,
}

/// A directed half-face bounded by an ordered loop of half-edges, incident to at most one cell
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumetricHalfFace {
    pub half_edges: Vec<HalfEdgeHandle>,
    pub incident_cell: Option<CellHandle>,
}

/// A 3D polyhedral volumetric cell bounded by a closed set of outward-oriented half-faces
#[derive(Debug, Clone, PartialEq)]
pub struct VolumetricCell {
    pub half_faces: Vec<HalfFaceHandle>,
    pub centroid: Vec3,
    pub volume: f32,
}

/// Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh data structure)
#[derive(Debug, Clone, Default)]
pub struct HalfFaceMesh {
    pub vertices: Vec<VolumetricVertex>,
    pub half_edges: Vec<VolumetricHalfEdge>,
    pub half_faces: Vec<VolumetricHalfFace>,
    pub cells: Vec<VolumetricCell>,
}

impl HalfFaceMesh {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            half_edges: Vec::new(),
            half_faces: Vec::new(),
            cells: Vec::new(),
        }
    }

    /// Adds a vertex at the given 3D position
    pub fn add_vertex(&mut self, position: Vec3) -> VertexHandle {
        let handle = VertexHandle(self.vertices.len() as u32);
        self.vertices.push(VolumetricVertex {
            position,
            incident_half_edge: None,
        });
        handle
    }

    /// Adds a pair of directed half-edges between `u` and `v`
    pub fn add_edge(
        &mut self,
        u: VertexHandle,
        v: VertexHandle,
    ) -> (HalfEdgeHandle, HalfEdgeHandle) {
        let h0 = HalfEdgeHandle(self.half_edges.len() as u32);
        let h1 = HalfEdgeHandle(h0.0 + 1);

        self.half_edges.push(VolumetricHalfEdge {
            from: u,
            to: v,
            twin: h1,
            incident_half_face: None,
        });

        self.half_edges.push(VolumetricHalfEdge {
            from: v,
            to: u,
            twin: h0,
            incident_half_face: None,
        });

        self.vertices[u.0 as usize].incident_half_edge = Some(h0);
        self.vertices[v.0 as usize].incident_half_edge = Some(h1);

        (h0, h1)
    }

    /// Returns an existing half-edge from `u` to `v` or creates a new mutual pair
    pub fn get_or_add_edge(&mut self, u: VertexHandle, v: VertexHandle) -> HalfEdgeHandle {
        for (i, he) in self.half_edges.iter().enumerate() {
            if he.from == u && he.to == v {
                return HalfEdgeHandle(i as u32);
            }
        }
        let (h0, _) = self.add_edge(u, v);
        h0
    }

    /// Adds an oriented polygonal half-face given its ordered vertex loop, reusing existing opposite half-faces
    pub fn add_polygon_half_face(&mut self, verts: &[VertexHandle]) -> HalfFaceHandle {
        let n = verts.len();
        if n < 3 {
            return HalfFaceHandle(0);
        }

        // Check if an existing half-face or opposite half-face already has these vertices (with cyclic shift)
        for (hf_idx, hf) in self.half_faces.iter().enumerate() {
            if hf.half_edges.len() == n {
                let hf_v: Vec<VertexHandle> = hf
                    .half_edges
                    .iter()
                    .map(|he| self.half_edges[he.0 as usize].from)
                    .collect();

                // Check forward cyclic match
                for shift in 0..n {
                    if (0..n).all(|i| verts[i] == hf_v[(i + shift) % n]) {
                        return HalfFaceHandle(hf_idx as u32);
                    }
                }

                // Check reverse cyclic match (opposite half-face)
                for shift in 0..n {
                    if (0..n).all(|i| verts[i] == hf_v[(shift + n - i) % n]) {
                        return HalfFaceHandle(hf_idx as u32).opposite();
                    }
                }
            }
        }

        // No existing face: build forward and backward half-edges
        let mut fwd_he = Vec::with_capacity(n);
        let mut bwd_he = Vec::with_capacity(n);

        for i in 0..n {
            let u = verts[i];
            let v = verts[(i + 1) % n];
            fwd_he.push(self.get_or_add_edge(u, v));
            bwd_he.push(self.get_or_add_edge(v, u));
        }
        bwd_he.reverse();

        let (hf0, _) = self.add_face(fwd_he, bwd_he);
        hf0
    }

    /// Adds a pair of mutual half-faces sharing an undirected face
    pub fn add_face(
        &mut self,
        forward_half_edges: Vec<HalfEdgeHandle>,
        backward_half_edges: Vec<HalfEdgeHandle>,
    ) -> (HalfFaceHandle, HalfFaceHandle) {
        let hf0 = HalfFaceHandle(self.half_faces.len() as u32);
        let hf1 = HalfFaceHandle(hf0.0 + 1);

        for &he in &forward_half_edges {
            self.half_edges[he.0 as usize].incident_half_face = Some(hf0);
        }
        for &he in &backward_half_edges {
            self.half_edges[he.0 as usize].incident_half_face = Some(hf1);
        }

        self.half_faces.push(VolumetricHalfFace {
            half_edges: forward_half_edges,
            incident_cell: None,
        });

        self.half_faces.push(VolumetricHalfFace {
            half_edges: backward_half_edges,
            incident_cell: None,
        });

        (hf0, hf1)
    }

    /// Adds a 3D volumetric polyhedral cell bounded by the specified outward half-faces
    pub fn add_cell(&mut self, half_faces: Vec<HalfFaceHandle>) -> CellHandle {
        let handle = CellHandle(self.cells.len() as u32);

        for &hf in &half_faces {
            self.half_faces[hf.0 as usize].incident_cell = Some(handle);
        }

        let mut center = Vec3::ZERO;
        let mut count = 0.0;
        for &hf in &half_faces {
            for &he in &self.half_faces[hf.0 as usize].half_edges {
                let v = self.half_edges[he.0 as usize].from;
                center += self.vertices[v.0 as usize].position;
                count += 1.0;
            }
        }
        let centroid = if count > 0.0 {
            center / count
        } else {
            Vec3::ZERO
        };

        self.cells.push(VolumetricCell {
            half_faces,
            centroid,
            volume: 1.0,
        });

        handle
    }

    /// Returns the number of vertices in this volumetric mesh
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Returns the number of directed half-edges
    pub fn half_edge_count(&self) -> usize {
        self.half_edges.len()
    }

    /// Returns the number of undirected faces
    pub fn face_count(&self) -> usize {
        self.half_faces.len() / 2
    }

    /// Returns the number of 3D polyhedral cells
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Returns true if the half-face lies on the exterior boundary of the volumetric solid
    pub fn is_boundary_half_face(&self, hf: HalfFaceHandle) -> bool {
        self.half_faces[hf.0 as usize].incident_cell.is_some()
            && self.half_faces[hf.opposite().0 as usize]
                .incident_cell
                .is_none()
    }

    /// Returns all cells that share a common vertex
    pub fn vertex_incident_cells(&self, v: VertexHandle) -> Vec<CellHandle> {
        let mut incident = Vec::new();
        for (cid, cell) in self.cells.iter().enumerate() {
            let mut found = false;
            for &hf in &cell.half_faces {
                for &he in &self.half_faces[hf.0 as usize].half_edges {
                    if self.half_edges[he.0 as usize].from == v
                        || self.half_edges[he.0 as usize].to == v
                    {
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
            if found {
                incident.push(CellHandle(cid as u32));
            }
        }
        incident
    }
}
