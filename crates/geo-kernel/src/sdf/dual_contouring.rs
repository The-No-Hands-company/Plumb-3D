use crate::mesh::{Mesh, VertexKey};
use crate::sdf::qef::{HermitePoint, QefSolver};
use crate::sdf::tree::SdfNode;
use core_math::{vec3, Aabb, Vec3};
use std::collections::HashMap;

/// Configuration parameters for Dual Contouring extraction
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualContouringConfig {
    pub bounds: Aabb,
    pub resolution: [usize; 3], // Grid divisions in X, Y, Z
    pub normal_eps: f32,
    pub sharp_features: bool,
}

impl Default for DualContouringConfig {
    fn default() -> Self {
        Self {
            bounds: Aabb::new(vec3(-2.0, -2.0, -2.0), vec3(2.0, 2.0, 2.0)),
            resolution: [32, 32, 32],
            normal_eps: 0.001,
            sharp_features: true,
        }
    }
}

/// Dual Contouring isosurface extractor (Ju et al. 2002)
/// Extracts sharp-feature-preserving watertight polygon meshes from implicit SDF trees
pub struct DualContouringExtractor;

impl DualContouringExtractor {
    /// Extracts a watertight 2-manifold Mesh from an implicit SDF node
    pub fn extract(node: &SdfNode, config: &DualContouringConfig) -> Mesh {
        let mut mesh = Mesh::new();
        let [nx, ny, nz] = config.resolution;
        let nx = nx.max(2);
        let ny = ny.max(2);
        let nz = nz.max(2);

        let min_b = config.bounds.min;
        let max_b = config.bounds.max;
        let step = vec3(
            (max_b.x - min_b.x) / (nx as f32),
            (max_b.y - min_b.y) / (ny as f32),
            (max_b.z - min_b.z) / (nz as f32),
        );

        // 1. Pre-sample grid vertex distance values
        let grid_w = nx + 1;
        let grid_h = ny + 1;
        let grid_d = nz + 1;
        let total_samples = grid_w * grid_h * grid_d;
        let mut distances = Vec::with_capacity(total_samples);

        for iz in 0..grid_d {
            for iy in 0..grid_h {
                for ix in 0..grid_w {
                    let p =
                        min_b + vec3(ix as f32 * step.x, iy as f32 * step.y, iz as f32 * step.z);
                    distances.push(node.distance(p));
                }
            }
        }

        let idx_fn = |ix: usize, iy: usize, iz: usize| -> usize {
            iz * (grid_w * grid_h) + iy * grid_w + ix
        };

        // 2. For each cell, check for surface intersection and solve QEF
        let mut cell_vertices: HashMap<(usize, usize, usize), VertexKey> = HashMap::new();

        // 8 cube corner offsets (relative to cell (cx, cy, cz))
        let corner_offsets = [
            (0, 0, 0), // 0
            (1, 0, 0), // 1
            (1, 1, 0), // 2
            (0, 1, 0), // 3
            (0, 0, 1), // 4
            (1, 0, 1), // 5
            (1, 1, 1), // 6
            (0, 1, 1), // 7
        ];

        // 12 cube edge pairs [c1, c2]
        let cell_edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0), // bottom
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4), // top
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7), // vertical pillars
        ];

        for cz in 0..nz {
            for cy in 0..ny {
                for cx in 0..nx {
                    let cell_min =
                        min_b + vec3(cx as f32 * step.x, cy as f32 * step.y, cz as f32 * step.z);
                    let cell_max = cell_min + step;

                    let mut corner_d = [0.0_f32; 8];
                    let mut corner_pos = [Vec3::ZERO; 8];
                    let mut has_pos = false;
                    let mut has_neg = false;

                    for i in 0..8 {
                        let (ox, oy, oz) = corner_offsets[i];
                        let val = distances[idx_fn(cx + ox, cy + oy, cz + oz)];
                        corner_d[i] = val;
                        corner_pos[i] = cell_min
                            + vec3(ox as f32 * step.x, oy as f32 * step.y, oz as f32 * step.z);
                        if val < 0.0 {
                            has_neg = true;
                        } else {
                            has_pos = true;
                        }
                    }

                    // If all corners have the same sign, cell does not contain an isosurface boundary
                    if !has_pos || !has_neg {
                        continue;
                    }

                    // Collect Hermite data on all crossing edges of this cell
                    let mut qef = QefSolver::new();
                    for &(c1, c2) in &cell_edges {
                        let d1 = corner_d[c1];
                        let d2 = corner_d[c2];
                        if (d1 < 0.0 && d2 >= 0.0) || (d1 >= 0.0 && d2 < 0.0) {
                            let denom = (d1 - d2).abs().max(1e-6);
                            let t = (d1.abs() / denom).clamp(0.0, 1.0);
                            let p = corner_pos[c1].lerp(corner_pos[c2], t);
                            let n = node.normal(p, config.normal_eps);
                            qef.add(HermitePoint {
                                position: p,
                                normal: n,
                            });
                        }
                    }

                    let v_pos = if config.sharp_features {
                        qef.solve(cell_min, cell_max)
                    } else {
                        qef.mass_point / (qef.count.max(1) as f32)
                    };

                    let vk = mesh.add_vertex(v_pos);
                    cell_vertices.insert((cx, cy, cz), vk);
                }
            }
        }

        // 3. Emit dual faces for intersected grid edges
        // X-aligned edges
        for cz in 1..nz {
            for cy in 1..ny {
                for cx in 0..nx {
                    let d0 = distances[idx_fn(cx, cy, cz)];
                    let d1 = distances[idx_fn(cx + 1, cy, cz)];
                    if (d0 < 0.0) != (d1 < 0.0) {
                        let c0 = (cx, cy - 1, cz - 1);
                        let c1 = (cx, cy, cz - 1);
                        let c2 = (cx, cy, cz);
                        let c3 = (cx, cy - 1, cz);
                        if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                            cell_vertices.get(&c0),
                            cell_vertices.get(&c1),
                            cell_vertices.get(&c2),
                            cell_vertices.get(&c3),
                        ) {
                            if d0 < 0.0 {
                                let _ = mesh.add_face(&[v0, v1, v2]);
                                let _ = mesh.add_face(&[v0, v2, v3]);
                            } else {
                                let _ = mesh.add_face(&[v0, v2, v1]);
                                let _ = mesh.add_face(&[v0, v3, v2]);
                            }
                        }
                    }
                }
            }
        }

        // Y-aligned edges
        for cz in 1..nz {
            for cy in 0..ny {
                for cx in 1..nx {
                    let d0 = distances[idx_fn(cx, cy, cz)];
                    let d1 = distances[idx_fn(cx, cy + 1, cz)];
                    if (d0 < 0.0) != (d1 < 0.0) {
                        let c0 = (cx - 1, cy, cz - 1);
                        let c1 = (cx - 1, cy, cz);
                        let c2 = (cx, cy, cz);
                        let c3 = (cx, cy, cz - 1);
                        if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                            cell_vertices.get(&c0),
                            cell_vertices.get(&c1),
                            cell_vertices.get(&c2),
                            cell_vertices.get(&c3),
                        ) {
                            if d0 < 0.0 {
                                let _ = mesh.add_face(&[v0, v1, v2]);
                                let _ = mesh.add_face(&[v0, v2, v3]);
                            } else {
                                let _ = mesh.add_face(&[v0, v2, v1]);
                                let _ = mesh.add_face(&[v0, v3, v2]);
                            }
                        }
                    }
                }
            }
        }

        // Z-aligned edges
        for cz in 0..nz {
            for cy in 1..ny {
                for cx in 1..nx {
                    let d0 = distances[idx_fn(cx, cy, cz)];
                    let d1 = distances[idx_fn(cx, cy, cz + 1)];
                    if (d0 < 0.0) != (d1 < 0.0) {
                        let c0 = (cx - 1, cy - 1, cz);
                        let c1 = (cx, cy - 1, cz);
                        let c2 = (cx, cy, cz);
                        let c3 = (cx - 1, cy, cz);
                        if let (Some(&v0), Some(&v1), Some(&v2), Some(&v3)) = (
                            cell_vertices.get(&c0),
                            cell_vertices.get(&c1),
                            cell_vertices.get(&c2),
                            cell_vertices.get(&c3),
                        ) {
                            if d0 < 0.0 {
                                let _ = mesh.add_face(&[v0, v1, v2]);
                                let _ = mesh.add_face(&[v0, v2, v3]);
                            } else {
                                let _ = mesh.add_face(&[v0, v2, v1]);
                                let _ = mesh.add_face(&[v0, v3, v2]);
                            }
                        }
                    }
                }
            }
        }

        mesh
    }
}
