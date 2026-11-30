//! Polypaint — per-vertex RGBA colour painting for sculpt mode (v2.6.0).
//!
//! ZBrush-style vertex colour painting applied with a soft brush, using the
//! existing `Vertex::color: [f32; 4]` field on every mesh vertex.
//! Fully masked by `sculpt_mask` so sculpted regions can be selectively protected.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

/// Polypaint brush interaction mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PolyPaintMode {
    #[default]
    Paint,
    Smear,
    Blur,
    Erase,
}

/// Settings for a single polypaint brush stroke.
#[derive(Debug, Clone)]
pub struct PolyPaintSettings {
    pub mode: PolyPaintMode,
    /// Target RGBA colour in linear space (each component 0.0–1.0).
    pub color: [f32; 4],
    pub radius: f32,
    pub strength: f32,
    pub falloff: BrushFalloff,
}

impl Default for PolyPaintSettings {
    fn default() -> Self {
        Self {
            mode: PolyPaintMode::Paint,
            color: [0.80, 0.30, 0.10, 1.0],
            radius: 0.5,
            strength: 0.5,
            falloff: BrushFalloff::Smooth,
        }
    }
}

impl Mesh {
    /// Applies a polypaint stroke at `hit_point`. Returns the number of vertices affected.
    pub fn apply_polypaint_stroke(&mut self, hit_point: Vec3, settings: &PolyPaintSettings) -> usize {
        let r = settings.radius.max(1e-4);
        let str = settings.strength.clamp(0.0, 1.0);

        // Collect affected vertex keys and falloff weights.
        let affected: Vec<(VertexKey, f32)> = {
            let verts = &self.vertices;
            let half_edges = &self.half_edges;
            let _ = half_edges; // used below in Blur arm
            verts
                .iter()
                .filter_map(|(vk, v)| {
                    let dist = (v.position - hit_point).length();
                    if dist > r {
                        return None;
                    }
                    let t = dist / r;
                    let m = 1.0 - t;
                    let w = match settings.falloff {
                        BrushFalloff::Smooth => m * m * (3.0 - 2.0 * m),
                        BrushFalloff::Linear => m,
                        BrushFalloff::Sharp => m * m * m,
                        BrushFalloff::Spherical => (1.0 - t * t).max(0.0).sqrt(),
                    };
                    let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                    let weight = w * unmasked * str;
                    if weight > 1e-5 {
                        Some((vk, weight))
                    } else {
                        None
                    }
                })
                .collect()
        };

        let count = affected.len();

        match settings.mode {
            PolyPaintMode::Paint => {
                let tc = settings.color;
                for &(vk, w) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        for i in 0..4 {
                            v.color[i] += (tc[i] - v.color[i]) * w;
                        }
                    }
                }
            }
            PolyPaintMode::Erase => {
                for &(vk, w) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        for i in 0..4 {
                            v.color[i] += (1.0 - v.color[i]) * w;
                        }
                    }
                }
            }
            PolyPaintMode::Blur => {
                // Two-pass: gather neighbour averages, then apply — avoids feedback.
                let blurred: Vec<(VertexKey, [f32; 4], f32)> = affected
                    .iter()
                    .map(|&(vk, w)| {
                        let mut sum = [0.0_f32; 4];
                        let mut cnt = 0_usize;
                        if let Some(v) = self.vertices.get(vk) {
                            let he_keys: Vec<_> = v.half_edges.iter().copied().collect();
                            for he_key in he_keys {
                                if let Some(he) = self.half_edges.get(he_key) {
                                    if let Some(nv) = self.vertices.get(he.target) {
                                        for i in 0..4 {
                                            sum[i] += nv.color[i];
                                        }
                                        cnt += 1;
                                    }
                                }
                            }
                        }
                        let avg = if cnt > 0 {
                            [
                                sum[0] / cnt as f32,
                                sum[1] / cnt as f32,
                                sum[2] / cnt as f32,
                                sum[3] / cnt as f32,
                            ]
                        } else {
                            [1.0, 1.0, 1.0, 1.0]
                        };
                        (vk, avg, w)
                    })
                    .collect();
                for (vk, avg, w) in blurred {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        for i in 0..4 {
                            v.color[i] += (avg[i] - v.color[i]) * w;
                        }
                    }
                }
            }
            PolyPaintMode::Smear => {
                // Sample the colour at the vertex nearest the hit_point, smear it outward.
                let center_color = self
                    .vertices
                    .values()
                    .min_by(|a, b| {
                        let da = (a.position - hit_point).length_squared();
                        let db = (b.position - hit_point).length_squared();
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|v| v.color)
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                for &(vk, w) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_ratio = (v.position - hit_point).length() / r;
                        let sw = w * (1.0 - dist_ratio).max(0.0);
                        for i in 0..4 {
                            v.color[i] += (center_color[i] - v.color[i]) * sw;
                        }
                    }
                }
            }
        }

        count
    }

    /// Floods all vertex colours to `color`.
    pub fn fill_polypaint(&mut self, color: [f32; 4]) {
        for v in self.vertices.values_mut() {
            v.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_polypaint_paint_mode() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 16, 16);
        let settings = PolyPaintSettings {
            mode: PolyPaintMode::Paint,
            color: [1.0, 0.0, 0.0, 1.0],
            radius: 2.0,
            strength: 1.0,
            falloff: BrushFalloff::Smooth,
        };
        let affected = mesh.apply_polypaint_stroke(Vec3::ZERO, &settings);
        assert!(affected > 0);
        let any_red = mesh.vertices.values().any(|v| v.color[0] > 0.5);
        assert!(any_red);
    }

    #[test]
    fn test_polypaint_fill() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.fill_polypaint([0.1, 0.2, 0.3, 1.0]);
        assert!(mesh.vertices.values().all(|v| (v.color[0] - 0.1).abs() < 1e-5));
    }

    #[test]
    fn test_polypaint_erase_restores_white() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.fill_polypaint([0.0, 0.0, 0.0, 1.0]);
        let settings = PolyPaintSettings {
            mode: PolyPaintMode::Erase,
            color: [0.0; 4],
            radius: 2.0,
            strength: 1.0,
            falloff: BrushFalloff::Smooth,
        };
        mesh.apply_polypaint_stroke(Vec3::ZERO, &settings);
        let any_lighter = mesh.vertices.values().any(|v| v.color[0] > 0.01);
        assert!(any_lighter);
    }
}
