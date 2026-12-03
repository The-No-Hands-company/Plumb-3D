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

    /// Extracts a smooth welded Surface Nets quad mesh from this sparse volumetric grid.
    pub fn extract_isosurface(&self, isovalue: f32) -> Mesh {
        let mut mesh = Mesh::new();
        if self.bricks.is_empty() {
            return mesh;
        }
        let step = self.voxel_size;
        let dim = BRICK_DIM as i32;

        // 1. Place one welded vertex per sign-changing cell and retain its corner bitmask
        let est = self.bricks.len() * 64;
        let mut cell_verts: HashMap<(i32, i32, i32), (VertexKey, u8)> =
            HashMap::with_capacity(est);
        let mut cell_normals: Vec<(VertexKey, Vec3)> = Vec::with_capacity(est);

        for (&(bx, by, bz), brick) in &self.bricks {
            let base_gx = bx * dim;
            let base_gy = by * dim;
            let base_gz = bz * dim;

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
                            let vk = mesh.add_vertex(sum / crossings as f32);
                            cell_verts.insert((gx, gy, gz), (vk, mask));
                            if self.grid_type == VdbGridType::LevelSetSdf {
                                let n = Vec3::new(
                                    (vals[1] + vals[3] + vals[5] + vals[7])
                                        - (vals[0] + vals[2] + vals[4] + vals[6]),
                                    (vals[2] + vals[3] + vals[6] + vals[7])
                                        - (vals[0] + vals[1] + vals[4] + vals[5]),
                                    (vals[4] + vals[5] + vals[6] + vals[7])
                                        - (vals[0] + vals[1] + vals[2] + vals[3]),
                                )
                                .normalize_or_zero();
                                cell_normals.push((vk, n));
                            }
                        }
                    }
                }
            }
        }

        // 2. Emit welded quads using cached corner bitmasks (zero extra grid lookups)
        let active_cells: Vec<((i32, i32, i32), VertexKey, u8)> =
            cell_verts.iter().map(|(&c, &(vk, m))| (c, vk, m)).collect();

        let emit_quad = |mesh: &mut Mesh, v0: VertexKey, v1: VertexKey, v2: VertexKey, v3: VertexKey| {
            if let Ok(fk) = mesh.add_face(&[v0, v1, v2, v3]) {
                let p0 = mesh.vertices[v0].position;
                let p1 = mesh.vertices[v1].position;
                let p2 = mesh.vertices[v2].position;
                let fn_dir = (p1 - p0).cross(p2 - p0).normalize_or_zero();
                if let Some(f) = mesh.faces.get_mut(fk) {
                    f.normal = if fn_dir.length_squared() > 1e-8 { fn_dir } else { Vec3::Y };
                }
            }
        };

        for ((gx, gy, gz), v0, mask) in active_cells {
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

        if self.grid_type == VdbGridType::LevelSetSdf {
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
}
