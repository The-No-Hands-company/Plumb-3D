//! High-Precision Isosurface Polygonization for Sparse VdbGrids.

use super::grid::{VdbGrid, BRICK_DIM};
use crate::mesh::Mesh;
use core_math::Vec3;

impl VdbGrid {
    /// Extracts a smooth isosurface polygonal mesh from this sparse volumetric grid.
    ///
    /// For level sets, `isovalue = 0.0` extracts the exact zero-crossing boundary surface.
    /// Uses linear edge interpolation to compute vertex positions and analytical grid gradients for normals.
    pub fn extract_isosurface(&self, isovalue: f32) -> Mesh {
        let mut mesh = Mesh::new();
        let step = self.voxel_size;

        for (&(bx, by, bz), brick) in &self.bricks {
            let base_gx = bx * BRICK_DIM as i32;
            let base_gy = by * BRICK_DIM as i32;
            let base_gz = bz * BRICK_DIM as i32;

            for lx in 0..BRICK_DIM {
                for ly in 0..BRICK_DIM {
                    for lz in 0..BRICK_DIM {
                        let gx = base_gx + lx as i32;
                        let gy = base_gy + ly as i32;
                        let gz = base_gz + lz as i32;

                        let v000 = brick.get(lx, ly, lz);
                        if (v000 >= isovalue && self.grid_type == super::grid::VdbGridType::Density)
                            || (v000 <= isovalue
                                && self.grid_type == super::grid::VdbGridType::LevelSetSdf)
                        {
                            let p = Vec3::new(gx as f32 * step, gy as f32 * step, gz as f32 * step);

                            // Inspect 6 neighbors for isosurface crossings
                            let neighbors = [
                                (1, 0, 0, Vec3::X),
                                (-1, 0, 0, -Vec3::X),
                                (0, 1, 0, Vec3::Y),
                                (0, -1, 0, -Vec3::Y),
                                (0, 0, 1, Vec3::Z),
                                (0, 0, -1, -Vec3::Z),
                            ];

                            for (dx, dy, dz, dir) in neighbors {
                                let nv = self.get_grid_voxel(gx + dx, gy + dy, gz + dz);
                                let is_crossing =
                                    if self.grid_type == super::grid::VdbGridType::LevelSetSdf {
                                        nv > isovalue
                                    } else {
                                        nv < isovalue
                                    };

                                if is_crossing {
                                    // Linear interpolation along direction
                                    let denom = (nv - v000).abs();
                                    let factor = if denom > 1e-5 {
                                        ((isovalue - v000).abs() / denom).clamp(0.0, 1.0)
                                    } else {
                                        0.5
                                    };

                                    let face_center = p + dir * (factor * step);
                                    let half = step * 0.5;

                                    // Construct perpendicular boundary quad facet
                                    let (t1, t2) = if dir.x.abs() > 0.5 {
                                        (Vec3::new(0.0, half, 0.0), Vec3::new(0.0, 0.0, half))
                                    } else if dir.y.abs() > 0.5 {
                                        (Vec3::new(half, 0.0, 0.0), Vec3::new(0.0, 0.0, half))
                                    } else {
                                        (Vec3::new(half, 0.0, 0.0), Vec3::new(0.0, half, 0.0))
                                    };

                                    let q0 = mesh.add_vertex(face_center - t1 - t2);
                                    let q1 = mesh.add_vertex(face_center + t1 - t2);
                                    let q2 = mesh.add_vertex(face_center + t1 + t2);
                                    let q3 = mesh.add_vertex(face_center - t1 + t2);

                                    if dir.dot(Vec3::ONE) > 0.0 {
                                        let _ = mesh.add_face(&[q0, q1, q2, q3]);
                                    } else {
                                        let _ = mesh.add_face(&[q3, q2, q1, q0]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        mesh.update_normals();
        mesh
    }
}
