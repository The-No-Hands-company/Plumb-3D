//! Generative Design & SIMP Topology Optimization Configurations.
//!
//! Provides configuration structures for Solid Isotropic Material with Penalization
//! (SIMP), compliance minimization under volume fraction constraints, and
//! load-path aligned organic lattice structures.

use serde::{Deserialize, Serialize};

/// Type of organic or periodic lattice infill structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LatticeType {
    /// Organic stress-aligned strut network.
    OrganicStrut,
    /// Triply Periodic Minimal Surface (TPMS) Gyroid.
    Gyroid,
    /// Diamond Schwarz-D minimal surface.
    Diamond,
}

/// Configuration settings for generative lattice infill generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatticeConfig {
    /// Lattice architecture type.
    pub lattice_type: LatticeType,
    /// Unit cell size in millimeters.
    pub cell_size_mm: f32,
    /// Nominal strut or wall thickness in millimeters.
    pub strut_thickness_mm: f32,
    /// Minimum density threshold below which lattice is completely void.
    pub void_threshold: f32,
    /// Maximum density threshold above which material is fully solid.
    pub solid_threshold: f32,
}

impl Default for LatticeConfig {
    fn default() -> Self {
        Self {
            lattice_type: LatticeType::OrganicStrut,
            cell_size_mm: 10.0,
            strut_thickness_mm: 1.5,
            void_threshold: 0.15,
            solid_threshold: 0.70,
        }
    }
}

/// Configuration parameters for SIMP Topology Optimization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopologyOptimizationConfig {
    /// Target solid volume fraction $V_f \in (0.0, 1.0)$ (e.g. 0.40 for 60% weight reduction).
    pub target_volume_fraction: f32,
    /// SIMP material penalization power $p \ge 1.0$ (typically $3.0$).
    pub penalization_power: f32,
    /// Mesh-independent sensitivity filter radius in millimeters ($R_{min}$).
    pub filter_radius_mm: f32,
    /// Maximum optimization iterations before stopping (typically 30–50).
    pub max_iterations: usize,
    /// Move limit per iteration $m$ for design variable stability (typically 0.2).
    pub move_limit: f32,
    /// Minimum void element density $\rho_{min} > 0$ to prevent stiffness singularity (e.g. 0.001).
    pub min_density: f32,
    /// Convergence tolerance for maximum density change $\Delta \rho_{max}$.
    pub convergence_tolerance: f32,
    /// Threshold density above which elements are classified as solid during reconstruction.
    pub solid_threshold: f32,
    /// Node indices designated as non-design preserve regions (clamped to $\rho = 1.0$).
    pub preserve_node_indices: Vec<usize>,
    /// Optional lattice infill configuration.
    pub lattice: Option<LatticeConfig>,
}

impl Default for TopologyOptimizationConfig {
    fn default() -> Self {
        Self {
            target_volume_fraction: 0.40,
            penalization_power: 3.0,
            filter_radius_mm: 12.0,
            max_iterations: 35,
            move_limit: 0.20,
            min_density: 0.001,
            convergence_tolerance: 0.01,
            solid_threshold: 0.40,
            preserve_node_indices: Vec::new(),
            lattice: None,
        }
    }
}

impl TopologyOptimizationConfig {
    /// Creates a lightweight aerospace / performance configuration (30% volume fraction).
    pub fn lightweight(filter_radius_mm: f32) -> Self {
        Self {
            target_volume_fraction: 0.30,
            filter_radius_mm: filter_radius_mm.max(1.0),
            ..Default::default()
        }
    }

    /// Creates a heavy-duty structural configuration (50% volume fraction).
    pub fn heavy_duty(filter_radius_mm: f32) -> Self {
        Self {
            target_volume_fraction: 0.50,
            filter_radius_mm: filter_radius_mm.max(1.0),
            ..Default::default()
        }
    }
}
