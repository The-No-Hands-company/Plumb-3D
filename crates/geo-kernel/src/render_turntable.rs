//! CPU Turntable Render (v2.24.0).
//!
//! Renders a mesh rotating around the Y axis using a pure-Rust software
//! rasteriser (Blinn-Phong shading, back-face cull, z-buffer). Returns a
//! sequence of RGB frames suitable for saving as individual PNG/PPM files or
//! assembling into a GIF/MP4 outside this crate.
//!
//! # Design
//! - No GPU, no `unsafe`, no external image crate — only `core_math`.
//! - Each frame is a flat `Vec<[u8; 3]>` of `width × height` RGB pixels,
//!   row-major, top-left origin.
//! - The camera orbits the mesh bounding-box centre at a fixed elevation.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct TurntableSettings {
    pub width: u32,
    pub height: u32,
    /// Number of frames for one full 360° rotation.
    pub frame_count: u32,
    /// Normalised world-space direction toward the key light.
    pub light_dir: Vec3,
    pub light_color: [f32; 3],
    pub ambient: f32,
    /// Solid background colour (RGB 0–255).
    pub bg_color: [u8; 3],
    /// Vertical field of view in degrees.
    pub fov_deg: f32,
    /// Camera distance as a multiple of bounding-sphere radius.
    pub camera_distance_factor: f32,
    /// Camera elevation above the equator in degrees.
    pub elevation_deg: f32,
}

impl Default for TurntableSettings {
    fn default() -> Self {
        Self {
            width: 512, height: 512, frame_count: 36,
            light_dir: Vec3::new(0.5, 0.8, 0.6),
            light_color: [1.0, 0.95, 0.9],
            ambient: 0.18,
            bg_color: [24, 24, 32],
            fov_deg: 40.0,
            camera_distance_factor: 2.6,
            elevation_deg: 15.0,
        }
    }
}

// ─── Camera / projection helpers ─────────────────────────────────────────────

struct Camera {
    pos: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    half_w: f32,
    half_h: f32,
    near: f32,
}

impl Camera {
    fn new(pos: Vec3, target: Vec3, fov_deg: f32, w: u32, h: u32) -> Self {
        let forward = {
            let d = target - pos;
            let l = d.length();
            if l > 1e-9 { d / l } else { Vec3::NEG_Z }
        };
        let world_up = Vec3::Y;
        let right = {
            let r = forward.cross(world_up);
            let l = r.length();
            if l > 1e-9 { r / l } else { Vec3::X }
        };
        let up = right.cross(forward);
        let tan_half = (fov_deg * 0.5).to_radians().tan();
        let aspect = w as f32 / h as f32;
        Self {
            pos, forward, right, up,
            half_w: tan_half * aspect,
            half_h: tan_half,
            near: 0.01,
        }
    }

    /// Project a world point → NDC (x,y ∈ [-1,1], z = depth). Returns None if behind.
    fn project(&self, p: Vec3) -> Option<(f32, f32, f32)> {
        let d = p - self.pos;
        let z = d.dot(self.forward);
        if z < self.near { return None; }
        let x = d.dot(self.right) / (z * self.half_w);
        let y = d.dot(self.up)    / (z * self.half_h);
        Some((x, y, z))
    }

    /// NDC → pixel coords (may be outside [0,w)×[0,h)).
    fn ndc_to_px(&self, x: f32, y: f32, w: u32, h: u32) -> (i32, i32) {
        let px = ((x + 1.0) * 0.5 * w as f32) as i32;
        let py = ((1.0 - (y + 1.0) * 0.5) * h as f32) as i32;
        (px, py)
    }
}

// ─── Rasteriser ───────────────────────────────────────────────────────────────

fn edge_fn(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn rasterise_triangle(
    v0: (f32, f32, f32, Vec3), v1: (f32, f32, f32, Vec3), v2: (f32, f32, f32, Vec3),
    color: [f32; 3], pixels: &mut [[u8; 3]], zbuf: &mut [f32], w: usize, h: usize,
) {
    let p0 = (v0.0, v0.1); let p1 = (v1.0, v1.1); let p2 = (v2.0, v2.1);
    let area = edge_fn(p0, p1, p2);
    if area <= 0.0 { return; } // back-face cull

    let xmin = v0.0.min(v1.0).min(v2.0).max(0.0) as usize;
    let xmax = (v0.0.max(v1.0).max(v2.0) as usize + 1).min(w - 1);
    let ymin = v0.1.min(v1.1).min(v2.1).max(0.0) as usize;
    let ymax = (v0.1.max(v1.1).max(v2.1) as usize + 1).min(h - 1);

    for y in ymin..=ymax {
        for x in xmin..=xmax {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = edge_fn(p1, p2, p);
            let w1 = edge_fn(p2, p0, p);
            let w2 = edge_fn(p0, p1, p);
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; }
            let bw0 = w0 / area; let bw1 = w1 / area; let bw2 = w2 / area;
            let depth = bw0 * v0.2 + bw1 * v1.2 + bw2 * v2.2;
            let idx = y * w + x;
            if depth >= zbuf[idx] { continue; }
            zbuf[idx] = depth;
            let n = v0.3 * bw0 + v1.3 * bw1 + v2.3 * bw2;
            pixels[idx] = [
                (color[0] * n.x.clamp(0.0, 1.0) * 255.0) as u8,
                (color[1] * n.y.clamp(0.0, 1.0) * 255.0) as u8,
                (color[2] * n.z.clamp(0.0, 1.0) * 255.0) as u8,
            ];
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Render a full 360° turntable sequence. Returns one `Vec<[u8;3]>` per frame.
    pub fn render_turntable(&self, s: &TurntableSettings) -> Vec<Vec<[u8; 3]>> {
        let (bb_min, bb_max) = self.bounding_box();
        let center = (bb_min + bb_max) * 0.5;
        let radius = {
            let ext = bb_max - bb_min;
            ext.x.max(ext.y).max(ext.z) * 0.5 + 1e-4
        };
        let cam_dist = radius * s.camera_distance_factor;
        let elev_rad = s.elevation_deg.to_radians();
        let w = s.width as usize;
        let h = s.height as usize;
        let n_px = w * h;
        let n_frames = s.frame_count.max(1);
        let ld = {
            let l = s.light_dir.length();
            if l > 1e-9 { s.light_dir / l } else { Vec3::Y }
        };

        // Pre-collect triangles (face → 3 vertex indices with normals)
        let tris: Vec<([Vec3; 3], [Vec3; 3])> = self.faces.keys()
            .filter_map(|fk| face_triangle(self, fk))
            .collect();

        let mut frames = Vec::with_capacity(n_frames as usize);
        for fi in 0..n_frames {
            let angle = (fi as f32 / n_frames as f32) * std::f32::consts::TAU;
            let cam_x = angle.sin() * cam_dist;
            let cam_z = angle.cos() * cam_dist;
            let cam_y = elev_rad.sin() * cam_dist;
            let cam_pos = center + Vec3::new(cam_x, cam_y, cam_z);
            let cam = Camera::new(cam_pos, center, s.fov_deg, s.width, s.height);

            let mut pixels = vec![s.bg_color; n_px];
            let mut zbuf = vec![f32::MAX; n_px];

            // Rotate light with camera so it stays behind-camera
            let light_shaded_color = s.light_color;

            for (pos_arr, nor_arr) in &tris {
                // Project
                let proj: Vec<Option<(f32, f32, f32)>> =
                    pos_arr.iter().map(|p| cam.project(*p)).collect();
                let (Some(p0), Some(p1), Some(p2)) = (&proj[0], &proj[1], &proj[2]) else { continue };
                // Pixel coords
                let (px0, py0) = cam.ndc_to_px(p0.0, p0.1, s.width, s.height);
                let (px1, py1) = cam.ndc_to_px(p1.0, p1.1, s.width, s.height);
                let (px2, py2) = cam.ndc_to_px(p2.0, p2.1, s.width, s.height);
                // Blinn-Phong shade per vertex normal
                let shade = |n: Vec3| -> Vec3 {
                    let nl = n.dot(ld).max(0.0);
                    let diff = nl;
                    let h2 = {
                        let view = {
                            let d = cam.pos - center;
                            let l = d.length();
                            if l > 1e-9 { d / l } else { Vec3::Z }
                        };
                        let h = ld + view;
                        let hl = h.length();
                        if hl > 1e-9 { h / hl } else { Vec3::Y }
                    };
                    let spec = n.dot(h2).max(0.0).powf(32.0) * 0.4;
                    Vec3::new(
                        (s.ambient + light_shaded_color[0] * diff + spec).min(1.0),
                        (s.ambient + light_shaded_color[1] * diff + spec).min(1.0),
                        (s.ambient + light_shaded_color[2] * diff + spec).min(1.0),
                    )
                };
                let c0 = shade(nor_arr[0]);
                let c1 = shade(nor_arr[1]);
                let c2 = shade(nor_arr[2]);
                // Average color (flat shading for simplicity)
                let col_avg = [(c0.x + c1.x + c2.x) / 3.0,
                               (c0.y + c1.y + c2.y) / 3.0,
                               (c0.z + c1.z + c2.z) / 3.0];
                if px0 < 0 && px1 < 0 && px2 < 0 { continue; }
                if py0 < 0 && py1 < 0 && py2 < 0 { continue; }
                if px0 >= w as i32 && px1 >= w as i32 && px2 >= w as i32 { continue; }
                if py0 >= h as i32 && py1 >= h as i32 && py2 >= h as i32 { continue; }
                rasterise_triangle(
                    (px0 as f32, py0 as f32, p0.2, nor_arr[0]),
                    (px1 as f32, py1 as f32, p1.2, nor_arr[1]),
                    (px2 as f32, py2 as f32, p2.2, nor_arr[2]),
                    col_avg, &mut pixels, &mut zbuf, w, h,
                );
            }
            frames.push(pixels);
        }
        frames
    }

    /// Render a single frame at a given rotation angle (degrees around Y).
    pub fn render_frame_at(&self, angle_deg: f32, s: &TurntableSettings) -> Vec<[u8; 3]> {
        let angle_rad = angle_deg.to_radians();
        let (bb_min, bb_max) = self.bounding_box();
        let center = (bb_min + bb_max) * 0.5;
        let radius = { let e = bb_max - bb_min; e.x.max(e.y).max(e.z) * 0.5 + 1e-4 };
        let cam_dist = radius * s.camera_distance_factor;
        let elev_rad = s.elevation_deg.to_radians();
        let cam_pos = center + Vec3::new(angle_rad.sin() * cam_dist,
                                         elev_rad.sin() * cam_dist,
                                         angle_rad.cos() * cam_dist);
        let cam = Camera::new(cam_pos, center, s.fov_deg, s.width, s.height);
        let w = s.width as usize; let h = s.height as usize;
        let mut pixels = vec![s.bg_color; w * h];
        let mut zbuf = vec![f32::MAX; w * h];
        let ld = { let l = s.light_dir.length(); if l > 1e-9 { s.light_dir / l } else { Vec3::Y } };

        for fk in self.faces.keys() {
            let Some((pos_arr, nor_arr)) = face_triangle(self, fk) else { continue };
            let proj: Vec<Option<(f32, f32, f32)>> = pos_arr.iter().map(|p| cam.project(*p)).collect();
            let (Some(p0), Some(p1), Some(p2)) = (&proj[0], &proj[1], &proj[2]) else { continue };
            let (px0, py0) = cam.ndc_to_px(p0.0, p0.1, s.width, s.height);
            let (px1, py1) = cam.ndc_to_px(p1.0, p1.1, s.width, s.height);
            let (px2, py2) = cam.ndc_to_px(p2.0, p2.1, s.width, s.height);
            let shade_v = |n: Vec3| -> f32 { (s.ambient + n.dot(ld).max(0.0)).min(1.0) };
            let col = [(shade_v(nor_arr[0]) * 220.0) as u8,
                       (shade_v(nor_arr[1]) * 200.0) as u8,
                       (shade_v(nor_arr[2]) * 185.0) as u8];
            let col_f = [col[0] as f32 / 255.0, col[1] as f32 / 255.0, col[2] as f32 / 255.0];
            rasterise_triangle(
                (px0 as f32, py0 as f32, p0.2, nor_arr[0]),
                (px1 as f32, py1 as f32, p1.2, nor_arr[1]),
                (px2 as f32, py2 as f32, p2.2, nor_arr[2]),
                col_f, &mut pixels, &mut zbuf, w, h,
            );
        }
        pixels
    }
}

fn face_triangle(mesh: &Mesh, fk: FaceKey) -> Option<([Vec3; 3], [Vec3; 3])> {
    let face = mesh.faces.get(fk)?;
    let mut vks = Vec::with_capacity(4);
    let mut hek = face.half_edge;
    for _ in 0..32 {
        let he = mesh.half_edges.get(hek)?;
        vks.push(he.origin);
        let next = he.next;
        if next == face.half_edge { break; }
        hek = next;
    }
    if vks.len() < 3 { return None; }
    let p0 = mesh.vertices.get(vks[0])?.position;
    let p1 = mesh.vertices.get(vks[1])?.position;
    let p2 = mesh.vertices.get(vks[2])?.position;
    let n0 = mesh.vertices.get(vks[0])?.normal;
    let n1 = mesh.vertices.get(vks[1])?.normal;
    let n2 = mesh.vertices.get(vks[2])?.normal;
    Some(([p0, p1, p2], [n0, n1, n2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_turntable_produces_correct_frame_count() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let s = TurntableSettings { frame_count: 4, width: 64, height: 64, ..Default::default() };
        let frames = mesh.render_turntable(&s);
        assert_eq!(frames.len(), 4);
        assert_eq!(frames[0].len(), 64 * 64);
    }

    #[test]
    fn test_turntable_pixels_not_all_bg() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let s = TurntableSettings { frame_count: 1, width: 128, height: 128, ..Default::default() };
        let frames = mesh.render_turntable(&s);
        let non_bg = frames[0].iter().filter(|&&p| p != s.bg_color).count();
        assert!(non_bg > 100, "sphere should cover many pixels, got {non_bg}");
    }

    #[test]
    fn test_render_frame_at_returns_correct_size() {
        let mesh = Primitives::create_cube(1.0);
        let s = TurntableSettings { width: 32, height: 32, ..Default::default() };
        let frame = mesh.render_frame_at(45.0, &s);
        assert_eq!(frame.len(), 32 * 32);
    }
}
