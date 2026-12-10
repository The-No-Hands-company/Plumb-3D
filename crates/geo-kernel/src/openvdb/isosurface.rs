//! Ultra-Fast Smooth Welded Surface Nets Isosurface Polygonization for Sparse VdbGrids.

use std::collections::HashMap;

use super::grid::{VdbGrid, VdbGridType, BRICK_DIM};
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (2, 3), (4, 5), (6, 7),
    (0, 2), (1, 3), (4, 6), (5, 7),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

const CORNER_OFFSETS: [(i32, i32, i32); 8] = [
    (0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0),
    (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1),
];

impl VdbGrid {
    #[inline]
    fn is_inside(&self, val: f32, isovalue: f32) -> bool {
        match self.grid_type {
            VdbGridType::LevelSetSdf => val <= isovalue,
            VdbGridType::Density => val >= isovalue,
        }
    }

    /// Extracts active Surface Nets cell vertices for a single 8x8x8 brick.
    pub(crate) fn extract_brick_cells(
        &self,
        brick_coord: (i32, i32, i32),
        isovalue: f32,
    ) -> Vec<SurfaceNetCell> {
        let Some(brick) = self.bricks.get(&brick_coord) else {
            return Vec::new();
        };
        let (bx, by, bz) = brick_coord;
        let step = self.voxel_size;
        let dim = BRICK_DIM as i32;
        let base_gx = bx * dim;
        let base_gy = by * dim;
        let base_gz = bz * dim;
        let mut cells = Vec::new();

        for lx in 0..dim {
            for ly in 0..dim {
                for lz in 0..dim {
                    let gx = base_gx + lx;
                    let gy = base_gy + ly;
                    let gz = base_gz + lz;
                    let interior = lx < dim - 1 && ly < dim - 1 && lz < dim - 1;

                    let mut vals = [0.0_f32; 8];
                    let mut mask = 0u8;
                    for (i, &(ox, oy, oz)) in CORNER_OFFSETS.iter().enumerate() {
                        let v = if interior {
                            brick.get((lx + ox) as usize, (ly + oy) as usize, (lz + oz) as usize)
                        } else {
                            self.get_grid_voxel(gx + ox, gy + oy, gz + oz)
                        };
                        vals[i] = v;
                        if self.is_inside(v, isovalue) {
                            mask |= 1 << i;
                        }
                    }
                    if mask == 0 || mask == 255 {
                        continue;
                    }

                    let mut sum = Vec3::ZERO;
                    let mut crossings = 0usize;
                    for &(c0, c1) in &CUBE_EDGES {
                        let in0 = (mask >> c0) & 1 != 0;
                        let in1 = (mask >> c1) & 1 != 0;
                        if in0 != in1 {
                            let v0 = vals[c0];
                            let v1 = vals[c1];
                            let denom = (v1 - v0).abs();
                            let t = if denom > 1e-6 {
                                ((isovalue - v0).abs() / denom).clamp(0.0, 1.0)
                            } else {
                                0.5
                            };
                            let p0 = Vec3::new(
                                (gx + CORNER_OFFSETS[c0].0) as f32 * step,
                                (gy + CORNER_OFFSETS[c0].1) as f32 * step,
                                (gz + CORNER_OFFSETS[c0].2) as f32 * step,
                            );
                            let p1 = Vec3::new(
                                (gx + CORNER_OFFSETS[c1].0) as f32 * step,
                                (gy + CORNER_OFFSETS[c1].1) as f32 * step,
                                (gz + CORNER_OFFSETS[c1].2) as f32 * step,
                            );
                            sum += p0.lerp(p1, t);
                            crossings += 1;
                        }
                    }

                    if crossings > 0 {
                        let normal = if self.grid_type == VdbGridType::LevelSetSdf {
                            Vec3::new(
                                (vals[1] + vals[3] + vals[5] + vals[7])
                                    - (vals[0] + vals[2] + vals[4] + vals[6]),
                                (vals[2] + vals[3] + vals[6] + vals[7])
                                    - (vals[0] + vals[1] + vals[4] + vals[5]),
                                (vals[4] + vals[5] + vals[6] + vals[7])
                                    - (vals[0] + vals[1] + vals[2] + vals[3]),
                            )
                            .normalize_or_zero()
                        } else {
                            Vec3::ZERO
                        };
                        cells.push(SurfaceNetCell {
                            coord: (gx, gy, gz),
                            position: sum / crossings as f32,
                            normal,
                            mask,
                        });
                    }
                }
            }
        }
        cells
    }

    /// Extracts a smooth welded Surface Nets quad mesh from this sparse volumetric grid.
    pub fn extract_isosurface(&self, isovalue: f32) -> Mesh {
        if self.bricks.is_empty() {
            return Mesh::new();
        }
        let brick_keys: Vec<(i32, i32, i32)> = self.bricks.keys().copied().collect();
        let cells: Vec<SurfaceNetCell> = if brick_keys.len() > 4 {
            use rayon::prelude::*;
            brick_keys
                .par_iter()
                .flat_map(|&bk| self.extract_brick_cells(bk, isovalue))
                .collect()
        } else {
            brick_keys
                .iter()
                .flat_map(|&bk| self.extract_brick_cells(bk, isovalue))
                .collect()
        };
        assemble_surface_nets_mesh(self.grid_type, &cells)
    }
}

/// Cached Surface Nets cell vertex produced for a single grid cell.
#[derive(Debug, Clone, Copy)]
pub struct SurfaceNetCell {
    pub coord: (i32, i32, i32),
    pub position: Vec3,
    pub normal: Vec3,
    pub mask: u8,
}

/// Incremental per-brick Surface Nets cache for real-time VDB clay sculpting.
/// Only re-polygonizes `VdbLeafBrick`s touched since the last update.
#[derive(Debug, Clone, Default)]
pub struct VdbIsosurfaceCache {
    pub voxel_size: f32,
    pub brick_cells: HashMap<(i32, i32, i32), Vec<SurfaceNetCell>>,
}

impl VdbIsosurfaceCache {
    /// Incrementally updates cached cells for dirty bricks in `grid` and assembles a welded `Mesh`.
    pub fn update_dirty(&mut self, grid: &mut VdbGrid, isovalue: f32) -> Mesh {
        let full_rebuild =
            self.brick_cells.is_empty() || (self.voxel_size - grid.voxel_size).abs() > 1e-5;
        if full_rebuild {
            self.voxel_size = grid.voxel_size;
            self.brick_cells.clear();
            let keys: Vec<(i32, i32, i32)> = grid.bricks.keys().copied().collect();
            let entries: Vec<((i32, i32, i32), Vec<SurfaceNetCell>)> = if keys.len() > 4 {
                use rayon::prelude::*;
                keys.par_iter()
                    .map(|&bk| (bk, grid.extract_brick_cells(bk, isovalue)))
                    .collect()
            } else {
                keys.iter()
                    .map(|&bk| (bk, grid.extract_brick_cells(bk, isovalue)))
                    .collect()
            };
            for (bk, cells) in entries {
                if !cells.is_empty() {
                    self.brick_cells.insert(bk, cells);
                }
            }
            grid.dirty_bricks.clear();
        } else {
            let dirty = grid.take_dirty_bricks();
            let entries: Vec<((i32, i32, i32), Vec<SurfaceNetCell>)> = if dirty.len() > 4 {
                use rayon::prelude::*;
                dirty
                    .par_iter()
                    .map(|&bk| (bk, grid.extract_brick_cells(bk, isovalue)))
                    .collect()
            } else {
                dirty
                    .iter()
                    .map(|&bk| (bk, grid.extract_brick_cells(bk, isovalue)))
                    .collect()
            };
            for (bk, cells) in entries {
                if cells.is_empty() {
                    self.brick_cells.remove(&bk);
                } else {
                    self.brick_cells.insert(bk, cells);
                }
            }
        }

        let total_cells: usize = self.brick_cells.values().map(Vec::len).sum();
        let mut all_cells = Vec::with_capacity(total_cells);
        for cells in self.brick_cells.values() {
            all_cells.extend_from_slice(cells);
        }
        assemble_surface_nets_mesh(grid.grid_type, &all_cells)
    }
}

fn assemble_surface_nets_mesh(grid_type: VdbGridType, cells: &[SurfaceNetCell]) -> Mesh {
    let mut mesh = Mesh::new();
    if cells.is_empty() {
        return mesh;
    }
    let mut cell_verts: HashMap<(i32, i32, i32), (VertexKey, u8)> =
        HashMap::with_capacity(cells.len());
    let mut cell_normals: Vec<(VertexKey, Vec3)> = Vec::with_capacity(cells.len());

    for c in cells {
        let vk = mesh.add_vertex(c.position);
        cell_verts.insert(c.coord, (vk, c.mask));
        if grid_type == VdbGridType::LevelSetSdf {
            cell_normals.push((vk, c.normal));
        }
    }

    let emit_quad =
        |mesh: &mut Mesh, v0: VertexKey, v1: VertexKey, v2: VertexKey, v3: VertexKey| {
            if let Ok(fk) = mesh.add_face(&[v0, v1, v2, v3]) {
                let p0 = mesh.vertices[v0].position;
                let p1 = mesh.vertices[v1].position;
                let p2 = mesh.vertices[v2].position;
                let fn_dir = (p1 - p0).cross(p2 - p0).normalize_or_zero();
                if let Some(f) = mesh.faces.get_mut(fk) {
                    f.normal = if fn_dir.length_squared() > 1e-8 {
                        fn_dir
                    } else {
                        Vec3::Y
                    };
                }
            }
        };

    for c in cells {
        let (gx, gy, gz) = c.coord;
        let Some(&(v0, mask)) = cell_verts.get(&c.coord) else {
            continue;
        };
        let in_base = (mask & 1) != 0;
        let in_x = (mask & 2) != 0;
        let in_y = (mask & 4) != 0;
        let in_z = (mask & 16) != 0;

        if in_base != in_x {
            if let (Some(&(v1, _)), Some(&(v2, _)), Some(&(v3, _))) = (
                cell_verts.get(&(gx, gy - 1, gz)),
                cell_verts.get(&(gx, gy - 1, gz - 1)),
                cell_verts.get(&(gx, gy, gz - 1)),
            ) {
                if in_base {
                    emit_quad(&mut mesh, v0, v1, v2, v3);
                } else {
                    emit_quad(&mut mesh, v0, v3, v2, v1);
                }
            }
        }

        if in_base != in_y {
            if let (Some(&(v1, _)), Some(&(v2, _)), Some(&(v3, _))) = (
                cell_verts.get(&(gx, gy, gz - 1)),
                cell_verts.get(&(gx - 1, gy, gz - 1)),
                cell_verts.get(&(gx - 1, gy, gz)),
            ) {
                if in_base {
                    emit_quad(&mut mesh, v0, v1, v2, v3);
                } else {
                    emit_quad(&mut mesh, v0, v3, v2, v1);
                }
            }
        }

        if in_base != in_z {
            if let (Some(&(v1, _)), Some(&(v2, _)), Some(&(v3, _))) = (
                cell_verts.get(&(gx - 1, gy, gz)),
                cell_verts.get(&(gx - 1, gy - 1, gz)),
                cell_verts.get(&(gx, gy - 1, gz)),
            ) {
                if in_base {
                    emit_quad(&mut mesh, v0, v1, v2, v3);
                } else {
                    emit_quad(&mut mesh, v0, v3, v2, v1);
                }
            }
        }
    }

    if grid_type == VdbGridType::LevelSetSdf {
        for (vk, n) in cell_normals {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                if n.length_squared() > 1e-6 {
                    v.normal = n;
                }
            }
        }
    } else {
        mesh.update_normals();
    }
    mesh
}

#[cfg(test)]
mod tests {
    use crate::openvdb::level_set::create_level_set_sphere;
    use core_math::Vec3;

    #[test]
    fn test_smooth_surface_nets_welded_outward_normals() {
        let grid = create_level_set_sphere(Vec3::ZERO, 1.2, 0.12, 3.0);
        let mesh = grid.extract_isosurface(0.0);
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
        for (_, v) in &mesh.vertices {
            let outward = v.position.normalize_or_zero();
            assert!(
                v.normal.dot(outward) > 0.7,
                "Expected outward smooth normal, got {:?} at {:?}",
                v.normal,
                v.position
            );
        }
    }

    #[test]
    fn test_vdb_isosurface_cache_when_dirty_brick_updated_should_match_full_extract() {
        let mut grid = create_level_set_sphere(Vec3::ZERO, 1.2, 0.15, 3.0);
        let mut cache = super::VdbIsosurfaceCache::default();
        let initial = cache.update_dirty(&mut grid, 0.0);
        assert_eq!(initial.faces.len(), grid.extract_isosurface(0.0).faces.len());

        let settings = crate::sculpt::SculptSettings {
            brush: crate::sculpt::SculptBrush::Draw,
            radius: 0.45,
            strength: 0.5,
            ..Default::default()
        };
        assert!(grid.apply_sculpt_brush(Vec3::Y * 1.2, Vec3::Y, &settings, None) > 0);
        assert!(!grid.dirty_bricks.is_empty());

        let incremental = cache.update_dirty(&mut grid, 0.0);
        assert!(grid.dirty_bricks.is_empty());
        let full = grid.extract_isosurface(0.0);
        assert_eq!(incremental.vertices.len(), full.vertices.len());
        assert_eq!(incremental.faces.len(), full.faces.len());
    }
}
