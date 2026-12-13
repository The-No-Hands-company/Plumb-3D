//! Multi-Body CAD Assemblies & Kinematic Mates Inspector Panel.
//! Provides joint mate definition, degrees-of-freedom tracking, kinematic joint actuation,
//! 3D interference/clash detection, and exploded view scrubbing.

use geo_kernel::ClashResult;
use graph_engine::NodeId;

/// Persistent UI state for the assembly panel
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AssemblyUiState {
    pub parent_node: Option<NodeId>,
    pub child_node: Option<NodeId>,
    pub mate_type_idx: usize,
    pub is_anti_aligned: bool,
    pub mate_offset: f32,
    pub revolute_angle_deg: f32,
    pub prismatic_slide: f32,
    pub clash_tolerance: f32,
    pub last_clashes: Vec<ClashResult>,
    pub explosion_factor: f32,
    pub explosion_distance: f32,
    pub explosion_axis: usize,
    pub show_trail_lines: bool,
    pub grounded_nodes: std::collections::HashSet<NodeId>,
}

impl Default for AssemblyUiState {
    fn default() -> Self {
        Self {
            parent_node: None,
            child_node: None,
            mate_type_idx: 0,
            is_anti_aligned: true,
            mate_offset: 0.0,
            revolute_angle_deg: 0.0,
            prismatic_slide: 0.0,
            clash_tolerance: 0.01,
            last_clashes: Vec::new(),
            explosion_factor: 0.0,
            explosion_distance: 50.0,
            explosion_axis: 1, // Y
            show_trail_lines: true,
            grounded_nodes: std::collections::HashSet::new(),
        }
    }
}

