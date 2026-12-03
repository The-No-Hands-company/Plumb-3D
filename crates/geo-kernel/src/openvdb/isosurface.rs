//! Smooth Welded Surface Nets Isosurface Polygonization for Sparse VdbGrids.

use std::collections::{HashMap, HashSet};

use super::grid::{VdbGrid, VdbGridType, BRICK_DIM};
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (2, 3), (4, 5), (6, 7), // X edges
    (0, 2), (1, 3), (4, 6), (5, 7), // Y edges
    (0, 4), (1, 5), (2, 6), (3, 7), // Z edges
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
    ///
    /// For level sets, `isovalue = 0.0` extracts the zero-crossing boundary surface with
    /// shared welded vertices and smooth analytical SDF gradient normals.
    pub fn extract_isosurface(&self, isovalue: f32) -> Mesh {
        let mut mesh = Mesh::new();
        let step = self.voxel_size;
        let dim = BRICK_DIM as i32;

        // 1. Gather unique candidate cell coordinates around active bricks
        let mut candidates: HashSet<(i32, i32, i32)> = HashSet::new();
        for &(bx, by, bz) in self.bricks.keys() {
            let base = (bx * dim, by * dim, bz * dim);
            for lx in -1..dim {
                for ly in -1..dim {
                    for lz in -1..dim {
                        candidates.insert((base.0 + lx, base.1 + ly, base.2 + lz));
                    }
                }
            }
        }

        // 2. Place one welded vertex per sign-changing cell at average edge zero-crossing
        let mut cell_verts: HashMap<(i32, i32, i32), VertexKey> = HashMap::new();
        for &(gx, gy, gz) in &candidates {
            let mut vals = [0.0_f32; 8];
            let mut mask = 0u8;
            for (i, &(ox, oy, oz)) in CORNER_OFFSETS.iter().enumerate() {
                let v = self.get_grid_voxel(gx + ox, gy + oy, gz + oz);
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
                cell_verts.insert((gx, gy, gz), vk);
            }
        }

        // 3. Emit welded quads across sign-changing grid edges
        let active_cells: Vec<(i32, i32, i32)> = cell_verts.keys().copied().collect();
        for (gx, gy, gz) in active_cells {
            let v_base = self.get_grid_voxel(gx, gy, gz);
            let in_base = self.is_inside(v_base, isovalue);

            // Edge along +X: shared by (y, z), (y-1, z), (y-1, z-1), (y, z-1)
            let in_x = self.is_inside(self.get_grid_voxel(gx + 1, gy, gz), isovalue);
            if in_base != in_x {
                if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                    cell_verts.get(&(gx, gy, gz)),
                    cell_verts.get(&(gx, gy - 1, gz)),
                    cell_verts.get(&(gx, gy - 1, gz - 1)),
                    cell_verts.get(&(gx, gy, gz - 1)),
                ) {
                    if in_base {
                        let _ = mesh.add_face(&[v0, v1, v2, v3]);
                    } else {
                        let _ = mesh.add_face(&[v0, v3, v2, v1]);
                    }
                }
            }

            // Edge along +Y: shared by (x, z), (x, z-1), (x-1, z-1), (x-1, z)
            let in_y = self.is_inside(self.get_grid_voxel(gx, gy + 1, gz), isovalue);
            if in_base != in_y {
                if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                    cell_verts.get(&(gx, gy, gz)),
                    cell_verts.get(&(gx, gy, gz - 1)),
                    cell_verts.get(&(gx - 1, gy, gz - 1)),
                    cell_verts.get(&(gx - 1, gy, gz)),
                ) {
                    if in_base {
                        let _ = mesh.add_face(&[v0, v1, v2, v3]);
                    } else {
                        let _ = mesh.add_face(&[v0, v3, v2, v1]);
                    }
                }
            }

            // Edge along +Z: shared by (x, y), (x-1, y), (x-1, y-1), (x, y-1)
            let in_z = self.is_inside(self.get_grid_voxel(gx, gy, gz + 1), isovalue);
            if in_base != in_z {
                if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                    cell_verts.get(&(gx, gy, gz)),
                    cell_verts.get(&(gx - 1, gy, gz)),
                    cell_verts.get(&(gx - 1, gy - 1, gz)),
                    cell_verts.get(&(gx, gy - 1, gz)),
                ) {
                    if in_base {
                        let _ = mesh.add_face(&[v0, v1, v2, v3]);
                    } else {
                        let _ = mesh.add_face(&[v0, v3, v2, v1]);
                    }
                }
            }
        }

        mesh.update_normals();
        if self.grid_type == VdbGridType::LevelSetSdf {
            for (_, v) in mesh.vertices.iter_mut() {
                let g = self.sample_gradient(v.position);
                if g.length_squared() > 1e-6 {
                    v.normal = g.normalize();
                }
            }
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
