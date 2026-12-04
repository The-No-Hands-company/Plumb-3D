use super::types::Meshlet;
use core_math::Vec3;

/// A node in the hierarchical meshlet DAG representing a cluster at a specific level of detail
#[derive(Debug, Clone, PartialEq)]
pub struct MeshletDagNode {
    /// Unique index of this node in the DAG
    pub id: u32,
    /// Hierarchical level (0 = leaf / highest detail, 1, 2, ... = coarser parents)
    pub level: usize,
    /// The geometric meshlet cluster payload
    pub meshlet: Meshlet,
    /// Direct child node IDs in the DAG (finer level, level - 1)
    pub children: Vec<u32>,
    /// Direct parent node IDs in the DAG (coarser level, level + 1)
    pub parents: Vec<u32>,
    /// Geometric simplification error (Hausdorff / QEM distance) of this cluster relative to base geometry
    pub cluster_error: f32,
    /// Maximum geometric error of this node's parents (f32::INFINITY for root nodes)
    pub parent_error: f32,
    /// Bounding sphere: (center [x, y, z], radius r) enclosing this cluster
    pub bounding_sphere: ([f32; 3], f32),
    /// Bounding sphere enclosing all parents of this cluster
    pub parent_bounding_sphere: ([f32; 3], f32),
}

impl MeshletDagNode {
    /// Returns the center of the bounding sphere as a Vec3
    pub fn sphere_center(&self) -> Vec3 {
        Vec3::from_slice(&self.bounding_sphere.0)
    }

    /// Returns the radius of the bounding sphere
    pub fn sphere_radius(&self) -> f32 {
        self.bounding_sphere.1
    }

    /// Returns the center of the parent bounding sphere as a Vec3
    pub fn parent_sphere_center(&self) -> Vec3 {
        Vec3::from_slice(&self.parent_bounding_sphere.0)
    }

    /// Returns the radius of the parent bounding sphere
    pub fn parent_sphere_radius(&self) -> f32 {
        self.parent_bounding_sphere.1
    }

    /// Number of micro-triangles in this node's meshlet
    pub fn triangle_count(&self) -> usize {
        self.meshlet.triangle_count()
    }

    /// Number of unique vertices in this node's meshlet
    pub fn vertex_count(&self) -> usize {
        self.meshlet.vertex_count()
    }
}

/// A collection of node IDs grouped at a single hierarchical LOD level
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MeshletDagLevel {
    pub level: usize,
    pub node_ids: Vec<u32>,
}

/// A complete Hierarchical Meshlet Directed Acyclic Graph (DAG) for continuous virtualized LOD
#[derive(Debug, Clone, Default)]
pub struct MeshletDag {
    /// All nodes stored contiguously by node ID
    pub nodes: Vec<MeshletDagNode>,
    /// Grouping of node IDs by level (levels[0] = leaf level)
    pub levels: Vec<MeshletDagLevel>,
    /// Node IDs at the top-most (coarsest) level with no parents
    pub root_nodes: Vec<u32>,
    /// Node IDs at level 0 (full fidelity base geometry)
    pub leaf_nodes: Vec<u32>,
    /// Total triangles in the original unsimplified mesh
    pub base_triangles: usize,
    /// Total vertices in the original unsimplified mesh
    pub base_vertices: usize,
    /// Shared 3D vertex positions referenced by meshlet clusters
    pub positions: Vec<Vec3>,
}

impl MeshletDag {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            levels: Vec::new(),
            root_nodes: Vec::new(),
            leaf_nodes: Vec::new(),
            base_triangles: 0,
            base_vertices: 0,
            positions: Vec::new(),
        }
    }

    /// Returns a reference to a DAG node by ID if it exists
    #[must_use]
    pub fn get_node(&self, id: u32) -> Option<&MeshletDagNode> {
        self.nodes.get(id as usize)
    }

    /// Total number of nodes (clusters) across all LOD levels
    pub fn total_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Number of hierarchical levels in the DAG
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    /// Returns the node IDs for a specific level
    pub fn nodes_at_level(&self, level: usize) -> &[u32] {
        if level < self.levels.len() {
            &self.levels[level].node_ids
        } else {
            &[]
        }
    }
}

/// Result of evaluating a screen-space DAG cut
#[derive(Debug, Clone, Default)]
pub struct MeshletDagCut {
    /// Node IDs selected in this active cut
    pub selected_node_ids: Vec<u32>,
    /// The active meshlet clusters corresponding to the selected nodes
    pub active_clusters: Vec<Meshlet>,
    /// Total micro-triangles currently drawn
    pub active_triangles: usize,
    /// Total vertices in the active clusters
    pub active_vertices: usize,
    /// Base original triangle count before LOD simplification
    pub base_triangles: usize,
    /// Percentage reduction in triangle count vs base geometry (0.0 to 100.0)
    pub reduction_percentage: f32,
    /// Number of clusters selected per level: (level, cluster_count)
    pub level_distribution: Vec<(usize, usize)>,
}
