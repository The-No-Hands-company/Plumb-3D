//! Curvature-Driven Ridge Sharpen & Auto-Crease (v2.29.0).
//!
//! Analyzes local dihedral angles across manifold edges and discrete Laplacian
//! ridge curvature to sharpen stylized ridges/creases and automatically tag
//! high-dihedral edges with subdivision crease weights.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{EdgeKey, Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct RidgeSharpenSettings {
    /// Sharpening intensity in [0.0, 1.0].
    pub strength: f32,
    /// Number of high-pass sharpening passes.
    pub iterations: usize,
    /// Dihedral angle threshold in degrees for auto-crease tagging.
    pub angle_threshold_deg: f32,
    /// Crease weight assigned to edges exceeding `angle_threshold_deg`.
    pub crease_weight: f32,
    /// When true, pushes convex ridges / deepens concave creases via Laplacian unsharp mask.
    pub sharpen_ridges: bool,
    /// When true, assigns `crease_weight` to edges exceeding `angle_threshold_deg`.
    pub mark_creases: bool,
}

impl Default for RidgeSharpenSettings {
    fn default() -> Self {
        Self {
            strength: 0.35,
            iterations: 2,
            angle_threshold_deg: 30.0,
            crease_weight: 2.0,
            sharpen_ridges: true,
            mark_creases: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RidgeSharpenResult {
    pub creased_edges: usize,
    pub displaced_vertices: usize,
    pub max_dihedral_deg: f32,
}

impl Mesh {
    /// Sharpens surface ridges via discrete Laplacian high-pass displacement and/or
    /// marks high-dihedral edges with OpenSubdiv crease weights.
    pub fn sharpen_ridges_and_auto_crease(
        &mut self,
        settings: &RidgeSharpenSettings,
    ) -> RidgeSharpenResult {
        self.update_normals();

        let mut creased_edges = 0;
        let mut max_dihedral_deg = 0.0_f32;

        // 1. Evaluate dihedral angles across manifold edges and mark creases.
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();
        let mut to_crease: Vec<EdgeKey> = Vec::new();

        for ek in edge_keys {
            let Some(edge) = self.edges.get(ek) else {
                continue;
            };
            let Some(he0) = self.half_edges.get(edge.half_edge) else {
                continue;
            };
            let Some(he1) = self.half_edges.get(he0.twin) else {
                continue;
            };
            let (Some(f0k), Some(f1k)) = (he0.face, he1.face) else {
                continue;
            };
            let (Some(f0), Some(f1)) = (self.faces.get(f0k), self.faces.get(f1k)) else {
                continue;
            };
            let dot = f0.normal.dot(f1.normal).clamp(-1.0, 1.0);
            let angle_deg = dot.acos().to_degrees();
            if angle_deg > max_dihedral_deg {
                max_dihedral_deg = angle_deg;
            }
            if settings.mark_creases && angle_deg >= settings.angle_threshold_deg {
                to_crease.push(ek);
            }
        }

        for ek in to_crease {
            self.set_edge_crease(ek, settings.crease_weight);
            creased_edges += 1;
        }

        // 2. Discrete Laplacian high-pass ridge sharpening (unsharp mask on geometry).
        let mut displaced_vertices = 0;
        if settings.sharpen_ridges && settings.strength > 1e-5 {
            let iters = settings.iterations.clamp(1, 10);
            let str_mag = settings.strength.clamp(0.0, 1.0) * 0.25;

            // Build 1-ring adjacency once.
            let mut neighbors: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
            for (_, he) in &self.half_edges {
                neighbors.entry(he.origin).or_default().push(he.target);
            }

            let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
            for _ in 0..iters {
                let mut next_positions: Vec<(VertexKey, Vec3)> = Vec::with_capacity(vkeys.len());
                for &vk in &vkeys {
                    let Some(v) = self.vertices.get(vk) else {
                        continue;
                    };
                    let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                    if unmasked < 1e-4 {
                        continue;
                    }
                    let Some(nbrs) = neighbors.get(&vk) else {
                        continue;
                    };
                    if nbrs.is_empty() {
                        continue;
                    }
                    let mut avg = Vec3::ZERO;
                    let mut cnt = 0usize;
                    for &nvk in nbrs {
                        if let Some(nv) = self.vertices.get(nvk) {
                            avg += nv.position;
                            cnt += 1;
                        }
                    }
                    if cnt == 0 {
                        continue;
                    }
                    avg /= cnt as f32;
                    let detail = v.position - avg;
                    // Project detail along vertex normal to sharpen ridges without tangential drift.
                    let normal_proj = detail.dot(v.normal);
                    let delta = v.normal * (normal_proj * str_mag * unmasked);
                    if delta.length_squared() > 1e-12 {
                        next_positions.push((vk, v.position + delta));
                    }
                }
                displaced_vertices = next_positions.len();
                for (vk, pos) in next_positions {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position = pos;
                    }
                }
            }
            self.update_normals();
        }

        RidgeSharpenResult {
            creased_edges,
            displaced_vertices,
            max_dihedral_deg,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_auto_crease_on_cube_edges() {
        let mut cube = Primitives::create_cube(1.0);
        let res = cube.sharpen_ridges_and_auto_crease(&RidgeSharpenSettings {
            angle_threshold_deg: 45.0,
            crease_weight: 3.0,
            sharpen_ridges: false,
            mark_creases: true,
            ..Default::default()
        });
        assert_eq!(res.creased_edges, 12);
        assert!((res.max_dihedral_deg - 90.0).abs() < 1.0);
    }

    #[test]
    fn test_ridge_sharpen_respects_sculpt_mask() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 8);
        // Pin all vertices via sculpt_mask = 1.0
        for (_, v) in &mut sphere.vertices {
            v.sculpt_mask = 1.0;
        }
        let res = sphere.sharpen_ridges_and_auto_crease(&RidgeSharpenSettings {
            sharpen_ridges: true,
            mark_creases: false,
            strength: 0.5,
            ..Default::default()
        });
        assert_eq!(res.displaced_vertices, 0);
    }
}
