//! Polypaint Tools (v2.13.0).
//!
//! Vertex-color operations that complement the existing `polypaint` module:
//! - **blur_vertex_colors**: Laplacian smooth on `color` channels.
//! - **sharpen_vertex_colors**: amplify color contrast (unsharp mask).
//! - **smear_vertex_colors**: drag colors along a direction vector.
//! - **invert_vertex_colors**: 1.0 - RGB per channel (preserves alpha).
//! - **desaturate_vertex_colors**: lerp RGB toward luminance grey.
//! - **fill_vertex_color**: set all vertices within radius to a solid color.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff as Falloff;

// ─── Color helpers ────────────────────────────────────────────────────────────

fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3], // keep original alpha
    ]
}

fn luminance(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

impl Mesh {
    /// Laplacian smooth of vertex colors: each vertex's color is blended toward
    /// the average of its neighbours' colors. `strength` ∈ [0, 1].
    pub fn blur_vertex_colors(&mut self, iterations: u32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        for _ in 0..iterations {
            let updates: Vec<(VertexKey, [f32; 4])> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let hes = v.half_edges.clone();
                    let mut sum = [0.0_f32; 4];
                    let mut count = 0;
                    for hek in hes {
                        if let Some(he) = self.half_edges.get(hek) {
                            if let Some(nb) = self.vertices.get(he.target) {
                                for i in 0..4 { sum[i] += nb.color[i]; }
                                count += 1;
                            }
                        }
                    }
                    if count == 0 { return None; }
                    let avg = [sum[0] / count as f32, sum[1] / count as f32,
                               sum[2] / count as f32, sum[3] / count as f32];
                    Some((vk, lerp_color(v.color, avg, strength)))
                })
                .collect();

            for (vk, new_color) in updates {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.color = new_color;
                }
            }
        }
    }

    /// Unsharp-mask sharpening: emphasise color deviations from the neighbourhood mean.
    /// `strength` ∈ [0, 1].
    pub fn sharpen_vertex_colors(&mut self, iterations: u32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        for _ in 0..iterations {
            let updates: Vec<(VertexKey, [f32; 4])> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let hes = v.half_edges.clone();
                    let orig = v.color;
                    let mut sum = [0.0_f32; 4];
                    let mut count = 0;
                    for hek in hes {
                        if let Some(he) = self.half_edges.get(hek) {
                            if let Some(nb) = self.vertices.get(he.target) {
                                for i in 0..4 { sum[i] += nb.color[i]; }
                                count += 1;
                            }
                        }
                    }
                    if count == 0 { return None; }
                    let avg = [sum[0] / count as f32, sum[1] / count as f32,
                               sum[2] / count as f32, sum[3] / count as f32];
                    // Sharpened = orig + (orig - avg) * strength (clamp to [0,1]).
                    let sharpened = [
                        (orig[0] + (orig[0] - avg[0]) * strength).clamp(0.0, 1.0),
                        (orig[1] + (orig[1] - avg[1]) * strength).clamp(0.0, 1.0),
                        (orig[2] + (orig[2] - avg[2]) * strength).clamp(0.0, 1.0),
                        orig[3],
                    ];
                    Some((vk, sharpened))
                })
                .collect();

            for (vk, new_color) in updates {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.color = new_color;
                }
            }
        }
    }

    /// Smear vertex colors in `smear_dir` direction: for each vertex in radius,
    /// sample its color and push it toward neighbours in the smear direction.
    pub fn smear_vertex_colors(
        &mut self,
        hit_point: Vec3,
        smear_dir: Vec3,
        radius: f32,
        strength: f32,
        falloff: Falloff,
    ) -> usize {
        let smear_dir = {
            let len = smear_dir.length();
            if len < 1e-7 { return 0; } else { smear_dir / len }
        };
        let r2 = radius * radius;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        // Collect source colors before mutating.
        let sources: Vec<(VertexKey, [f32; 4], f32)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let diff = v.position - hit_point;
                if diff.length_squared() > r2 { return None; }
                let t = (diff.length() / radius).clamp(0.0, 1.0);
                let w = falloff.evaluate(t) * strength;
                let mask = v.sculpt_mask;
                Some((vk, v.color, w * (1.0 - mask)))
            })
            .collect();

        let mut affected = 0;
        for (vk, src_color, w) in sources {
            // Find the neighbour most aligned with smear_dir.
            let hes = self.vertices.get(vk)
                .map(|v| v.half_edges.to_vec())
                .unwrap_or_default();
            let best_nb_color = hes.iter().filter_map(|&hek| {
                let he = self.half_edges.get(hek)?;
                let nb = self.vertices.get(he.target)?;
                let raw_dir = nb.position - self.vertices.get(vk)?.position;
                let edge_dir = { let l = raw_dir.length(); if l > 1e-7 { raw_dir / l } else { Vec3::ZERO } };
                let align = smear_dir.dot(edge_dir);
                if align > 0.3 { Some((align, nb.color)) } else { None }
            }).max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
              .map(|(_, c)| c);

            if let Some(nb_color) = best_nb_color {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.color = lerp_color(src_color, nb_color, w);
                    affected += 1;
                }
            }
        }
        affected
    }

    /// Invert RGB channels of all vertex colors (1.0 − channel), keeping alpha.
    pub fn invert_vertex_colors(&mut self) {
        for v in self.vertices.values_mut() {
            v.color[0] = 1.0 - v.color[0];
            v.color[1] = 1.0 - v.color[1];
            v.color[2] = 1.0 - v.color[2];
        }
    }

    /// Desaturate vertex colors by `factor` ∈ [0, 1].
    /// 0.0 = no change, 1.0 = full greyscale.
    pub fn desaturate_vertex_colors(&mut self, factor: f32) {
        let factor = factor.clamp(0.0, 1.0);
        for v in self.vertices.values_mut() {
            let lum = luminance(v.color);
            v.color[0] = v.color[0] + (lum - v.color[0]) * factor;
            v.color[1] = v.color[1] + (lum - v.color[1]) * factor;
            v.color[2] = v.color[2] + (lum - v.color[2]) * factor;
        }
    }

    /// Fill all vertices within `radius` of `hit_point` with `fill_color`,
    /// weighted by falloff and respecting sculpt_mask.
    pub fn fill_vertex_color(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        fill_color: [f32; 3],
        strength: f32,
        falloff: Falloff,
    ) -> usize {
        let r2 = radius * radius;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut affected = 0;
        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let diff = v.position - hit_point;
            if diff.length_squared() > r2 { continue; }
            let t = (diff.length() / radius).clamp(0.0, 1.0);
            let w = falloff.evaluate(t) * strength * (1.0 - v.sculpt_mask);
            let orig = v.color;
            let target = [fill_color[0], fill_color[1], fill_color[2], orig[3]];
            if let Some(v) = self.vertices.get_mut(vk) {
                v.color = lerp_color(orig, target, w);
                affected += 1;
            }
        }
        affected
    }
}

// Keep BrushFalloff available via the existing re-export; this module uses it
// directly from sculpt.rs so no extra pub use needed.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_blur_vertex_colors_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        for v in mesh.vertices.values_mut() { v.color = [1.0, 0.0, 0.0, 1.0]; }
        mesh.blur_vertex_colors(2, 0.5);
        // All red — blurring uniform color should leave it unchanged.
        for v in mesh.vertices.values() {
            assert!((v.color[0] - 1.0).abs() < 0.01, "r should stay 1.0");
        }
    }

    #[test]
    fn test_invert_vertex_colors() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() { v.color = [1.0, 0.0, 0.5, 1.0]; }
        mesh.invert_vertex_colors();
        for v in mesh.vertices.values() {
            assert!((v.color[0] - 0.0).abs() < 0.001);
            assert!((v.color[1] - 1.0).abs() < 0.001);
            assert!((v.color[2] - 0.5).abs() < 0.001);
        }
    }

    #[test]
    fn test_desaturate_vertex_colors_full() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() { v.color = [1.0, 0.0, 0.0, 1.0]; }
        mesh.desaturate_vertex_colors(1.0);
        let lum = 0.2126_f32; // luminance of pure red
        for v in mesh.vertices.values() {
            assert!((v.color[0] - lum).abs() < 0.001);
            assert!((v.color[1] - lum).abs() < 0.001);
            assert!((v.color[2] - lum).abs() < 0.001);
        }
    }

    #[test]
    fn test_fill_vertex_color_affects_nearby() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        for v in mesh.vertices.values_mut() { v.color = [0.0, 0.0, 0.0, 1.0]; }
        let affected = mesh.fill_vertex_color(Vec3::ZERO, 10.0, [1.0, 0.0, 0.0], 1.0, Falloff::Smooth);
        assert!(affected > 0, "should affect vertices within radius");
        let any_red = mesh.vertices.values().any(|v| v.color[0] > 0.5);
        assert!(any_red);
    }

    #[test]
    fn test_sharpen_vertex_colors_clamps() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() { v.color = [0.9, 0.1, 0.5, 1.0]; }
        mesh.sharpen_vertex_colors(3, 2.0);
        for v in mesh.vertices.values() {
            assert!(v.color[0] >= 0.0 && v.color[0] <= 1.0);
            assert!(v.color[1] >= 0.0 && v.color[1] <= 1.0);
            assert!(v.color[2] >= 0.0 && v.color[2] <= 1.0);
        }
    }
}
