//! Volumetric CSG Operations & Morphological Level Set Filters.

use super::grid::{VdbGrid, BRICK_DIM};
use std::collections::HashSet;

/// Supported Volumetric CSG Boolean Operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdbBooleanOp {
    Union,
    Intersection,
    Difference,
    SmoothUnion,
}

/// Executes a volumetric CSG Boolean operation between two LevelSet VdbGrids.
pub fn vdb_csg_boolean(a: &VdbGrid, b: &VdbGrid, op: VdbBooleanOp, smooth_radius: f32) -> VdbGrid {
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

/// Hollows a solid level-set into a shell of the given wall thickness (`thickness > 0`).
pub fn vdb_hollow_shell(grid: &VdbGrid, thickness: f32) -> VdbGrid {
    let t = thickness.max(grid.voxel_size * 0.5);
    let inner = vdb_erode(grid, t);
    vdb_csg_boolean(grid, &inner, VdbBooleanOp::Difference, 0.0)
}

/// Mirrors the level-set across `axis` (`0=X, 1=Y, 2=Z`; `pos_to_neg`: `+ -> -`, else `- -> +`).
pub fn vdb_symmetrize_axis(grid: &VdbGrid, axis: u8, pos_to_neg: bool) -> VdbGrid {
    let hw = (grid.background_value / grid.voxel_size.max(1e-5)).max(1.0);
    let mut result = VdbGrid::new_level_set(&grid.name, grid.voxel_size, hw);
    result.background_value = grid.background_value;

    for (&(bx, by, bz), brick) in &grid.bricks {
        let base_x = bx * BRICK_DIM as i32;
        let base_y = by * BRICK_DIM as i32;
        let base_z = bz * BRICK_DIM as i32;

        for lx in 0..BRICK_DIM {
            let gx = base_x + lx as i32;
            for ly in 0..BRICK_DIM {
                let gy = base_y + ly as i32;
                for lz in 0..BRICK_DIM {
                    let gz = base_z + lz as i32;
                    let coord = match axis {
                        1 => gy,
                        2 => gz,
                        _ => gx,
                    };
                    let keep = if pos_to_neg { coord >= 0 } else { coord <= 0 };
                    if !keep {
                        continue;
                    }
                    let val = brick.get(lx, ly, lz);
                    if (val - grid.background_value).abs() > 1e-6 {
                        result.set_grid_voxel(gx, gy, gz, val);
                        let (mx, my, mz) = match axis {
                            1 => (gx, -gy, gz),
                            2 => (gx, gy, -gz),
                            _ => (-gx, gy, gz),
                        };
                        result.set_grid_voxel(mx, my, mz, val);
                    }
                }
            }
        }
    }

    result
}

/// Mirrors the level-set across X = 0 (`pos_to_neg`: `+X -> -X`, else `-X -> +X`).
pub fn vdb_symmetrize_x(grid: &VdbGrid, pos_to_neg: bool) -> VdbGrid {
    vdb_symmetrize_axis(grid, 0, pos_to_neg)
}

/// Clips the level-set against a half-space plane (`(p - plane_point).dot(plane_normal) <= 0`).
pub fn vdb_crop_plane(
    grid: &VdbGrid,
    plane_point: core_math::Vec3,
    plane_normal: core_math::Vec3,
) -> VdbGrid {
    let n = plane_normal.normalize_or_zero();
    if n.length_squared() < 1e-6 {
        return grid.clone();
    }
    let hw = (grid.background_value / grid.voxel_size.max(1e-5)).max(1.0);
    let vs = grid.voxel_size;
    let mut result = VdbGrid::new_level_set(&grid.name, vs, hw);
    result.background_value = grid.background_value;

    for (&(bx, by, bz), brick) in &grid.bricks {
        let base_x = bx * BRICK_DIM as i32;
        let base_y = by * BRICK_DIM as i32;
        let base_z = bz * BRICK_DIM as i32;
        for lx in 0..BRICK_DIM {
            let gx = base_x + lx as i32;
            for ly in 0..BRICK_DIM {
                let gy = base_y + ly as i32;
                for lz in 0..BRICK_DIM {
                    let gz = base_z + lz as i32;
                    let d = brick.get(lx, ly, lz);
                    let wp = core_math::Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                    let d_plane = (wp - plane_point).dot(n);
                    let clipped = d.max(d_plane).clamp(-grid.background_value, grid.background_value);
                    if (clipped - grid.background_value).abs() > 1e-6 {
                        result.set_grid_voxel(gx, gy, gz, clipped);
                    }
                }
            }
        }
    }
    result
}

/// Morphological closing (dilate then erode) to seal pinholes and bridge small gaps.
pub fn vdb_close_gaps(grid: &VdbGrid, offset_dist: f32) -> VdbGrid {
    let dilated = vdb_dilate(grid, offset_dist);
    vdb_erode(&dilated, offset_dist)
}

/// Morphological opening (erode then dilate) to remove thin floating spikes and artifacts.
pub fn vdb_open_despike(grid: &VdbGrid, offset_dist: f32) -> VdbGrid {
    let eroded = vdb_erode(grid, offset_dist);
    vdb_dilate(&eroded, offset_dist)
}
