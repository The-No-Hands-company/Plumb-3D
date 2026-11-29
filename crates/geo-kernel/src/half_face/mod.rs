//! Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh) & Voronoi Fracture Kernel
//!
//! Extends topological representations to 3D volumetric cells (tetrahedra, hexahedra,
//! arbitrary Voronoi polyhedra) by pairing opposite directed half-faces across cells.

pub mod boundary;
pub mod builder;
pub mod ifs;
pub mod types;
pub mod voronoi;

pub use boundary::VolumetricBoundaryExtractor;
pub use builder::HalfFaceBuilder;
pub use ifs::{IfsAdjacencyCache, IndexedFaceSet};
pub use types::{
    CellHandle, FaceHandle, HalfEdgeHandle, HalfFaceHandle, HalfFaceMesh, VertexHandle,
    VolumetricCell, VolumetricHalfEdge, VolumetricHalfFace, VolumetricVertex,
};
pub use voronoi::{SeedDistribution, VoronoiFractureConfig, VoronoiFractureEngine};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use core_math::Vec3;

    #[test]
    fn test_half_face_tetrahedron() {
        let (mesh, cell) = HalfFaceBuilder::create_tetrahedron(
            Vec3::ZERO,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
        );

        assert_eq!(mesh.vertex_count(), 4);
        assert_eq!(mesh.half_edge_count(), 12);
        assert_eq!(mesh.face_count(), 4);
        assert_eq!(mesh.cell_count(), 1);

        // Volume of standard unit tetrahedron is 1/6
        let vol = mesh.cells[cell.0 as usize].volume;
        assert!((vol - 1.0 / 6.0).abs() < 1e-4);

        // Extract boundary surface
        let bmesh = VolumetricBoundaryExtractor::extract_boundary_bmesh(&mesh);
        assert_eq!(bmesh.faces.len(), 4);
        assert_eq!(bmesh.vertices.len(), 4);
    }

    #[test]
    fn test_half_face_hexahedron() {
        let (mesh, cell) = HalfFaceBuilder::create_hexahedron(
            Vec3::splat(-1.0),
            Vec3::splat(1.0),
        );

        assert_eq!(mesh.vertex_count(), 8);
        assert_eq!(mesh.half_edge_count(), 24);
        assert_eq!(mesh.face_count(), 6);
        assert_eq!(mesh.cell_count(), 1);

        let vol = mesh.cells[cell.0 as usize].volume;
        assert!((vol - 8.0).abs() < 1e-4);

        let bmesh = VolumetricBoundaryExtractor::extract_boundary_bmesh(&mesh);
        assert_eq!(bmesh.faces.len(), 6);
        assert_eq!(bmesh.vertices.len(), 8);
    }

    #[test]
    fn test_two_connected_hexahedra_boundary_extraction() {
        let mesh = HalfFaceBuilder::create_two_connected_hexahedra();

        assert_eq!(mesh.cell_count(), 2);
        assert_eq!(mesh.vertex_count(), 12);

        // Exterior boundary extraction should exclude the internal shared face
        let bmesh = VolumetricBoundaryExtractor::extract_boundary_bmesh(&mesh);
        // Each cube has 6 faces; 1 shared face between them => 6 + 6 - 2 = 10 boundary faces
        assert_eq!(bmesh.faces.len(), 10);
    }

    #[test]
    fn test_voronoi_solid_fracture() {
        let cube = Primitives::create_cube(2.0);
        let config = VoronoiFractureConfig {
            cell_count: 8,
            distribution: SeedDistribution::Uniform,
            random_seed: 12345,
            explosion_distance: 0.5,
        };

        let shards = VoronoiFractureEngine::fracture_to_shards(&cube, config);
        assert_eq!(shards.len(), 8);

        for shard in &shards {
            assert!(!shard.vertices.is_empty());
            assert!(!shard.faces.is_empty());
        }
    }

    #[test]
    fn test_indexed_face_set_roundtrip_and_lazy_adjacency() {
        let cube = Primitives::create_cube(2.0);
        let ifs = IndexedFaceSet::from_bmesh(&cube);

        assert_eq!(ifs.vertex_count(), cube.vertices.len());
        assert_eq!(ifs.face_count(), cube.faces.len());

        let adj = ifs.compute_adjacency_cache();
        assert_eq!(adj.vertex_to_faces.len(), ifs.vertex_count());
        assert_eq!(adj.face_to_faces.len(), ifs.face_count());

        // Roundtrip back to BMesh
        let roundtrip = ifs.to_bmesh();
        assert_eq!(roundtrip.vertices.len(), cube.vertices.len());
        assert_eq!(roundtrip.faces.len(), cube.faces.len());
    }
}
