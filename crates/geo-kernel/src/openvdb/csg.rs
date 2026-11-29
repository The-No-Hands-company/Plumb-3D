//! Volumetric CSG Operations & Morphological Level Set Filters.

use std::collections::HashSet;
use super::grid::{VdbGrid, BRICK_DIM};

/// Supported Volumetric CSG Boolean Operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdbBooleanOp {
    Union,
    Intersection,
    Difference,
    SmoothUnion,
}

/// Executes a volumetric CSG Boolean operation between two LevelSet VdbGrids.
pub fn vdb_csg_boolean(
    a: &VdbGrid,
    b: &VdbGrid,
    op: VdbBooleanOp,
    smooth_radius: f32,
) -> VdbGrid {
    let vs = a.voxel_size.min(b.voxel_size);
    let mut result = VdbGrid::new_level_set(
        format!("{}_{:?}", a.name, op),
        vs,
        (a.background_value / a.voxel_size).max(3.0),
    );

    // Collect all brick coordinates present in either grid A or grid B
    let mut all_bricks = HashSet::new();
    for &k in a.bricks.keys() {
        all_bricks.insert(k);
    }
    for &k in b.bricks.keys() {
        all_bricks.insert(k);
    }

    for (bx, by, bz) in all_bricks {
        let base_x = bx * BRICK_DIM as i32;
        let base_y = by * BRICK_DIM as i32;
        let base_z = bz * BRICK_DIM as i32;

        for lx in 0..BRICK_DIM {
            for ly in 0..BRICK_DIM {
                for lz in 0..BRICK_DIM {
                    let gx = base_x + lx as i32;
                    let gy = base_y + ly as i32;
                    let gz = base_z + lz as i32;

                    let d_a = a.get_grid_voxel(gx, gy, gz);
                    let d_b = b.get_grid_voxel(gx, gy, gz);

                    let res_val = match op {
                        VdbBooleanOp::Union => d_a.min(d_b),
                        VdbBooleanOp::Intersection => d_a.max(d_b),
                        VdbBooleanOp::Difference => d_a.max(-d_b),
                        VdbBooleanOp::SmoothUnion => {
                            let k = smooth_radius.max(0.001);
                            let h = (k - (d_a - d_b).abs()).max(0.0) / k;
                            d_a.min(d_b) - h * h * k * 0.25
                        }
                    };

                    if res_val.abs() <= result.background_value {
                        result.set_grid_voxel(gx, gy, gz, res_val);
                    }
                }
            }
        }
    }

    result
}

/// Dilates a level set surface outward by offsetting distance values.
pub fn vdb_dilate(grid: &VdbGrid, offset_dist: f32) -> VdbGrid {
    let mut result = grid.clone();
    for brick in result.bricks.values_mut() {
        for v in &mut brick.values {
            *v -= offset_dist;
        }
    }
    result
}

/// Erodes a level set surface inward by offsetting distance values.
pub fn vdb_erode(grid: &VdbGrid, offset_dist: f32) -> VdbGrid {
    let mut result = grid.clone();
    for brick in result.bricks.values_mut() {
        for v in &mut brick.values {
            *v += offset_dist;
        }
    }
    result
}

/// Performs discrete 6-neighbor spatial Laplacian smoothing on active voxels.
pub fn vdb_smooth_filter(grid: &VdbGrid, iterations: usize) -> VdbGrid {
    let mut current = grid.clone();

    for _ in 0..iterations {
        let mut next = current.clone();

        for (&(bx, by, bz), brick) in &current.bricks {
            let base_x = bx * BRICK_DIM as i32;
            let base_y = by * BRICK_DIM as i32;
            let base_z = bz * BRICK_DIM as i32;

            for lx in 0..BRICK_DIM {
                for ly in 0..BRICK_DIM {
                    for lz in 0..BRICK_DIM {
                        let gx = base_x + lx as i32;
                        let gy = base_y + ly as i32;
                        let gz = base_z + lz as i32;

                        let c = brick.get(lx, ly, lz);
                        let n_px = current.get_grid_voxel(gx + 1, gy, gz);
                        let n_nx = current.get_grid_voxel(gx - 1, gy, gz);
                        let n_py = current.get_grid_voxel(gx, gy + 1, gz);
                        let n_ny = current.get_grid_voxel(gx, gy - 1, gz);
                        let n_pz = current.get_grid_voxel(gx, gy, gz + 1);
                        let n_nz = current.get_grid_voxel(gx, gy, gz - 1);

                        let avg = (n_px + n_nx + n_py + n_ny + n_pz + n_nz) / 6.0;
                        let smoothed = c * 0.5 + avg * 0.5;

                        next.set_grid_voxel(gx, gy, gz, smoothed);
                    }
                }
            }
        }
        current = next;
    }

    current
}
