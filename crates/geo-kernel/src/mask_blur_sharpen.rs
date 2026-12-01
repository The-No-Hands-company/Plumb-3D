//! Topological Sculpt Mask Blur, Sharpen, Grow & Shrink (v2.32.0).
//!
//! Operates on `Vertex::sculpt_mask` across 1-ring neighborhoods for smooth
//! feathering, high-contrast edge sharpening, and topological dilation/erosion.

use std::collections::HashMap;

use crate::mesh::{Mesh, VertexKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MaskFilterOp {
    #[default]
    Blur,
    Sharpen,
    Grow,
    Shrink,
}

#[derive(Clone, Debug)]
pub struct MaskFilterSettings {
    pub op: MaskFilterOp,
    pub iterations: usize,
    pub strength: f32,
}

impl Default for MaskFilterSettings {
    fn default() -> Self {
        Self {
            op: MaskFilterOp::Blur,
            iterations: 2,
            strength: 0.65,
        }
    }
}

impl Mesh {
    /// Applies a topological mask filter (`Blur`, `Sharpen`, `Grow`, or `Shrink`)
    /// to `Vertex::sculpt_mask` across 1-ring neighborhoods. Returns modified vertex count.
    pub fn filter_sculpt_mask(&mut self, settings: &MaskFilterSettings) -> usize {
        if self.vertices.is_empty() {
            return 0;
        }

        let mut neighbors: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
        for (_, he) in &self.half_edges {
            neighbors.entry(he.origin).or_default().push(he.target);
        }

        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let iters = settings.iterations.clamp(1, 16);
        let str_mag = settings.strength.clamp(0.0, 1.0);
        let mut modified = 0;

        for _ in 0..iters {
            let mut next_masks: Vec<(VertexKey, f32)> = Vec::with_capacity(vkeys.len());
            for &vk in &vkeys {
                let Some(v) = self.vertices.get(vk) else {
                    continue;
                };
                let cur = v.sculpt_mask;
                let nbrs = neighbors.get(&vk);

                let new_val = match settings.op {
                    MaskFilterOp::Blur => {
                        let Some(nbrs) = nbrs else { continue };
                        if nbrs.is_empty() {
                            continue;
                        }
                        let sum: f32 = nbrs
                            .iter()
                            .filter_map(|&nvk| self.vertices.get(nvk).map(|nv| nv.sculpt_mask))
                            .sum();
                        let avg = sum / nbrs.len() as f32;
                        (cur + (avg - cur) * str_mag).clamp(0.0, 1.0)
                    }
                    MaskFilterOp::Sharpen => {
                        let centered = (cur - 0.5) * (1.0 + str_mag * 2.0) + 0.5;
                        centered.clamp(0.0, 1.0)
                    }
                    MaskFilterOp::Grow => {
                        let max_n = nbrs.map_or(cur, |ns| {
                            ns.iter()
                                .filter_map(|&nvk| self.vertices.get(nvk).map(|nv| nv.sculpt_mask))
                                .fold(cur, f32::max)
                        });
                        (cur + (max_n - cur) * str_mag).clamp(0.0, 1.0)
                    }
                    MaskFilterOp::Shrink => {
                        let min_n = nbrs.map_or(cur, |ns| {
                            ns.iter()
                                .filter_map(|&nvk| self.vertices.get(nvk).map(|nv| nv.sculpt_mask))
                                .fold(cur, f32::min)
                        });
                        (cur + (min_n - cur) * str_mag).clamp(0.0, 1.0)
                    }
                };

                if (new_val - cur).abs() > 1e-6 {
                    next_masks.push((vk, new_val));
                }
            }

            modified = modified.max(next_masks.len());
            for (vk, m) in next_masks {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.sculpt_mask = m;
                }
            }
        }

        modified
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_mask_blur_and_grow() {
        let mut cube = Primitives::create_cube(2.0);
        let first_vk = cube.vertices.keys().next().unwrap();
        cube.vertices.get_mut(first_vk).unwrap().sculpt_mask = 1.0;

        let grown = cube.filter_sculpt_mask(&MaskFilterSettings {
            op: MaskFilterOp::Grow,
            iterations: 1,
            strength: 1.0,
        });
        assert!(grown >= 3);

        let blurred = cube.filter_sculpt_mask(&MaskFilterSettings {
            op: MaskFilterOp::Blur,
            iterations: 2,
            strength: 0.5,
        });
        assert!(blurred > 0);
    }
}
