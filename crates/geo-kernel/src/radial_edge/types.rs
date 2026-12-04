use core_math::Vec3;

/// Handle for a vertex in the `RadialEdgeMesh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialVertexHandle(pub usize);

/// Handle for an undirected edge in the `RadialEdgeMesh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialEdgeHandle(pub usize);

/// Handle for a directed edge-use (radial loop element) around an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialEdgeUseHandle(pub usize);

/// Handle for a polygon loop in the `RadialEdgeMesh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialLoopHandle(pub usize);

/// Handle for a face in the `RadialEdgeMesh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialFaceHandle(pub usize);

/// A vertex in the non-manifold Radial-Edge data structure.
#[derive(Debug, Clone, PartialEq)]
pub struct RadialVertex {
    /// 3D coordinates.
    pub position: Vec3,
    /// One incident edge-use starting at this vertex (if any).
    pub first_edge_use: Option<RadialEdgeUseHandle>,
}

/// An undirected physical edge that can be shared by 0, 1, 2, or $N \ge 3$ faces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialEdge {
    /// Endpoint vertex 0.
    pub v_start: RadialVertexHandle,
    /// Endpoint vertex 1.
    pub v_end: RadialVertexHandle,
    /// First directed edge-use in the circular radial cycle around this edge.
    pub first_edge_use: Option<RadialEdgeUseHandle>,
    /// Number of incident edge-uses / faces currently sharing this edge.
    pub use_count: usize,
}

impl RadialEdge {
    /// Returns true if this is an isolated wire edge with no incident faces.
    pub fn is_wire(&self) -> bool {
        self.use_count == 0
    }

    /// Returns true if this is an open boundary edge incident to exactly 1 face.
    pub fn is_boundary(&self) -> bool {
        self.use_count == 1
    }

    /// Returns true if this is a standard 2-manifold edge incident to exactly 2 faces.
    pub fn is_manifold(&self) -> bool {
        self.use_count == 2
    }

    /// Returns true if this is a non-manifold junction edge incident to 3 or more faces.
    pub fn is_non_manifold(&self) -> bool {
        self.use_count > 2
    }
}

/// A directed use of an edge within a specific face boundary loop.
///
/// Implements Kevin Weiler's (1986) Radial-Edge structure:
/// Each edge maintains a circular linked list of `RadialEdgeUse` records (`radial_next` and `radial_prev`).
/// Each face boundary loop maintains a circular linked list of `RadialEdgeUse` records (`next_in_loop` and `prev_in_loop`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialEdgeUse {
    /// The physical edge being used.
    pub edge: RadialEdgeHandle,
    /// The face utilizing this edge-use (None for wire edges).
    pub face: Option<RadialFaceHandle>,
    /// The loop utilizing this edge-use.
    pub loop_handle: Option<RadialLoopHandle>,
    /// Origin vertex of this directed edge-use.
    pub origin: RadialVertexHandle,
    /// Destination vertex of this directed edge-use.
    pub destination: RadialVertexHandle,
    /// Next edge-use in the circular radial cycle around the shared edge.
    pub radial_next: RadialEdgeUseHandle,
    /// Previous edge-use in the circular radial cycle around the shared edge.
    pub radial_prev: RadialEdgeUseHandle,
    /// Next directed edge-use in the circular boundary loop of the face.
    pub next_in_loop: RadialEdgeUseHandle,
    /// Previous directed edge-use in the circular boundary loop of the face.
    pub prev_in_loop: RadialEdgeUseHandle,
    /// True if this edge-use is oriented from `v_end` to `v_start` on the physical edge.
    pub reversed: bool,
}

/// A closed boundary loop composed of directed edge-uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialLoop {
    /// Owner face.
    pub face: RadialFaceHandle,
    /// First directed edge-use of this loop.
    pub first_edge_use: RadialEdgeUseHandle,
    /// Number of edges in this loop.
    pub edge_count: usize,
}

/// A polygon face bounded by one outer loop (and optional inner hole loops).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialFace {
    /// Primary outer boundary loop.
    pub outer_loop: RadialLoopHandle,
}

/// Kevin Weiler's Generalized Non-Manifold Radial-Edge Topological Data Structure (1986).
///
/// Unlike standard 2-manifold Half-Edge (DCEL) kernels that restrict each edge to at most 2 twin half-edges,
/// `RadialEdgeMesh` allows an arbitrary number of faces ($N \ge 0$) to meet at any edge.
///
/// Features:
/// - Supports true non-manifold T-junctions, internal partition fins, and books of pages.
/// - Supports 0-face wire edges and isolated wire vertices.
/// - $O(1)$ radial cycle circular traversal around any edge.
/// - $O(1)$ boundary traversal around any face loop.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RadialEdgeMesh {
    /// All vertices.
    pub vertices: Vec<RadialVertex>,
    /// All physical edges.
    pub edges: Vec<RadialEdge>,
    /// All directed edge-uses (radial and loop linked).
    pub edge_uses: Vec<RadialEdgeUse>,
    /// All boundary loops.
    pub loops: Vec<RadialLoop>,
    /// All polygonal faces.
    pub faces: Vec<RadialFace>,
}

impl RadialEdgeMesh {
    /// Creates a new empty `RadialEdgeMesh`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of vertices.
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Returns the number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Returns the number of faces.
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// Returns the vertex position for a given vertex handle.
    #[must_use]
    pub fn vertex_position(&self, v: RadialVertexHandle) -> Option<Vec3> {
        self.vertices.get(v.0).map(|vert| vert.position)
    }

    /// Collects all directed edge-uses circulating radially around a given physical edge.
    pub fn edge_radial_cycle(&self, e: RadialEdgeHandle) -> Vec<RadialEdgeUseHandle> {
        let edge = match self.edges.get(e.0) {
            Some(edge) => edge,
            None => return Vec::new(),
        };

        let start = match edge.first_edge_use {
            Some(start) => start,
            None => return Vec::new(),
        };

        let mut cycle = Vec::new();
        let mut curr = start;
        loop {
            cycle.push(curr);
            let next = self.edge_uses[curr.0].radial_next;
            if next == start || cycle.len() > self.edge_uses.len() {
                break;
            }
            curr = next;
        }
        cycle
    }

    /// Collects all directed edge-uses in order circulating around a boundary loop.
    pub fn loop_edge_uses(&self, l: RadialLoopHandle) -> Vec<RadialEdgeUseHandle> {
        let loop_record = match self.loops.get(l.0) {
            Some(l) => l,
            None => return Vec::new(),
        };

        let start = loop_record.first_edge_use;
        let mut edges = Vec::new();
        let mut curr = start;
        loop {
            edges.push(curr);
            let next = self.edge_uses[curr.0].next_in_loop;
            if next == start || edges.len() > self.edge_uses.len() {
                break;
            }
            curr = next;
        }
        edges
    }

    /// Collects vertex handles of a face in counter-clockwise boundary order.
    pub fn face_vertices(&self, f: RadialFaceHandle) -> Vec<RadialVertexHandle> {
        let face = match self.faces.get(f.0) {
            Some(face) => face,
            None => return Vec::new(),
        };
        let edge_uses = self.loop_edge_uses(face.outer_loop);
        edge_uses
            .into_iter()
            .map(|eu| self.edge_uses[eu.0].origin)
            .collect()
    }
}
