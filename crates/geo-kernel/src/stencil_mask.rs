//! Stencil Mask Projection (v2.23.0).
//!
//! ZBrush Stencil equivalent: a grayscale image is projected onto the mesh
//! surface and written into `Vertex::sculpt_mask`. Three projection modes:
//!
//! - **UV**: sample the image at each vertex's UV coordinate (accurate, requires UVs).
//! - **Planar**: project along a chosen world axis (box projection, works without UVs).
//! - **Triplanar**: average of all three planar projections, hides seams on organic forms.
//!
//! The stencil image is a flat `width × height` row-major grayscale byte array
//! (one byte per pixel, 0=black=fully-masked, 255=white=unmasked) — the same
//! format produced by `bake_texture` with `BakeChannel::SculptMask`.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::gradient_mask::MaskBlend;

// ─── Projection mode ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StencilProjection {
    /// Sample at vertex (u, v) coordinates.
    #[default]
    Uv,
    /// Project along +X axis (YZ plane).
    PlanarX,
    /// Project along +Y axis (XZ plane).
    PlanarY,
    /// Project along +Z axis (XY plane).
    PlanarZ,
    /// Average of all three planar projections.
    Triplanar,
}

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct StencilSettings {
    pub projection: StencilProjection,
    pub blend: MaskBlend,
    /// Scale factor applied before wrapping UV (tiling). Default 1.0 = no tiling.
    pub tile_x: f32,
    pub tile_y: f32,
    /// Overall intensity multiplier applied to the sampled stencil value [0,1].
    pub strength: f32,
    pub invert: bool,
}

impl Default for StencilSettings {
    fn default() -> Self {
        Self { projection: StencilProjection::Uv, blend: MaskBlend::Replace,
               tile_x: 1.0, tile_y: 1.0, strength: 1.0, invert: false }
    }
}

// ─── Stencil image ────────────────────────────────────────────────────────────

/// A grayscale stencil image: row-major, one byte per pixel.
pub struct StencilImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl StencilImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        Self { width, height, pixels }
    }

    /// Create a solid-white stencil (all pixels = 255, no masking).
    pub fn white(width: u32, height: u32) -> Self {
        Self { width, height, pixels: vec![255; (width * height) as usize] }
    }

    /// Sample with bilinear filtering, UV in [0,1], clamped to edges.
    pub fn sample(&self, u: f32, v: f32) -> f32 {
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
        let w = self.width as usize;
        let p00 = self.pixels[y0 * w + x0] as f32 / 255.0;
        let p10 = self.pixels[y0 * w + x1] as f32 / 255.0;
        let p01 = self.pixels[y1 * w + x0] as f32 / 255.0;
        let p11 = self.pixels[y1 * w + x1] as f32 / 255.0;
        let top    = p00 * (1.0 - tx) + p10 * tx;
        let bottom = p01 * (1.0 - tx) + p11 * tx;
        top * (1.0 - ty) + bottom * ty
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Project `stencil` onto the mesh, writing the result into sculpt masks.
    pub fn apply_stencil_mask(&mut self, stencil: &StencilImage, settings: &StencilSettings) {
        let bbox = self.bounding_box();
        let size = bbox.1 - bbox.0;
        let size_safe = Vec3::new(
            size.x.max(1e-6), size.y.max(1e-6), size.z.max(1e-6),
        );
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get(vk) else { continue };
            let raw = match settings.projection {
                StencilProjection::Uv => {
                    let u = (v.uv.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = (v.uv.y * settings.tile_y).rem_euclid(1.0);
                    stencil.sample(u, v2)
                }
                StencilProjection::PlanarX => {
                    let u = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    stencil.sample(u, v2)
                }
                StencilProjection::PlanarY => {
                    let u = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.z - bbox.0.z) / size_safe.z * settings.tile_y).rem_euclid(1.0);
                    stencil.sample(u, v2)
                }
                StencilProjection::PlanarZ => {
                    let u = ((v.position.x - bbox.0.x) / size_safe.x * settings.tile_x).rem_euclid(1.0);
                    let v2 = ((v.position.y - bbox.0.y) / size_safe.y * settings.tile_y).rem_euclid(1.0);
                    stencil.sample(u, v2)
                }
                StencilProjection::Triplanar => {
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
                    (stencil.sample(ux, vx) * wx
                        + stencil.sample(uy, vy) * wy
                        + stencil.sample(uz, vz) * wz) / total
                }
            };
            let val = (raw * settings.strength).clamp(0.0, 1.0);
            let val = if settings.invert { 1.0 - val } else { val };
            let Some(v_mut) = self.vertices.get_mut(vk) else { continue };
            v_mut.sculpt_mask = crate::gradient_mask::blend_mask(v_mut.sculpt_mask, val, settings.blend);
        }
    }

    /// Generate a checkerboard stencil for testing UV layout. 8×8 tiles.
    pub fn apply_checker_stencil(&mut self, tiles: u32, blend: MaskBlend) {
        let size = (tiles * 8) as usize;
        let mut pixels = vec![0u8; size * size];
        for y in 0..size {
            for x in 0..size {
                let tx = x / 8;
                let ty = y / 8;
                pixels[y * size + x] = if (tx + ty) % 2 == 0 { 255 } else { 0 };
            }
        }
        let stencil = StencilImage { width: size as u32, height: size as u32, pixels };
        let settings = StencilSettings { projection: StencilProjection::Uv, blend, ..Default::default() };
        self.apply_stencil_mask(&stencil, &settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_stencil_white_leaves_mask_at_one() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let stencil = StencilImage::white(64, 64);
        let settings = StencilSettings::default();
        mesh.apply_stencil_mask(&stencil, &settings);
        for v in mesh.vertices.values() {
            assert!((v.sculpt_mask - 1.0).abs() < 0.01, "white stencil → mask = 1.0, got {}", v.sculpt_mask);
        }
    }

    #[test]
    fn test_stencil_black_leaves_mask_at_zero() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let stencil = StencilImage::new(4, 4, vec![0u8; 16]);
        let settings = StencilSettings::default();
        mesh.apply_stencil_mask(&stencil, &settings);
        for v in mesh.vertices.values() {
            assert!(v.sculpt_mask < 0.01, "black stencil → mask = 0.0, got {}", v.sculpt_mask);
        }
    }

    #[test]
    fn test_triplanar_in_range() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let stencil = StencilImage::white(32, 32);
        let settings = StencilSettings { projection: StencilProjection::Triplanar, ..Default::default() };
        mesh.apply_stencil_mask(&stencil, &settings);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }
}
