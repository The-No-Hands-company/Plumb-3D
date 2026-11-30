//! # Generative Design & Topology Optimization Subsystem
//!
//! Subsystem providing SIMP compliance minimization under volume constraints,
//! spatial sensitivity filtering for checkerboard prevention, organic surface
//! boundary reconstruction, and load-path lattice generation.

pub mod config;
pub mod filter;
pub mod reconstruct;
pub mod simp;

pub use config::{LatticeConfig, LatticeType, TopologyOptimizationConfig};
pub use filter::{FilterNeighbor, SpatialSensitivityFilter};
pub use reconstruct::GenerativeReconstructor;
pub use simp::{OptimizationStepRecord, SimpOptimizer, TopologyOptimizationReport};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fea::{AppliedLoad, FeaConfig, FeaMaterial, SupportConstraint, TetMesh};
    use crate::primitives::Primitives;
    use core_math::Vec3;

    #[test]
    fn test_spatial_sensitivity_filter() {
        let centroids = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(50.0, 50.0, 50.0), // isolated
        ];

        let filter = SpatialSensitivityFilter::build(&centroids, 12.0);
        assert_eq!(filter.neighbors.len(), 4);
        assert!(filter.neighbors[0].len() >= 2); // sees 0, 1, 2

        let densities = vec![0.5, 0.5, 0.5, 0.5];
        let raw_sens = vec![-10.0, -2.0, -1.0, -100.0];
        let mut filtered = vec![0.0; 4];

        filter.apply_sensitivity_filter(&densities, &raw_sens, &mut filtered);
        assert!(filtered[0] < 0.0);
    }

    #[test]
    fn test_simp_optimization_cube() {
        let cube_mesh = Primitives::create_cube(10.0);
        let tet_mesh = TetMesh::from_surface_mesh(&cube_mesh);
        assert!(!tet_mesh.elements.is_empty());

        let fea_config = FeaConfig {
            material: FeaMaterial::structural_steel(),
            supports: vec![SupportConstraint::new_fixed(vec![0, 1, 2, 3])],
            loads: vec![AppliedLoad::new(
                Vec3::new(0.0, 0.0, -100.0),
                vec![4, 5, 6, 7],
            )],
            include_gravity: false,
            deformation_scale: 1.0,
        };

        let mut opt_config = TopologyOptimizationConfig::default();
        opt_config.max_iterations = 6;
        opt_config.target_volume_fraction = 0.50;

        let report = SimpOptimizer::optimize(&tet_mesh, &fea_config, &opt_config)
            .expect("SIMP optimization should succeed");

        assert_eq!(report.element_densities.len(), tet_mesh.elements.len());
        assert_eq!(report.node_densities.len(), tet_mesh.nodes.len());
        assert!(report.final_volume_fraction <= 0.65);
        assert!(!report.iteration_history.is_empty());

        // Reconstruct solid mesh
        let solid_mesh = GenerativeReconstructor::reconstruct_solid_mesh(
            &tet_mesh,
            &report.element_densities,
            opt_config.solid_threshold,
            &[],
            1,
        );
        assert!(!solid_mesh.vertices.is_empty());
        assert!(!solid_mesh.faces.is_empty());
    }

    #[test]
    fn test_simp_preserves_and_lattice() {
        let cube_mesh = Primitives::create_cube(12.0);
        let tet_mesh = TetMesh::from_surface_mesh(&cube_mesh);

        let fea_config = FeaConfig {
            material: FeaMaterial::aluminum_6061(),
            supports: vec![SupportConstraint::new_fixed(vec![0])],
            loads: vec![AppliedLoad::new(Vec3::new(0.0, 50.0, 0.0), vec![1])],
            include_gravity: false,
            deformation_scale: 1.0,
        };

        let mut opt_config = TopologyOptimizationConfig::default();
        opt_config.max_iterations = 4;
        opt_config.preserve_node_indices = vec![0, 1];

        let report = SimpOptimizer::optimize(&tet_mesh, &fea_config, &opt_config).unwrap();
        // Preserved nodes should have high density
        assert!(report.node_densities[0] >= 0.8);

        // Test lattice infill generation
        let lattice_cfg = LatticeConfig::default();
        let lattice_mesh = GenerativeReconstructor::generate_lattice_mesh(
            &tet_mesh,
            &report.element_densities,
            &lattice_cfg,
        );
        assert!(lattice_mesh.vertices.is_empty() || !lattice_mesh.faces.is_empty());
    }
}
