//! CPU Texture Bake Pipeline (v2.21.0).
//!
//! Rasterises per-vertex data into UV-space textures without a GPU. The output
//! is a flat RGBA byte array (row-major, top-left origin) that can be saved as
//! PNG or handed to the render pipeline.
//!
//! Supported bake channels:
//! - **ObjectNormal** — vertex normals encoded as (R,G,B) = (N+1)/2.
//! - **AmbientOcclusion** — grayscale AO from hemisphere ray casting.
//! - **Cavity** — concavity/convexity measure (similar to ZBrush cavity map).
//! - **Curvature** — mean curvature estimate, red=convex, blue=concave.
//! - **VertexColor** — bake vertex colours into the UV atlas.
//! - **SculptMask** — bake sculpt mask weights as grayscale.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Channel enum ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeChannel {
    ObjectNormal,
    AmbientOcclusion,
    Cavity,
    Curvature,
    VertexColor,
    SculptMask,
}

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct BakeSettings {
    pub width: u32,
    pub height: u32,
    pub channel: BakeChannel,
    /// For AO bakes: number of hemisphere rays.
    pub ao_rays: u32,
    /// Dilation radius in pixels (fills UV seam gaps).
    pub dilation: u32,
}

impl Default for BakeSettings {
    fn default() -> Self {
        Self { width: 1024, height: 1024, channel: BakeChannel::ObjectNormal,
               ao_rays: 16, dilation: 2 }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Bake the chosen channel into an RGBA texture (`width × height × 4` bytes).
    /// UV coordinates must be pre-computed on the mesh (via `uv` field).
    /// Pixels with no UV coverage are (0,0,0,0); dilation fills seam gaps.
    pub fn bake_texture(&self, settings: &BakeSettings) -> Vec<u8> {
        let w = settings.width as usize;
        let h = settings.height as usize;
        let mut pixels: Vec<[u8; 4]> = vec![[0, 0, 0, 0]; w * h];
        let mut weight:  Vec<f32>    = vec![0.0; w * h];

        // Per-vertex values for the chosen channel.
        let vk_values: HashMap<VertexKey, [f32; 4]> = match settings.channel {
            BakeChannel::ObjectNormal => {
                self.vertices.iter().map(|(vk, v)| {
                    let n = v.normal;
                    let r = (n.x * 0.5 + 0.5).clamp(0.0, 1.0);
                    let g = (n.y * 0.5 + 0.5).clamp(0.0, 1.0);
                    let b = (n.z * 0.5 + 0.5).clamp(0.0, 1.0);
                    (vk, [r, g, b, 1.0])
                }).collect()
            }
            BakeChannel::VertexColor => {
                self.vertices.iter().map(|(vk, v)| (vk, v.color)).collect()
            }
            BakeChannel::SculptMask => {
                self.vertices.iter().map(|(vk, v)| {
                    let m = v.sculpt_mask;
                    (vk, [m, m, m, 1.0])
                }).collect()
            }
            BakeChannel::AmbientOcclusion => {
                let ao = self.bake_ambient_occlusion(settings.ao_rays, 0.001);
                ao.into_iter().map(|(vk, ao_val)| (vk, [ao_val, ao_val, ao_val, 1.0])).collect()
            }
            BakeChannel::Cavity => {
                self.cavity_values()
                    .into_iter()
                    .map(|(vk, v)| {
                        let c = (v * 0.5 + 0.5).clamp(0.0, 1.0);
                        (vk, [c, c, c, 1.0])
                    })
                    .collect()
            }
            BakeChannel::Curvature => {
                self.curvature_values()
                    .into_iter()
                    .map(|(vk, v)| {
                        // Convex (positive) → red; concave (negative) → blue.
                        let pos = v.max(0.0).clamp(0.0, 1.0);
                        let neg = (-v).max(0.0).clamp(0.0, 1.0);
                        (vk, [pos, 0.0, neg, 1.0])
                    })
                    .collect()
            }
        };

        // Rasterise each face into UV space via bilinear scatter.
        for face in self.faces.values() {
            let verts = self.face_verts_uv(face.half_edge);
            if verts.len() < 3 { continue; }
            // Fan triangulate.
            for i in 1..verts.len() - 1 {
                let (va, uva) = verts[0];
                let (vb, uvb) = verts[i];
                let (vc, uvc) = verts[i + 1];
                let col_a = vk_values.get(&va).copied().unwrap_or([0.5, 0.5, 1.0, 1.0]);
                let col_b = vk_values.get(&vb).copied().unwrap_or([0.5, 0.5, 1.0, 1.0]);
                let col_c = vk_values.get(&vc).copied().unwrap_or([0.5, 0.5, 1.0, 1.0]);
                rasterise_triangle(
                    uva, uvb, uvc,
                    col_a, col_b, col_c,
                    w, h, &mut pixels, &mut weight,
                );
            }
        }

        // Normalise and dilate.
        for i in 0..pixels.len() {
            if weight[i] > 0.0 {
                // already written correctly by rasteriser
            } else {
                pixels[i] = [0, 0, 0, 0];
            }
        }
        if settings.dilation > 0 {
            dilate_pixels(&mut pixels, w, h, settings.dilation);
        }

        pixels.into_iter().flat_map(|p| p.into_iter()).collect()
    }

    /// Bakes a high-poly to low-poly object-space normal map (`RGBA8`) by rasterizing
    /// `self` (low-poly) UV triangles and sampling the nearest surface normal on `high_mesh`
    /// via `MeshBvh` within `max_ray_dist`.
    #[must_use]
    pub fn bake_normal_map_high_to_low(
        &self,
        high_mesh: &Mesh,
        width: u32,
        height: u32,
        max_ray_dist: f32,
        dilation: u32,
    ) -> Vec<u8> {
        let w = width.clamp(1, 4096) as usize;
        let h = height.clamp(1, 4096) as usize;
        let max_d2 = if max_ray_dist.is_finite() && max_ray_dist > 0.0 {
            max_ray_dist * max_ray_dist
        } else {
            f32::MAX
        };
        let bvh = crate::mesh_bvh::MeshBvh::build(high_mesh);
        let mut pixels = vec![[128_u8, 128_u8, 255_u8, 0_u8]; w * h];

        for face in self.faces.values() {
            let vks = self.face_verts_uv(face.half_edge);
            if vks.len() < 3 {
                continue;
            }
            for i in 1..(vks.len() - 1) {
                let (k0, uv0) = vks[0];
                let (k1, uv1) = vks[i];
                let (k2, uv2) = vks[i + 1];
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.vertices.get(k0),
                    self.vertices.get(k1),
                    self.vertices.get(k2),
                ) else {
                    continue;
                };

                let min_x = ((uv0[0].min(uv1[0]).min(uv2[0]) * w as f32).floor() as isize).max(0) as usize;
                let max_x = ((uv0[0].max(uv1[0]).max(uv2[0]) * w as f32).ceil() as isize).min(w as isize - 1) as usize;
                let min_y = (((1.0 - uv0[1].max(uv1[1]).max(uv2[1])) * h as f32).floor() as isize).max(0) as usize;
                let max_y = (((1.0 - uv0[1].min(uv1[1]).min(uv2[1])) * h as f32).ceil() as isize).min(h as isize - 1) as usize;

                for py in min_y..=max_y {
                    for px in min_x..=max_x {
                        let u = (px as f32 + 0.5) / w as f32;
                        let v = 1.0 - (py as f32 + 0.5) / h as f32;
                        let bary = barycentric(uv0, uv1, uv2, [u, v]);
                        if bary[0] < -1e-4 || bary[1] < -1e-4 || bary[2] < -1e-4 {
                            continue;
                        }
                        let world_pos = v0.position * bary[0] + v1.position * bary[1] + v2.position * bary[2];
                        let low_n = (v0.normal * bary[0] + v1.normal * bary[1] + v2.normal * bary[2]).normalize_or_zero();
                        let sampled_n = match bvh.closest_point_local(world_pos) {
                            Some((_, hn, d2)) if d2 <= max_d2 => hn.normalize_or_zero(),
                            _ => low_n,
                        };
                        let enc = [
                            ((sampled_n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8,
                            ((sampled_n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8,
                            ((sampled_n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8,
                            255_u8,
                        ];
                        pixels[py * w + px] = enc;
                    }
                }
            }
        }

        if dilation > 0 {
            dilate_pixels(&mut pixels, w, h, dilation);
        }
        pixels.into_iter().flat_map(|p| p.into_iter()).collect()
    }

    // ── Internal helpers ─────────────────────────────────────────────────────

    fn face_verts_uv(&self, start_hek: crate::mesh::HalfEdgeKey)
        -> Vec<(VertexKey, [f32; 2])>
    {
        let mut result = Vec::new();
        let mut hek = start_hek;
        for _ in 0..32 {
            let Some(he) = self.half_edges.get(hek) else { break };
            let uv = self.vertices.get(he.origin)
                .map(|v| [v.uv.x, v.uv.y])
                .unwrap_or([0.0, 0.0]);
            result.push((he.origin, uv));
            let next = he.next;
            if next == start_hek { break; }
            hek = next;
        }
        result
    }

    fn cavity_values(&self) -> HashMap<VertexKey, f32> {
        let mut result = HashMap::new();
        for (vk, v) in &self.vertices {
            let mut sum = 0.0_f32;
            let mut cnt = 0usize;
            for &hek in &v.half_edges {
                if let Some(he) = self.half_edges.get(hek) {
                    if let Some(nb) = self.vertices.get(he.target) {
                        let diff = nb.position - v.position;
                        sum += v.normal.dot(diff);
                        cnt += 1;
                    }
                }
            }
            result.insert(vk, if cnt > 0 { sum / cnt as f32 } else { 0.0 });
        }
        result
    }

    fn curvature_values(&self) -> HashMap<VertexKey, f32> {
        let mut result = HashMap::new();
        for (vk, v) in &self.vertices {
            let mut sum = 0.0_f32;
            let mut cnt = 0usize;
            for &hek in &v.half_edges {
                if let Some(he) = self.half_edges.get(hek) {
                    if let Some(nb) = self.vertices.get(he.target) {
                        let n_len = nb.normal.length();
                        let nb_n = if n_len > 1e-9 { nb.normal / n_len } else { Vec3::Y };
                        let n_v_len = v.normal.length();
                        let vn = if n_v_len > 1e-9 { v.normal / n_v_len } else { Vec3::Y };
                        sum += vn.dot(nb_n);
                        cnt += 1;
                    }
                }
            }
            let avg = if cnt > 0 { sum / cnt as f32 } else { 0.0 };
            result.insert(vk, 1.0 - avg); // 0 = flat, >0 = curvature
        }
        result
    }
}

// ─── Triangle rasteriser ──────────────────────────────────────────────────────

fn rasterise_triangle(
    uva: [f32; 2], uvb: [f32; 2], uvc: [f32; 2],
    ca: [f32; 4], cb: [f32; 4], cc: [f32; 4],
    w: usize, h: usize,
    pixels: &mut [[u8; 4]],
    weight: &mut [f32],
) {
    // Pixel bounding box of the triangle.
    let xs = [uva[0], uvb[0], uvc[0]];
    let ys = [uva[1], uvb[1], uvc[1]];
    let x0 = (xs.iter().cloned().fold(f32::MAX, f32::min) * w as f32) as i32 - 1;
    let x1 = (xs.iter().cloned().fold(f32::MIN, f32::max) * w as f32) as i32 + 1;
    let y0 = (ys.iter().cloned().fold(f32::MAX, f32::min) * h as f32) as i32 - 1;
    let y1 = (ys.iter().cloned().fold(f32::MIN, f32::max) * h as f32) as i32 + 1;

    for py in y0..=y1 {
        for px in x0..=x1 {
            if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 { continue; }
            let u = (px as f32 + 0.5) / w as f32;
            let v = (py as f32 + 0.5) / h as f32;
            let bary = barycentric(uva, uvb, uvc, [u, v]);
            if bary[0] < -1e-5 || bary[1] < -1e-5 || bary[2] < -1e-5 { continue; }
            let idx = py as usize * w + px as usize;
            let col = [
                interp(ca[0], cb[0], cc[0], bary),
                interp(ca[1], cb[1], cc[1], bary),
                interp(ca[2], cb[2], cc[2], bary),
                interp(ca[3], cb[3], cc[3], bary),
            ];
            pixels[idx] = [
                (col[0] * 255.0) as u8,
                (col[1] * 255.0) as u8,
                (col[2] * 255.0) as u8,
                (col[3] * 255.0) as u8,
            ];
            weight[idx] = 1.0;
        }
    }
}

fn barycentric(a: [f32; 2], b: [f32; 2], c: [f32; 2], p: [f32; 2]) -> [f32; 3] {
    let denom = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if denom.abs() < 1e-10 { return [0.0, 0.0, 0.0]; }
    let w1 = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / denom;
    let w2 = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / denom;
    [w1, w2, 1.0 - w1 - w2]
}

fn interp(a: f32, b: f32, c: f32, bary: [f32; 3]) -> f32 {
    (a * bary[0] + b * bary[1] + c * bary[2]).clamp(0.0, 1.0)
}

fn dilate_pixels(pixels: &mut [[u8; 4]], w: usize, h: usize, radius: u32) {
    let r = radius as usize;
    let src: Vec<[u8; 4]> = pixels.to_vec();
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if pixels[idx][3] > 0 { continue; } // already covered
            // Sample nearest covered neighbour within radius.
            'search: for dy in 0..=r {
                for dx in 0..=r {
                    if dx == 0 && dy == 0 { continue; }
                    for (sx, sy) in [
                        (x.wrapping_add(dx), y.wrapping_add(dy)),
                        (x.wrapping_sub(dx), y.wrapping_add(dy)),
                        (x.wrapping_add(dx), y.wrapping_sub(dy)),
                        (x.wrapping_sub(dx), y.wrapping_sub(dy)),
                    ] {
                        if sx < w && sy < h && src[sy * w + sx][3] > 0 {
                            pixels[idx] = src[sy * w + sx];
                            break 'search;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_bake_object_normal_produces_pixels() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let settings = BakeSettings { width: 64, height: 64,
            channel: BakeChannel::ObjectNormal, ao_rays: 4, dilation: 1 };
        let pixels = mesh.bake_texture(&settings);
        assert_eq!(pixels.len(), 64 * 64 * 4);
    }

    #[test]
    fn test_bake_vertex_color_no_panic() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 4, 4);
        for v in mesh.vertices.values_mut() { v.color = [1.0, 0.5, 0.0, 1.0]; }
        let settings = BakeSettings { width: 32, height: 32,
            channel: BakeChannel::VertexColor, ao_rays: 4, dilation: 0 };
        let pixels = mesh.bake_texture(&settings);
        assert_eq!(pixels.len(), 32 * 32 * 4);
    }

    #[test]
    fn test_bake_sculpt_mask_grayscale() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 4, 4);
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 0.5; }
        let settings = BakeSettings { width: 32, height: 32,
            channel: BakeChannel::SculptMask, ao_rays: 4, dilation: 0 };
        let pixels = mesh.bake_texture(&settings);
        assert_eq!(pixels.len(), 32 * 32 * 4);
    }
}
