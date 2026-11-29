//! Universal Multi-Kernel Geometry Bridge & Cross-Representation Matrix
//!
//! Provides high-fidelity, bidirectional cross-conversion across all 7 geometric modeling
//! kernels in Plumb 3D with topological verification audits and memory profiling.

pub mod converter;
pub mod types;

pub use converter::{BridgeContainer, UniversalGeometryBridge};
pub use types::{BridgeAuditReport, BridgeOptions, KernelRepresentation};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_bmesh_to_corner_table_roundtrip() {
        let cube = Primitives::create_cube(1.0);
        let options = BridgeOptions::default();

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::CornerTable,
            &options,
        )
        .expect("Corner-Table conversion should succeed");

        assert!(!converted.vertices.is_empty());
        assert!(!converted.faces.is_empty());
        assert!(audit.topological_fidelity > 0.7);
        assert_eq!(audit.target_rep, KernelRepresentation::CornerTable);
    }

    #[test]
    fn test_bmesh_to_radial_edge_roundtrip() {
        let cube = Primitives::create_cube(1.0);
        let options = BridgeOptions::default();

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::WeilerRadialEdge,
            &options,
        )
        .expect("Radial-Edge conversion should succeed");

        assert_eq!(converted.vertices.len(), cube.vertices.len());
        assert_eq!(converted.faces.len(), cube.faces.len());
        assert!(audit.is_manifold);
    }

    #[test]
    fn test_bmesh_to_winged_edge_roundtrip() {
        let cube = Primitives::create_cube(1.0);
        let options = BridgeOptions::default();

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::BaumgartWingedEdge,
            &options,
        )
        .expect("Winged-Edge conversion should succeed");

        assert_eq!(converted.vertices.len(), cube.vertices.len());
        assert_eq!(converted.faces.len(), cube.faces.len());
        assert!(audit.is_manifold);
    }

    #[test]
    fn test_bmesh_to_openvdb_roundtrip() {
        let sphere = Primitives::create_uv_sphere(1.0, 12, 12);
        let options = BridgeOptions {
            voxel_size: 0.1,
            narrow_band_voxels: 3.0,
            ..Default::default()
        };

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &sphere,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::OpenVdbLevelSet,
            &options,
        )
        .expect("OpenVDB conversion should succeed");

        assert!(!converted.faces.is_empty());
        assert!(audit.target_vertex_count > 0);
    }

    #[test]
    fn test_bmesh_to_meshlet_dag_conversion() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let options = BridgeOptions::default();

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &sphere,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::MeshletDag,
            &options,
        )
        .expect("Meshlet DAG conversion should succeed");

        assert!(!converted.faces.is_empty());
        assert!(audit.target_face_count > 0);
    }

    #[test]
    fn test_bmesh_to_nurbs_patches_and_tessellation() {
        let cube = Primitives::create_cube(1.0);
        let options = BridgeOptions {
            nurbs_tessellation_subdivisions: 4,
            ..Default::default()
        };

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::TrimmedNurbs,
            &options,
        )
        .expect("NURBS patches conversion should succeed");

        assert!(!converted.faces.is_empty());
        assert!(audit.target_face_count >= 6 * 16); // 6 faces * 4x4 quads
    }

    #[test]
    fn test_cross_kernel_audit_fidelity() {
        let cube = Primitives::create_cube(1.0);
        let audit = UniversalGeometryBridge::audit_conversion(
            &cube,
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::CornerTable,
        );

        assert_eq!(audit.euler_characteristic, 2);
        assert!(audit.is_manifold);
        assert!((audit.topological_fidelity - 1.0).abs() < 1e-4);
        assert!(audit.memory_reduction_percent > 70.0); // 96B -> 24B = 75% reduction
    }
}
