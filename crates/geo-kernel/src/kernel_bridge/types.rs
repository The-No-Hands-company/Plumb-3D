//! Universal Multi-Kernel Representation Types & Metadata
//!
//! Enumerates all 7 geometric modeling paradigms in Plumb 3D's Multi-Kernel Continuum,
//! providing memory telemetry, topological invariant flags, and conversion audit reports.

use serde::{Deserialize, Serialize};

/// The primary geometric kernel representations supported in Plumb 3D
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KernelRepresentation {
    /// 2-Manifold BMesh Half-Edge Mesh (Generational SlotMap indexing, Euler operators)
    BMeshHalfEdge,
    /// Szymczak & Rossignac Pointerless Corner-Table (Flat V and O arrays, 24B/tri, DynTopo clay)
    CornerTable,
    /// Kevin Weiler Generalized Non-Manifold Radial-Edge (Arbitrary N-face edges, wire curves)
    WeilerRadialEdge,
    /// Bruce Baumgart Classic Winged-Edge (1975 edge-centric topological navigation)
    BaumgartWingedEdge,
    /// Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh & 3D Voronoi fracture)
    HalfFacePolyhedral,
    /// OpenVDB Hierarchical Sparse Volumetric Grid (8x8x8 leaf bricks, level set Signed Distance Field)
    OpenVdbLevelSet,
    /// Ken Museth's NanoVDB 32-Byte Aligned Contiguous GPU Memory Buffer Layout (.nvdb)
    NanoVdbBuffer,
    /// GPU-Driven Meshlet Cluster Pipeline & Hierarchical DAG (Nanite-style virtualized continuous LOD)
    MeshletDag,
    /// Exact Analytical CAD Bicubic B-Spline / Bézier NURBS Surface Patches (STEP/IGES)
    TrimmedNurbs,
}

impl KernelRepresentation {
    pub fn name(&self) -> &'static str {
        match self {
            Self::BMeshHalfEdge => "BMesh (Half-Edge)",
            Self::CornerTable => "Corner-Table (DynTopo)",
            Self::WeilerRadialEdge => "Weiler Radial-Edge",
            Self::BaumgartWingedEdge => "Baumgart Winged-Edge",
            Self::HalfFacePolyhedral => "Half-Face (Polyhedral Cells)",
            Self::OpenVdbLevelSet => "OpenVDB (Level Set SDF)",
            Self::NanoVdbBuffer => "NanoVDB (.nvdb GPU Buffer)",
            Self::MeshletDag => "Meshlet DAG (Nanite LOD)",
            Self::TrimmedNurbs => "Trimmed NURBS (CAD Surface)",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::BMeshHalfEdge => "Standard 2-manifold half-edge mesh with full Euler invariants and subdivision stencils.",
            Self::CornerTable => "Pointerless flat-array topology optimized for multi-million dynamic topology sculpting (24B/tri).",
            Self::WeilerRadialEdge => "Generalized boundary representation supporting non-manifold junctions and wire curves.",
            Self::BaumgartWingedEdge => "Historical edge-centric topological representation with predecessor/successor navigation.",
            Self::HalfFacePolyhedral => "3D volumetric polyhedral cellular mesh for destruction simulation and solid Voronoi fracture.",
            Self::OpenVdbLevelSet => "Sparse hierarchical 8x8x8 leaf brick distance field for fail-proof volumetric CSG booleans.",
            Self::NanoVdbBuffer => "Contiguous linear byte buffer layout matching Ken Museth's NanoVDB standard for GPU raymarching.",
            Self::MeshletDag => "Virtualized cluster DAG with frustum/backface culling and continuous screen-space error LOD cuts.",
            Self::TrimmedNurbs => "Analytic mathematical bicubic B-spline surface patches with exact G1/G2 boundary continuity.",
        }
    }

    /// Estimated theoretical memory footprint in bytes per triangle
    pub fn memory_bytes_per_triangle(&self) -> usize {
        match self {
            Self::BMeshHalfEdge => 96,
            Self::CornerTable => 24,
            Self::WeilerRadialEdge => 120,
            Self::BaumgartWingedEdge => 80,
            Self::HalfFacePolyhedral => 160,
            Self::OpenVdbLevelSet => 16, // Sparse active voxels
            Self::NanoVdbBuffer => 8,    // Packed contiguous leaf memory
            Self::MeshletDag => 32,      // Cluster index array + DAG metadata
            Self::TrimmedNurbs => 64,    // 16 control points per bicubic patch
        }
    }

    pub fn is_volumetric(&self) -> bool {
        matches!(
            self,
            Self::HalfFacePolyhedral | Self::OpenVdbLevelSet | Self::NanoVdbBuffer
        )
    }

    pub fn is_manifold_only(&self) -> bool {
        matches!(
            self,
            Self::BMeshHalfEdge | Self::CornerTable | Self::BaumgartWingedEdge
        )
    }

    pub fn supports_dynamic_sculpting(&self) -> bool {
        matches!(self, Self::CornerTable | Self::BMeshHalfEdge)
    }

    pub fn supports_gpu_raymarching(&self) -> bool {
        matches!(
            self,
            Self::NanoVdbBuffer | Self::OpenVdbLevelSet | Self::MeshletDag
        )
    }
}

/// Options configuring cross-kernel representation conversion
#[derive(Debug, Clone)]
pub struct BridgeOptions {
    /// Target voxel size for level set voxelization (OpenVDB / NanoVDB)
    pub voxel_size: f32,
    /// Narrow-band half width in voxels
    pub narrow_band_voxels: f32,
    /// Cluster triangle maximum for meshlet generation
    pub max_cluster_triangles: usize,
    /// Target quad resolution per NURBS patch
    pub nurbs_tessellation_subdivisions: usize,
    /// Whether to unzip non-manifold edges to manifold shells when converting to BMesh
    pub unzip_non_manifold: bool,
}

impl Default for BridgeOptions {
    fn default() -> Self {
        Self {
            voxel_size: 0.08,
            narrow_band_voxels: 3.0,
            max_cluster_triangles: 128,
            nurbs_tessellation_subdivisions: 8,
            unzip_non_manifold: true,
        }
    }
}

/// Verification and fidelity audit report comparing source and converted representations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeAuditReport {
    pub source_rep: KernelRepresentation,
    pub target_rep: KernelRepresentation,
    pub source_vertex_count: usize,
    pub target_vertex_count: usize,
    pub source_face_count: usize,
    pub target_face_count: usize,
    pub euler_characteristic: i32,
    pub is_manifold: bool,
    pub topological_fidelity: f32,
    pub memory_reduction_percent: f32,
}
