use core_math::{Vec2, Vec3};
use slotmap::{new_key_type, SlotMap};
use smallvec::SmallVec;
use std::collections::HashMap;
use thiserror::Error;

new_key_type! {
    pub struct VertexKey;
    pub struct EdgeKey;
    pub struct FaceKey;
    pub struct HalfEdgeKey;
}

#[derive(Error, Debug, PartialEq)]
pub enum MeshError {
    #[error("Invalid vertex key: {0:?}")]
    InvalidVertex(VertexKey),
    #[error("Invalid edge key: {0:?}")]
    InvalidEdge(EdgeKey),
    #[error("Invalid face key: {0:?}")]
    InvalidFace(FaceKey),
    #[error("Invalid half-edge key: {0:?}")]
    InvalidHalfEdge(HalfEdgeKey),
    #[error("Face must have at least 3 vertices, got {0}")]
    DegenerateFace(usize),
    #[error("Non-manifold geometry detected at edge between {0:?} and {1:?}")]
    NonManifoldEdge(VertexKey, VertexKey),
    #[error("Duplicate vertex in face polygon: {0:?}")]
    DuplicateVertexInFace(VertexKey),
    #[error("Topological invariant failure: {0}")]
    InvariantFailed(String),
}

/// A Vertex in 3D space with position, normal, UV, RGBA color and incident half-edge pointers.
#[derive(Debug, Clone, PartialEq)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: [f32; 4],
    /// Vertex sharpness/crease weight in [0.0, 1.0] for Catmull-Clark subdivision surfaces.
    pub crease_weight: f32,
    /// Sculpt mask weight in [0.0, 1.0] where 1.0 pins the vertex from deformation.
    pub sculpt_mask: f32,
    /// Whether this vertex UV is pinned in the UV editor to prevent movement during relaxation.
    pub uv_pinned: bool,
    /// List of outgoing half-edges originating from this vertex.
    pub half_edges: SmallVec<[HalfEdgeKey; 6]>,
}

impl Vertex {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            normal: Vec3::Y,
            uv: Vec2::ZERO,
            color: [1.0, 1.0, 1.0, 1.0],
            crease_weight: 0.0,
            sculpt_mask: 0.0,
            uv_pinned: false,
            half_edges: SmallVec::new(),
        }
    }

    pub fn with_uv(position: Vec3, uv: Vec2) -> Self {
        Self {
            position,
            normal: Vec3::Y,
            uv,
            color: [1.0, 1.0, 1.0, 1.0],
            crease_weight: 0.0,
            sculpt_mask: 0.0,
            uv_pinned: false,
            half_edges: SmallVec::new(),
        }
    }

    pub fn with_uv_and_color(position: Vec3, uv: Vec2, color: [f32; 4]) -> Self {
        Self {
            position,
            normal: Vec3::Y,
            uv,
            color,
            crease_weight: 0.0,
            sculpt_mask: 0.0,
            uv_pinned: false,
            half_edges: SmallVec::new(),
        }
    }

    #[must_use]
    pub fn primary_half_edge(&self) -> Option<HalfEdgeKey> {
        self.half_edges.first().copied()
    }
}

/// An undirected Edge connecting two vertices, represented by a pair of directed HalfEdges.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    /// One of the two half-edges forming this edge.
    pub half_edge: HalfEdgeKey,
    /// Edge sharpness/crease flag for subdivision surfaces and hard normal shading.
    pub is_sharp: bool,
    pub crease_weight: f32,
    /// Edge UV seam flag for texture coordinate unwrapping and chart separation.
    pub is_seam: bool,
}

impl Edge {
    pub fn new(half_edge: HalfEdgeKey) -> Self {
        Self {
            half_edge,
            is_sharp: false,
            crease_weight: 0.0,
            is_seam: false,
        }
    }
}

/// A Face (polygon with 3, 4, or N vertices).
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// One half-edge running along the face's boundary loop.
    pub half_edge: HalfEdgeKey,
    pub normal: Vec3,
    pub material_id: u32,
}

impl Face {
    pub fn new(half_edge: HalfEdgeKey) -> Self {
        Self {
            half_edge,
            normal: Vec3::Y,
            material_id: 0,
        }
    }
}

/// A directed Half-Edge representing a directed segment in a polygon boundary.
#[derive(Debug, Clone, PartialEq)]
pub struct HalfEdge {
    /// Vertex this half-edge starts from.
    pub origin: VertexKey,
    /// Vertex this half-edge points towards.
    pub target: VertexKey,
    /// The undirected edge this half-edge belongs to.
    pub edge: EdgeKey,
    /// The face on the left of this half-edge (None if boundary/exterior).
    pub face: Option<FaceKey>,
    /// The next half-edge in the face loop (counter-clockwise) or boundary cycle.
    pub next: HalfEdgeKey,
    /// The previous half-edge in the face loop or boundary cycle.
    pub prev: HalfEdgeKey,
    /// The opposite (twin) half-edge running in the reverse direction.
    pub twin: HalfEdgeKey,
    /// Optional per-loop (face-corner) UV coordinate overriding `Vertex::uv` across seams.
    pub loop_uv: Option<Vec2>,
    /// Optional per-loop (face-corner) custom split normal overriding `Vertex::normal`.
    pub custom_normal: Option<Vec3>,
}

/// A named vertex weight group (e.g. for rigging, deformation, modifier masking)
#[derive(Debug, Clone, PartialEq)]
pub struct VertexGroup {
    pub name: String,
    pub weights: HashMap<VertexKey, f32>,
}

impl VertexGroup {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            weights: HashMap::new(),
        }
    }

    pub fn set_weight(&mut self, vertex: VertexKey, weight: f32) {
        let w = weight.clamp(0.0, 1.0);
        if w > 0.0 {
            self.weights.insert(vertex, w);
        } else {
            self.weights.remove(&vertex);
        }
    }

    pub fn get_weight(&self, vertex: VertexKey) -> f32 {
        self.weights.get(&vertex).copied().unwrap_or(0.0)
    }
}

/// Clean-room Half-Edge Mesh data structure supporting arbitrary N-gons,
/// efficient topological queries, and non-destructive modifiers.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: SlotMap<VertexKey, Vertex>,
    pub edges: SlotMap<EdgeKey, Edge>,
    pub faces: SlotMap<FaceKey, Face>,
    pub half_edges: SlotMap<HalfEdgeKey, HalfEdge>,
    pub vertex_groups: Vec<VertexGroup>,
    pub stashed_normals: Option<Vec<(Vec3, Vec3)>>,
    pub cached_bvh: std::sync::OnceLock<std::sync::Arc<crate::mesh_bvh::MeshBvh>>,
}

impl Mesh {
    /// Returns the cached `MeshBvh`, building it lazily on first query.
    #[must_use]
    pub fn get_or_build_bvh(&self) -> std::sync::Arc<crate::mesh_bvh::MeshBvh> {
        std::sync::Arc::clone(
            self.cached_bvh
                .get_or_init(|| std::sync::Arc::new(crate::mesh_bvh::MeshBvh::build(self))),
        )
    }

    /// Invalidates the cached `MeshBvh` after geometry or topology mutations.
    pub fn invalidate_bvh(&mut self) {
        self.cached_bvh = std::sync::OnceLock::new();
    }

    /// Sets a per-loop (face-corner) UV coordinate on a half-edge, enabling split UVs across seams.
    pub fn set_loop_uv(&mut self, hek: HalfEdgeKey, uv: Vec2) {
        if !uv.is_finite() {
            return;
        }
        if let Some(he) = self.half_edges.get_mut(hek) {
            he.loop_uv = Some(uv);
        }
    }

    /// Returns the per-loop UV if set, falling back to `Vertex::uv`.
    #[must_use]
    pub fn get_loop_uv(&self, hek: HalfEdgeKey) -> Vec2 {
        let Some(he) = self.half_edges.get(hek) else {
            return Vec2::ZERO;
        };
        if let Some(uv) = he.loop_uv {
            return uv;
        }
        self.vertices
            .get(he.origin)
            .map(|v| v.uv)
            .unwrap_or(Vec2::ZERO)
    }

    /// Sets a per-loop (face-corner) custom split normal on a half-edge.
    pub fn set_loop_normal(&mut self, hek: HalfEdgeKey, normal: Vec3) {
        if !normal.is_finite() || normal.length_squared() <= 1e-12 {
            return;
        }
        if let Some(he) = self.half_edges.get_mut(hek) {
            he.custom_normal = Some(normal.normalize());
        }
    }

    /// Returns the per-loop custom split normal if set, falling back to `Vertex::normal`.
    #[must_use]
    pub fn get_loop_normal(&self, hek: HalfEdgeKey) -> Vec3 {
        let Some(he) = self.half_edges.get(hek) else {
            return Vec3::Y;
        };
        if let Some(n) = he.custom_normal {
            return n;
        }
        self.vertices
            .get(he.origin)
            .map(|v| v.normal)
            .unwrap_or(Vec3::Y)
    }

    /// Computes a concise topology & geometry quality report for generated/exported meshes.
    #[must_use]
    pub fn quality_report(&self) -> MeshQualityReport {
        let mut boundary_edges = 0_usize;
        let mut non_manifold_edges = 0_usize;
        for (_, edge) in &self.edges {
            let he = &self.half_edges[edge.half_edge];
            let twin = &self.half_edges[he.twin];
            match (he.face, twin.face) {
                (None, None) => non_manifold_edges += 1,
                (Some(_), None) | (None, Some(_)) => boundary_edges += 1,
                (Some(_), Some(_)) => {}
            }
        }

        let mut degenerate_faces = 0_usize;
        let mut ngons = 0_usize;
        for (fk, _) in &self.faces {
            let verts = self.face_vertices(fk);
            if verts.len() > 4 {
                ngons += 1;
            }
            if verts.len() < 3 {
                degenerate_faces += 1;
                continue;
            }
            let p0 = self.vertices[verts[0]].position;
            let p1 = self.vertices[verts[1]].position;
            let p2 = self.vertices[verts[2]].position;
            if (p1 - p0).cross(p2 - p0).length_squared() < 1e-12 {
                degenerate_faces += 1;
            }
        }

        MeshQualityReport {
            vertex_count: self.vertices.len(),
            edge_count: self.edges.len(),
            face_count: self.faces.len(),
            boundary_edges,
            non_manifold_edges,
            degenerate_faces,
            ngons,
        }
    }
}

/// Summary of mesh topology and triangle quality diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshQualityReport {
    pub vertex_count: usize,
    pub edge_count: usize,
    pub face_count: usize,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub degenerate_faces: usize,
    pub ngons: usize,
}
