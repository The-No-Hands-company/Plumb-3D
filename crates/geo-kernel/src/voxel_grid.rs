//! Discrete Sparse Voxel Grid & Greedy Quad Mesher (MagicaVoxel / Goxel Style).
//!
//! Supports discrete block placement, erasure, box fill, layer extrusion,
//! axis mirroring, voxel set booleans, and greedy coplanar quad merging.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

/// Discrete 3D voxel grid storing RGBA block colors at integer coordinates.
#[derive(Debug, Clone, Default)]
pub struct VoxelGrid {
    pub voxels: HashMap<[i32; 3], [u8; 4]>,
}

impl VoxelGrid {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_voxel(&mut self, coord: [i32; 3], rgba: [u8; 4]) {
        self.voxels.insert(coord, rgba);
    }

    pub fn erase_voxel(&mut self, coord: [i32; 3]) -> bool {
        self.voxels.remove(&coord).is_some()
    }

    pub fn fill_box(&mut self, min_c: [i32; 3], max_c: [i32; 3], rgba: [u8; 4]) {
        let x0 = min_c[0].min(max_c[0]);
        let x1 = min_c[0].max(max_c[0]);
        let y0 = min_c[1].min(max_c[1]);
        let y1 = min_c[1].max(max_c[1]);
        let z0 = min_c[2].min(max_c[2]);
        let z1 = min_c[2].max(max_c[2]);
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    self.voxels.insert([x, y, z], rgba);
                }
            }
        }
    }

    /// Extrudes one new voxel above every exposed top (+Y) voxel.
    pub fn extrude_top_layer(&mut self, rgba: [u8; 4]) {
        let tops: Vec<[i32; 3]> = self
            .voxels
            .keys()
            .filter(|&&[x, y, z]| !self.voxels.contains_key(&[x, y + 1, z]))
            .map(|&[x, y, z]| [x, y + 1, z])
            .collect();
        for c in tops {
            self.voxels.insert(c, rgba);
        }
    }

    /// Mirrors all voxels across X = 0 (negating X).
    pub fn mirror_x(&mut self) {
        let mirrored: Vec<([i32; 3], [u8; 4])> = self
            .voxels
            .iter()
            .map(|(&[x, y, z], &col)| ([-x, y, z], col))
            .collect();
        for (c, col) in mirrored {
            self.voxels.insert(c, col);
        }
    }

    /// Mirrors all voxels across Z = 0 (negating Z).
    pub fn mirror_z(&mut self) {
        let mirrored: Vec<([i32; 3], [u8; 4])> = self
            .voxels
            .iter()
            .map(|(&[x, y, z], &col)| ([x, y, -z], col))
            .collect();
        for (c, col) in mirrored {
            self.voxels.insert(c, col);
        }
    }

    pub fn boolean_union(&mut self, other: &Self) {
        for (&k, &v) in &other.voxels {
            self.voxels.insert(k, v);
        }
    }

    pub fn boolean_subtract(&mut self, other: &Self) {
        for k in other.voxels.keys() {
            self.voxels.remove(k);
        }
    }

    pub fn boolean_intersect(&mut self, other: &Self) {
        self.voxels.retain(|k, _| other.voxels.contains_key(k));
    }

    /// Converts the discrete voxel grid into a minimal greedy-meshed quad BMesh.
    pub fn to_greedy_mesh(&self, voxel_size: f32) -> Mesh {
        if self.voxels.is_empty() {
            return Mesh::new();
        }
        let s = voxel_size.max(0.05);
        let mut min_c = [i32::MAX; 3];
        let mut max_c = [i32::MIN; 3];
        for &[x, y, z] in self.voxels.keys() {
            min_c[0] = min_c[0].min(x);
            min_c[1] = min_c[1].min(y);
            min_c[2] = min_c[2].min(z);
            max_c[0] = max_c[0].max(x);
            max_c[1] = max_c[1].max(y);
            max_c[2] = max_c[2].max(z);
        }

        let mut mesh = Mesh::new();
        let mut vert_map: HashMap<[i32; 3], VertexKey> = HashMap::new();
        let mut get_vert = |grid_pt: [i32; 3], m: &mut Mesh| -> VertexKey {
            if let Some(&vk) = vert_map.get(&grid_pt) {
                return vk;
            }
            let pos = Vec3::new(
                grid_pt[0] as f32 * s,
                grid_pt[1] as f32 * s,
                grid_pt[2] as f32 * s,
            );
            let vk = m.add_vertex(pos);
            vert_map.insert(grid_pt, vk);
            vk
        };

        // Sweep each of the 3 principal axes d in {0: X, 1: Y, 2: Z} for both +1 and -1 normals.
        for d in 0..3usize {
            let u = (d + 1) % 3;
            let v = (d + 2) % 3;
            let u_len = (max_c[u] - min_c[u] + 1) as usize;
            let v_len = (max_c[v] - min_c[v] + 1) as usize;

            for dir in [-1i32, 1i32] {
                for slice in min_c[d]..=max_c[d] {
                    let mut mask: Vec<Option<[u8; 4]>> = vec![None; u_len * v_len];
                    for iu in 0..u_len {
                        for iv in 0..v_len {
                            let mut c = [0i32; 3];
                            c[d] = slice;
                            c[u] = min_c[u] + iu as i32;
                            c[v] = min_c[v] + iv as i32;
                            if let Some(&col) = self.voxels.get(&c) {
                                let mut nb = c;
                                nb[d] += dir;
                                if !self.voxels.contains_key(&nb) {
                                    mask[iv * u_len + iu] = Some(col);
                                }
                            }
                        }
                    }

                    // Greedy 2D rectangle merge over `mask`
                    for iv in 0..v_len {
                        let mut iu = 0;
                        while iu < u_len {
                            let Some(col) = mask[iv * u_len + iu] else {
                                iu += 1;
                                continue;
                            };
                            let mut w = 1;
                            while iu + w < u_len && mask[iv * u_len + iu + w] == Some(col) {
                                w += 1;
                            }
                            let mut h = 1;
                            'height: while iv + h < v_len {
                                for k in 0..w {
                                    if mask[(iv + h) * u_len + iu + k] != Some(col) {
                                        break 'height;
                                    }
                                }
                                h += 1;
                            }
                            for dy in 0..h {
                                for dx in 0..w {
                                    mask[(iv + dy) * u_len + iu + dx] = None;
                                }
                            }

                            let plane_d = if dir > 0 { slice + 1 } else { slice };
                            let u0 = min_c[u] + iu as i32;
                            let v0 = min_c[v] + iv as i32;
                            let u1 = u0 + w as i32;
                            let v1 = v0 + h as i32;

                            let mut p00 = [0i32; 3];
                            let mut p10 = [0i32; 3];
                            let mut p11 = [0i32; 3];
                            let mut p01 = [0i32; 3];
                            for p in [&mut p00, &mut p10, &mut p11, &mut p01] {
                                p[d] = plane_d;
                            }
                            p00[u] = u0;
                            p00[v] = v0;
                            p10[u] = u1;
                            p10[v] = v0;
                            p11[u] = u1;
                            p11[v] = v1;
                            p01[u] = u0;
                            p01[v] = v1;

                            let k00 = get_vert(p00, &mut mesh);
                            let k10 = get_vert(p10, &mut mesh);
                            let k11 = get_vert(p11, &mut mesh);
                            let k01 = get_vert(p01, &mut mesh);
                            if dir > 0 {
                                let _ = mesh.add_face(&[k00, k10, k11, k01]);
                            } else {
                                let _ = mesh.add_face(&[k00, k01, k11, k10]);
                            }
                            iu += w;
                        }
                    }
                }
            }
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voxel_greedy_mesher_merges_2x2x2_to_6_faces() {
        let mut grid = VoxelGrid::new();
        grid.fill_box([0, 0, 0], [1, 1, 1], [200, 180, 120, 255]);
        let mesh = grid.to_greedy_mesh(1.0);
        assert_eq!(mesh.faces.len(), 6, "2x2x2 same-color cube should greedy-merge to 6 quads");
        assert_eq!(mesh.vertices.len(), 8);
    }

    #[test]
    fn test_voxel_ops_erase_mirror_and_boolean() {
        let mut a = VoxelGrid::new();
        a.set_voxel([1, 0, 0], [255, 0, 0, 255]);
        a.mirror_x();
        assert!(a.voxels.contains_key(&[-1, 0, 0]));

        let mut b = VoxelGrid::new();
        b.set_voxel([1, 0, 0], [255, 0, 0, 255]);
        a.boolean_subtract(&b);
        assert!(!a.voxels.contains_key(&[1, 0, 0]));
        assert!(a.voxels.contains_key(&[-1, 0, 0]));
    }
}
