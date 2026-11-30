//! Alpha Stamp Brush (v2.9.0).
//!
//! A greyscale float grid sampled as a displacement multiplier for brush strokes.
//! Built-in stamps (Circle, Square, Diamond, Noise, Dots) can be used directly
//! or the caller can supply a custom `Vec<f32>` buffer from an imported image.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

// ─── Alpha stamp ─────────────────────────────────────────────────────────────

/// A 2D greyscale displacement mask in row-major order, values in [0, 1].
#[derive(Clone, Debug)]
pub struct AlphaStamp {
    pub data: Vec<f32>,
    pub width: usize,
    pub height: usize,
}

impl AlphaStamp {
    /// Bilinear sample at normalised (u, v) in [0, 1].
    pub fn sample(&self, u: f32, v: f32) -> f32 {
        if self.data.is_empty() {
            return 1.0;
        }
        let u = u.clamp(0.0, 1.0) * (self.width.saturating_sub(1)) as f32;
        let v = v.clamp(0.0, 1.0) * (self.height.saturating_sub(1)) as f32;
        let x0 = u as usize;
        let y0 = v as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = u - x0 as f32;
        let fy = v - y0 as f32;
        let idx = |x: usize, y: usize| y * self.width + x;
        let s00 = self.data[idx(x0, y0)];
        let s10 = self.data[idx(x1, y0)];
        let s01 = self.data[idx(x0, y1)];
        let s11 = self.data[idx(x1, y1)];
        let top = s00 * (1.0 - fx) + s10 * fx;
        let bot = s01 * (1.0 - fx) + s11 * fx;
        top * (1.0 - fy) + bot * fy
    }

    // ── Built-in stamps ───────────────────────────────────────────────────────

    /// Smooth circular gradient: 1.0 at centre, 0.0 at edge.
    pub fn circle_gradient(size: usize) -> Self {
        let mut data = vec![0.0_f32; size * size];
        let c = (size as f32 - 1.0) / 2.0;
        for y in 0..size {
            for x in 0..size {
                let dx = (x as f32 - c) / c;
                let dy = (y as f32 - c) / c;
                let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
                let t = 1.0 - r;
                data[y * size + x] = t * t * (3.0 - 2.0 * t);
            }
        }
        Self { data, width: size, height: size }
    }

    /// Square stamp: 1.0 everywhere inside, soft-edged border.
    pub fn square(size: usize) -> Self {
        let mut data = vec![0.0_f32; size * size];
        let c = (size as f32 - 1.0) / 2.0;
        let edge = c * 0.15;
        for y in 0..size {
            for x in 0..size {
                let dx = ((x as f32 - c).abs() - c + edge).max(0.0) / edge;
                let dy = ((y as f32 - c).abs() - c + edge).max(0.0) / edge;
                let d = dx.max(dy).clamp(0.0, 1.0);
                data[y * size + x] = 1.0 - d;
            }
        }
        Self { data, width: size, height: size }
    }

    /// Diamond (rotated square).
    pub fn diamond(size: usize) -> Self {
        let mut data = vec![0.0_f32; size * size];
        let c = (size as f32 - 1.0) / 2.0;
        for y in 0..size {
            for x in 0..size {
                let dx = (x as f32 - c).abs() / c;
                let dy = (y as f32 - c).abs() / c;
                let d = (dx + dy).clamp(0.0, 1.0);
                let t = 1.0 - d;
                data[y * size + x] = t * t;
            }
        }
        Self { data, width: size, height: size }
    }

    /// Noise stamp built from a simple LCG hash.
    pub fn noise(size: usize, seed: u32) -> Self {
        let mut data = vec![0.0_f32; size * size];
        for y in 0..size {
            for x in 0..size {
                let mut h = (x as u32)
                    .wrapping_mul(1619)
                    .wrapping_add((y as u32).wrapping_mul(31337))
                    .wrapping_add(seed.wrapping_mul(1013));
                h ^= h >> 13;
                h = h.wrapping_mul(0x5851_f42d);
                h ^= h >> 17;
                data[y * size + x] = (h & 0xffff) as f32 / 65535.0;
            }
        }
        Self { data, width: size, height: size }
    }

    /// Scattered circular dots.
    pub fn dots(size: usize, count: usize, seed: u32) -> Self {
        let mut data = vec![0.0_f32; size * size];
        let dot_r = (size as f32 * 0.07).max(2.0);
        for i in 0..count {
            let mut h = (i as u32)
                .wrapping_mul(2654_4357)
                .wrapping_add(seed);
            h ^= h >> 13;
            h = h.wrapping_mul(0x5851_f42d);
            let cx = (h & 0xffff) as f32 / 65535.0 * (size as f32 - 1.0);
            h ^= h >> 17;
            let cy = (h & 0xffff) as f32 / 65535.0 * (size as f32 - 1.0);
            let r_sq = dot_r * dot_r;
            for y in 0..size {
                for x in 0..size {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    if dx * dx + dy * dy <= r_sq {
                        let v = 1.0 - (dx * dx + dy * dy).sqrt() / dot_r;
                        let idx = y * size + x;
                        data[idx] = data[idx].max(v);
                    }
                }
            }
        }
        Self { data, width: size, height: size }
    }
}

// ─── Mesh integration ────────────────────────────────────────────────────────

fn apply_falloff(dist: f32, radius: f32, falloff: BrushFalloff) -> f32 {
    let t = 1.0 - (dist / radius).clamp(0.0, 1.0);
    match falloff {
        BrushFalloff::Smooth => t * t * (3.0 - 2.0 * t),
        BrushFalloff::Spherical => (1.0 - (1.0 - t) * (1.0 - t)).sqrt(),
        BrushFalloff::Linear => t,
        BrushFalloff::Sharp => t * t * t,
    }
}

impl Mesh {
    /// Stamp the alpha grid onto the mesh surface around `hit_point`.
    ///
    /// For each vertex within `radius`, its UV relative to the brush centre
    /// is projected onto the stamp and the sample value modulates its
    /// displacement along `hit_normal`.
    pub fn apply_alpha_stamp_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        stamp: &AlphaStamp,
        falloff: BrushFalloff,
    ) -> usize {
        let normal = if hit_normal.length_squared() > 1e-10 {
            hit_normal.normalize()
        } else {
            Vec3::Y
        };

        // Build a local tangent frame for UV projection.
        let tangent = {
            let arbitrary = if normal.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
            normal.cross(arbitrary).normalize()
        };
        let bitangent = normal.cross(tangent);

        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - hit_point).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();

        let affected = verts.len();
        for (vk, dist) in verts {
            let falloff_w = apply_falloff(dist, radius, falloff);
            if let Some(v) = self.vertices.get_mut(vk) {
                let local = v.position - hit_point;
                // Project onto the tangent plane → stamp UV.
                let u = (local.dot(tangent) / radius * 0.5 + 0.5).clamp(0.0, 1.0);
                let uv = (local.dot(bitangent) / radius * 0.5 + 0.5).clamp(0.0, 1.0);
                let alpha = stamp.sample(u, uv);
                v.position += normal * (alpha * falloff_w * strength);
            }
        }
        self.update_normals();
        affected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_circle_gradient_centre_is_one() {
        let s = AlphaStamp::circle_gradient(64);
        assert!((s.sample(0.5, 0.5) - 1.0).abs() < 0.05);
    }

    #[test]
    fn test_circle_gradient_edge_is_near_zero() {
        let s = AlphaStamp::circle_gradient(64);
        assert!(s.sample(0.0, 0.0) < 0.1);
    }

    #[test]
    fn test_stamp_brush_displaces_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let stamp = AlphaStamp::circle_gradient(32);
        let n = mesh.apply_alpha_stamp_brush(
            Vec3::Y * 0.9,
            Vec3::Y,
            0.5,
            0.3,
            &stamp,
            BrushFalloff::Smooth,
        );
        assert!(n > 0);
    }

    #[test]
    fn test_noise_stamp_values_in_range() {
        let s = AlphaStamp::noise(32, 42);
        for &v in &s.data {
            assert!((0.0..=1.0).contains(&v));
        }
    }

    #[test]
    fn test_dots_stamp_has_nonzero_pixels() {
        let s = AlphaStamp::dots(64, 10, 7);
        assert!(s.data.iter().any(|&v| v > 0.0));
    }
}
