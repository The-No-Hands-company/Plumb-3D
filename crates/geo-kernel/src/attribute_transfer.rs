//! Polypaint & Sculpt Mask Attribute Transfer (v2.33.0).
//!
//! Transfers vertex `color` (Polypaint RGBA) and `sculpt_mask` from a source
//! mesh onto a target mesh via nearest-vertex / closest-point spatial lookup,
//! preserving painted details across retopology or DynaMesh passes.

use core_math::Vec3;
use rayon::prelude::*;

use crate::mesh::{Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct AttributeTransferSettings {
    pub transfer_polypaint: bool,
    pub transfer_mask: bool,
    pub transfer_uv: bool,
    /// Optional max lookup distance; vertices farther than this keep their attributes.
    pub max_distance: Option<f32>,
}

impl Default for AttributeTransferSettings {
    fn default() -> Self {
        Self {
            transfer_polypaint: true,
            transfer_mask: true,
            transfer_uv: false,
            max_distance: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AttributeTransferResult {
    pub transferred_vertices: usize,
    pub average_distance: f32,
}

impl Mesh {
    /// Transfers polypaint color, sculpt mask, and/or UVs from `source` to `self`
    /// using nearest-vertex matching.
    pub fn transfer_attributes_from(
        &mut self,
        source: &Mesh,
        settings: &AttributeTransferSettings,
    ) -> AttributeTransferResult {
        if source.vertices.is_empty() || self.vertices.is_empty() {
            return AttributeTransferResult::default();
        }

        let src_samples: Vec<(Vec3, [f32; 4], f32, core_math::Vec2)> = source
            .vertices
            .values()
            .map(|v| (v.position, v.color, v.sculpt_mask, v.uv))
            .collect();

        let dst_positions: Vec<(VertexKey, Vec3)> = self
            .vertices
            .iter()
            .map(|(vk, v)| (vk, v.position))
            .collect();

        let matches: Vec<(VertexKey, usize, f32)> = dst_positions
            .par_iter()
            .filter_map(|&(vk, dst_pos)| {
                let mut best_d_sq = f32::MAX;
                let mut best_idx = 0usize;
                for (idx, &(pos, _, _, _)) in src_samples.iter().enumerate() {
                    let d_sq = (pos - dst_pos).length_squared();
                    if d_sq < best_d_sq {
                        best_d_sq = d_sq;
                        best_idx = idx;
                    }
                }
                let dist = best_d_sq.sqrt();
                if let Some(max_d) = settings.max_distance {
                    if dist > max_d {
                        return None;
                    }
                }
                Some((vk, best_idx, dist))
            })
            .collect();

        let mut transferred_vertices = 0usize;
        let mut total_dist = 0.0_f32;

        for (vk, best_idx, dist) in matches {
            let Some(v) = self.vertices.get_mut(vk) else {
                continue;
            };
            let (_, col, mask, uv) = src_samples[best_idx];
            if settings.transfer_polypaint {
                v.color = col;
            }
            if settings.transfer_mask {
                v.sculpt_mask = mask;
            }
            if settings.transfer_uv {
                v.uv = uv;
            }
            transferred_vertices += 1;
            total_dist += dist;
        }

        AttributeTransferResult {
            transferred_vertices,
            average_distance: if transferred_vertices > 0 {
                total_dist / transferred_vertices as f32
            } else {
                0.0
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_transfer_polypaint_and_mask() {
        let mut src = Primitives::create_cube(2.0);
        for (_, v) in &mut src.vertices {
            v.color = [0.9, 0.2, 0.1, 1.0];
            v.sculpt_mask = 0.75;
        }

        let mut dst = Primitives::create_cube(2.0);
        let res = dst.transfer_attributes_from(&src, &AttributeTransferSettings::default());
        assert_eq!(res.transferred_vertices, 8);
        for (_, v) in &dst.vertices {
            assert!((v.color[0] - 0.9).abs() < 1e-5);
            assert!((v.sculpt_mask - 0.75).abs() < 1e-5);
        }
    }
}
