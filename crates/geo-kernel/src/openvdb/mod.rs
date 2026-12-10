//! OpenVDB Sparse Volumetric Grid Engine & NanoVDB GPU Buffer Architecture.
//!
//! Provides:
//! - Sparse hierarchical 8x8x8 leaf brick storage (`VdbGrid`, `VdbLeafBrick`).
//! - Narrow-band Level Set Signed Distance Field (SDF) voxelization (`mesh_to_level_set`).
//! - Volumetric CSG Boolean modeling (Union, Intersection, Difference, Smooth Union).
//! - Morphological filters (Dilate, Erode, Laplacian Smooth).
//! - Ken Museth's NanoVDB standard contiguous byte buffer layout (`NanoGridBuffer`, `NanoGridHeader`).
//! - High-precision Marching Cubes isosurface polygonization.

pub mod csg;
pub mod grid;
pub mod isosurface;
pub mod level_set;
pub mod nanovdb;
pub mod vdb_sculpt;

pub use csg::{
    vdb_close_gaps, vdb_crop_plane, vdb_csg_boolean, vdb_dilate, vdb_erode, vdb_hollow_shell,
    vdb_open_despike, vdb_smooth_filter, vdb_symmetrize_axis, vdb_symmetrize_x, VdbBooleanOp,
};
pub use grid::{
    VdbGrid, VdbGridType, VdbLeafBrick, VolumeGenerators, VolumetricSample, BRICK_DIM, BRICK_SIZE,
};
pub use isosurface::{SurfaceNetCell, VdbIsosurfaceCache};
pub use level_set::{
    create_level_set_box, create_level_set_capsule, create_level_set_sphere,
    create_level_set_torus, mesh_to_level_set, LevelSetConfig,
};
pub use nanovdb::{
    NanoGridBuffer, NanoGridHeader, NanoPackedBrick, NANOVDB_MAGIC, NANOVDB_VERSION_MAJOR,
    NANOVDB_VERSION_MINOR,
};

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Vec3;

    #[test]
    fn test_vdb_sparse_brick_storage() {
        let mut grid = VdbGrid::new("Smoke", 0.1);
        assert_eq!(grid.active_brick_count(), 0);

        grid.set_grid_voxel(0, 0, 0, 1.5);
        grid.set_grid_voxel(15, 20, 30, 2.0);
        assert_eq!(grid.active_brick_count(), 2);

        assert!((grid.get_grid_voxel(0, 0, 0) - 1.5).abs() < 1e-4);
        assert!((grid.get_grid_voxel(15, 20, 30) - 2.0).abs() < 1e-4);
        assert_eq!(grid.get_grid_voxel(100, 100, 100), 0.0);
    }

    #[test]
    fn test_vdb_trilinear_sampling() {
        let mut grid = VdbGrid::new("Fog", 1.0);
        grid.set_grid_voxel(0, 0, 0, 1.0);
        grid.set_grid_voxel(1, 0, 0, 1.0);

        let mid = grid.sample_density(Vec3::new(0.5, 0.0, 0.0));
        assert!((mid - 1.0).abs() < 1e-4);

        let quarter = grid.sample_density(Vec3::new(0.5, 0.5, 0.0));
        assert!(quarter < 1.0 && quarter > 0.0);
    }

    #[test]
    fn test_vdb_level_set_sphere_and_box() {
        let sphere = create_level_set_sphere(Vec3::ZERO, 1.0, 0.1, 3.0);
        assert_eq!(sphere.grid_type, VdbGridType::LevelSetSdf);
        assert!(sphere.active_brick_count() > 0);

        // Center should be negative (inside sphere)
        let inside = sphere.sample_density(Vec3::ZERO);
        assert!(inside < 0.0);

        // Surface point (1.0, 0, 0) should be near zero
        let surface = sphere.sample_density(Vec3::new(1.0, 0.0, 0.0));
        assert!(surface.abs() < 0.15);

        // Outside point (2.0, 0, 0) should be positive
        let outside = sphere.sample_density(Vec3::new(2.0, 0.0, 0.0));
        assert!(outside > 0.0);
    }

    #[test]
    fn test_vdb_csg_boolean_operations() {
        let sphere_a = create_level_set_sphere(Vec3::new(-0.3, 0.0, 0.0), 0.8, 0.1, 3.0);
        let sphere_b = create_level_set_sphere(Vec3::new(0.3, 0.0, 0.0), 0.8, 0.1, 3.0);

        // Union: min(A, B)
        let union_grid = vdb_csg_boolean(&sphere_a, &sphere_b, VdbBooleanOp::Union, 0.0);
        assert!(union_grid.active_brick_count() > 0);
        // At origin, inside both spheres -> negative
        assert!(union_grid.sample_density(Vec3::ZERO) < 0.0);

        // Difference: max(A, -B)
        let diff_grid = vdb_csg_boolean(&sphere_a, &sphere_b, VdbBooleanOp::Difference, 0.0);
        assert!(diff_grid.active_brick_count() > 0);
        // At (0.3, 0, 0) inside B, should be outside difference -> positive
        assert!(diff_grid.sample_density(Vec3::new(0.3, 0.0, 0.0)) > 0.0);

        // Smooth Union
        let smooth_grid = vdb_csg_boolean(&sphere_a, &sphere_b, VdbBooleanOp::SmoothUnion, 0.2);
        assert!(smooth_grid.active_brick_count() > 0);
    }

    #[test]
    fn test_vdb_nanovdb_buffer_serialization_roundtrip() {
        let grid = create_level_set_sphere(Vec3::ZERO, 1.0, 0.1, 3.0);
        let nano_buf = NanoGridBuffer::from_vdb_grid(&grid);

        assert_eq!(nano_buf.header.magic, NANOVDB_MAGIC);
        assert_eq!(nano_buf.bricks.len(), grid.active_brick_count());

        // Test sample on nano buffer
        let d_grid = grid.sample_density(Vec3::new(0.5, 0.0, 0.0));
        let d_nano = nano_buf.sample(Vec3::new(0.5, 0.0, 0.0));
        assert!((d_grid - d_nano).abs() < 1e-3);

        // Serialize to bytes and deserialize
        let bytes = nano_buf.to_bytes();
        let restored = NanoGridBuffer::from_bytes(&bytes).expect("Valid NanoVDB byte stream");
        assert_eq!(restored.header.magic, NANOVDB_MAGIC);
        assert_eq!(restored.bricks.len(), nano_buf.bricks.len());
        assert!((restored.sample(Vec3::new(0.5, 0.0, 0.0)) - d_grid).abs() < 1e-3);
    }

    #[test]
    fn test_vdb_morphological_dilation_and_erosion() {
        let grid = create_level_set_sphere(Vec3::ZERO, 1.0, 0.1, 3.0);
        let dilated = vdb_dilate(&grid, 0.2);
        let eroded = vdb_erode(&grid, 0.2);

        // Point at 1.1 was outside (d > 0); after dilation by 0.2 it becomes inside (d < 0)
        let pt = Vec3::new(1.1, 0.0, 0.0);
        assert!(grid.sample_density(pt) > 0.0);
        assert!(dilated.sample_density(pt) < 0.0);

        // Point at 0.9 was inside (d < 0); after erosion by 0.2 it becomes outside (d > 0)
        let pt_in = Vec3::new(0.9, 0.0, 0.0);
        assert!(grid.sample_density(pt_in) < 0.0);
        assert!(eroded.sample_density(pt_in) > 0.0);
    }

    #[test]
    fn test_vdb_isosurface_extraction() {
        let cloud = VolumeGenerators::create_cumulus_cloud(Vec3::ZERO, 2.0, 1.0, 0.5);
        let mesh = cloud.extract_isosurface(0.4);
        assert!(mesh.vertex_count() > 0);
        assert!(mesh.face_count() > 0);
    }
}
