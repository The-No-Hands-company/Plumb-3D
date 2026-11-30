//! Universal CAD Certification, Topological Quality Audit & Performance Benchmarking
//!
//! Provides production verification and certification for solid models:
//! - Watertightness, 2-manifold verification, and Euler-Poincaré genus audit.
//! - Exact mass properties: surface area, volume, center of mass, 3x3 inertia tensor.
//! - Kernel execution benchmark suite and performance telemetry.

pub mod benchmark;
pub mod config;
pub mod mass_props;
pub mod topology;

pub use benchmark::{run_kernel_benchmarks, CadBenchmarkReport, SubsystemBenchmarkMetric};
pub use config::{CadAuditConfig, CadCertificationGrade, MaterialDensity};
pub use mass_props::{compute_mass_properties, CadMassProperties};
pub use topology::{audit_mesh_topology, CadTopologyAudit};

use crate::mesh::Mesh;
use serde::{Deserialize, Serialize};

/// Unified Comprehensive CAD Model Certification and Health Report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadAuditReport {
    /// Topological integrity and manifold audit
    pub topology: CadTopologyAudit,
    /// Physical mass properties and inertia tensor
    pub mass_properties: CadMassProperties,
    /// Certification grade and summary
    pub grade: CadCertificationGrade,
    /// Human-readable diagnosis bullet points
    pub diagnostics: Vec<String>,
}

/// Run complete CAD model certification audit on a mesh
pub fn audit_cad_model(mesh: &Mesh, config: &CadAuditConfig) -> CadAuditReport {
    let topology = audit_mesh_topology(mesh, config);
    let mass_properties = compute_mass_properties(mesh, config.material);

    let mut diagnostics = Vec::new();

    if topology.is_watertight {
        diagnostics.push("Topologically closed 2-manifold watertight solid shell.".into());
    } else {
        diagnostics.push(format!(
            "Open boundary detected: {} naked edges across {} boundary loops.",
            topology.naked_edge_count, topology.boundary_loop_count
        ));
    }

    if topology.non_manifold_edge_count > 0 {
        diagnostics.push(format!(
            "WARNING: {} non-manifold edges detected (edges shared by irregular face fans).",
            topology.non_manifold_edge_count
        ));
    }

    if topology.non_manifold_vertex_count > 0 {
        diagnostics.push(format!(
            "WARNING: {} non-manifold bowtie vertices detected.",
            topology.non_manifold_vertex_count
        ));
    }

    if topology.degenerate_face_count > 0 {
        diagnostics.push(format!(
            "WARNING: {} degenerate collapsed zero-area faces detected.",
            topology.degenerate_face_count
        ));
    }

    if topology.sliver_face_count > 0 {
        diagnostics.push(format!(
            "Notice: {} high-aspect-ratio sliver faces detected.",
            topology.sliver_face_count
        ));
    }

    diagnostics.push(format!(
        "Euler characteristic: chi = {} (Genus = {}).",
        topology.euler_characteristic, topology.genus
    ));

    diagnostics.push(format!(
        "Enclosed Volume: {:.4} m³, Total Mass: {:.2} kg ({}).",
        mass_properties.volume_m3,
        mass_properties.mass_kg,
        config.material.display_name()
    ));

    CadAuditReport {
        grade: topology.grade,
        topology,
        mass_properties,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::create_cube;

    #[test]
    fn test_watertight_cube_certification() {
        let cube = create_cube(1.0);
        let config = CadAuditConfig {
            material: MaterialDensity::Aluminum6061,
            ..Default::default()
        };
        let report = audit_cad_model(&cube, &config);

        assert_eq!(
            report.grade,
            CadCertificationGrade::GradeACertifiedWatertightSolid
        );
        assert!(report.topology.is_watertight);
        assert_eq!(report.topology.naked_edge_count, 0);
        assert_eq!(report.topology.genus, 0);
        assert_eq!(report.topology.euler_characteristic, 2); // V=8, E=12, F=6 -> 8-12+6=2
        assert!((report.mass_properties.volume_m3 - 1.0).abs() < 1e-3);
        assert!((report.mass_properties.mass_kg - 2700.0).abs() < 5.0);
        assert!(report.topology.quality_score >= 95.0);
    }

    #[test]
    fn test_mass_properties_inertia_parallel_axis() {
        let cube = create_cube(2.0); // Volume = 8.0 m^3
        let config = CadAuditConfig {
            material: MaterialDensity::StructuralSteel, // 7850 kg/m^3
            ..Default::default()
        };
        let report = audit_cad_model(&cube, &config);

        assert!((report.mass_properties.volume_m3 - 8.0).abs() < 1e-2);
        let expected_mass = 8.0 * 7850.0;
        assert!((report.mass_properties.mass_kg - expected_mass).abs() < 10.0);

        // A symmetric cube centered at (0,0,0) has Ixx = Iyy = Izz = (1/6) * M * L^2
        // L = 2, L^2 = 4 -> (4/6) * M = (2/3) * M
        let expected_i = (2.0 / 3.0) * expected_mass;
        assert!((report.mass_properties.inertia_centroid[0] - expected_i).abs() / expected_i < 0.1);
    }

    #[test]
    fn test_kernel_benchmarks_execution() {
        let report = run_kernel_benchmarks();
        assert_eq!(report.metrics.len(), 4);
        assert!(report.composite_score > 500);
        assert!(report.total_duration_ms > 0.0);
    }
}
