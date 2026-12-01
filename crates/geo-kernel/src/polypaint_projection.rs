//! Polypaint Projection (v2.23.0).
//!
//! ZBrush Spotlight equivalent: project an RGBA image (or grayscale) onto the
//! mesh surface as vertex colors. Three projection modes match those in
//! `stencil_mask.rs` so artists can apply the same reference photo as both a
//! mask stencil AND polypaint in one pass.
//!
//! The source image is an RGBA byte array: `[R, G, B, A]` per pixel, row-major,
//! top-left origin, identical to the output of `bake_texture`.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Projection mode (re-uses same names as stencil_mask for parity) ─────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PaintProjection {
    #[default]
    Uv,
    PlanarX,
    PlanarY,
    PlanarZ,
    Triplanar,
}

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct PolyPaintProjectionSettings {
    pub projection: PaintProjection,
    /// Alpha blend weight: 0 = no change, 1 = full replacement.
    pub strength: f32,
    pub tile_x: f32,
    pub tile_y: f32,
    /// Only paint vertices whose `sculpt_mask` is below this threshold.
    /// Set to 1.0 to paint all vertices (ignore mask).
    pub mask_threshold: f32,
}

impl Default for PolyPaintProjectionSettings {
    fn default() -> Self {
        Self { projection: PaintProjection::Uv, strength: 1.0,
               tile_x: 1.0, tile_y: 1.0, mask_threshold: 1.0 }
    }
}

// ─── Source image ────────────────────────────────────────────────────────────

/// An RGBA image ready for projection.
pub struct ProjectionImage {
    pub width: u32,
    pub height: u32,
    /// RGBA pixels: 4 bytes per pixel, row-major.
    pub pixels: Vec<u8>,
}

impl ProjectionImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        Self { width, height, pixels }
    }

    /// Create a solid-color image.
    pub fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let n = (width * height) as usize;
        let mut pixels = Vec::with_capacity(n * 4);
        for _ in 0..n { pixels.extend_from_slice(&rgba); }
        Self { width, height, pixels }
    }

    /// Bilinear-filtered RGBA sample. Returns [r,g,b,a] ∈ [0,1].
    pub fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let w = self.width as f32;
        let h = self.height as f32;
        let px = (u * w - 0.5).max(0.0);
        let py = (v * h - 0.5).max(0.0);
        let x0 = (px as usize).min(self.width as usize - 1);
        let y0 = (py as usize).min(self.height as usize - 1);
        let x1 = (x0 + 1).min(self.width as usize - 1);
        let y1 = (y0 + 1).min(self.height as usize - 1);
        let tx = px - px.floor();
        let ty = py - py.floor();
        let w_stride = self.width as usize * 4;
        let p = |xi: usize, yi: usize| -> [f32; 4] {
            let base = yi * w_stride + xi * 4;
            if base + 3 < self.pixels.len() {
                [self.pixels[base] as f32 / 255.0,
                 self.pixels[base+1] as f32 / 255.0,
                 self.pixels[base+2] as f32 / 255.0,
                 self.pixels[base+3] as f32 / 255.0]
            } else { [0.0, 0.0, 0.0, 0.0] }
        };
        let lerp4 = |a: [f32;4], b: [f32;4], t: f32| -> [f32;4] {
            [a[0]*(1.0-t)+b[0]*t, a[1]*(1.0-t)+b[1]*t,
             a[2]*(1.0-t)+b[2]*t, a[3]*(1.0-t)+b[3]*t]
        };
        let top    = lerp4(p(x0,y0), p(x1,y0), tx);
        let bottom = lerp4(p(x0,y1), p(x1,y1), tx);
        lerp4(top, bottom, ty)
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Project an RGBA image onto the mesh as vertex colours.
    pub fn project_polypaint(&mut self, image: &ProjectionImage,
                              settings: &PolyPaintProjectionSettings)
    {
        let bbox = self.bounding_box();
        let size = bbox.1 - bbox.0;
        let size_safe = Vec3::new(size.x.max(1e-6), size.y.max(1e-6), size.z.max(1e-6));

        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get(vk) else { continue };
            if v.sculpt_mask >= settings.mask_threshold { continue; }

            let rgba = match settings.projection {
                PaintProjection::Uv => {
                    let u = (v.uv.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = (v.uv.y * settings.tile_y).rem_euclid(1.0);
                    image.sample(u, v2)
                }
                PaintProjection::PlanarX => {
                    let u = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    image.sample(u, v2)
                }
                PaintProjection::PlanarY => {
                    let u = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    image.sample(u, v2)
                }
                PaintProjection::PlanarZ => {
                    let u = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_y).rem_euclid(1.0);
                    image.sample(u, v2)
                }
                PaintProjection::Triplanar => {
                    let n_len = v.normal.length();
                    let n = if n_len > 1e-9 { v.normal / n_len } else { Vec3::Y };
                    let wx = n.x.abs();
                    let wy = n.y.abs();
                    let wz = n.z.abs();
                    let total = (wx + wy + wz).max(1e-6);
                    let ux = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_x).rem_euclid(1.0);
                    let vx = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    let uy = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let vy = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    let uz = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let vz = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_y).rem_euclid(1.0);
                    let rx = image.sample(ux, vx);
                    let ry = image.sample(uy, vy);
                    let rz = image.sample(uz, vz);
                    [(rx[0]*wx + ry[0]*wy + rz[0]*wz) / total,
                     (rx[1]*wx + ry[1]*wy + rz[1]*wz) / total,
                     (rx[2]*wx + ry[2]*wy + rz[2]*wz) / total,
                     (rx[3]*wx + ry[3]*wy + rz[3]*wz) / total]
                }
            };
            let s = settings.strength;
            let Some(v_mut) = self.vertices.get_mut(vk) else { continue };
            v_mut.color[0] = v_mut.color[0] * (1.0 - s) + rgba[0] * s;
            v_mut.color[1] = v_mut.color[1] * (1.0 - s) + rgba[1] * s;
            v_mut.color[2] = v_mut.color[2] * (1.0 - s) + rgba[2] * s;
            v_mut.color[3] = v_mut.color[3] * (1.0 - s) + rgba[3] * s;
        }
    }

    /// Fill all vertex colors from a solid RGBA value (overwrite).
    pub fn fill_vertex_color_rgba(&mut self, rgba: [f32; 4]) {
        for v in self.vertices.values_mut() {
            v.color = rgba;
        }
    }

    /// Multiply all vertex colors by a factor per channel (color correction).
    pub fn multiply_vertex_colors(&mut self, factors: [f32; 3]) {
        for v in self.vertices.values_mut() {
            v.color[0] = (v.color[0] * factors[0]).clamp(0.0, 1.0);
            v.color[1] = (v.color[1] * factors[1]).clamp(0.0, 1.0);
            v.color[2] = (v.color[2] * factors[2]).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_project_solid_red_sets_vertex_colors() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let image = ProjectionImage::solid(4, 4, [255, 0, 0, 255]);
        let settings = PolyPaintProjectionSettings {
            projection: PaintProjection::PlanarY, strength: 1.0, ..Default::default()
        };
        mesh.project_polypaint(&image, &settings);
        for v in mesh.vertices.values() {
            assert!(v.color[0] > 0.9, "red channel should be ~1.0, got {}", v.color[0]);
            assert!(v.color[1] < 0.1, "green channel should be ~0.0, got {}", v.color[1]);
        }
    }

    #[test]
    fn test_project_respects_mask_threshold() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        for v in mesh.vertices.values_mut() {
            v.sculpt_mask = 1.0; // fully masked
            v.color = [0.0, 0.0, 0.0, 1.0];
        }
        let image = ProjectionImage::solid(4, 4, [255, 255, 255, 255]);
        let settings = PolyPaintProjectionSettings {
            projection: PaintProjection::PlanarY,
            strength: 1.0,
            mask_threshold: 0.5, // masked vertices (mask=1.0) should be skipped
            ..Default::default()
        };
        mesh.project_polypaint(&image, &settings);
        // All vertices are masked → colors should remain black.
        for v in mesh.vertices.values() {
            assert!(v.color[0] < 0.1, "masked vertices should not be painted, got {}", v.color[0]);
        }
    }

    #[test]
    fn test_fill_vertex_color_rgba() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.fill_vertex_color_rgba([0.5, 0.5, 0.5, 1.0]);
        for v in mesh.vertices.values() {
            assert!((v.color[0] - 0.5).abs() < 1e-5);
        }
    }
}
