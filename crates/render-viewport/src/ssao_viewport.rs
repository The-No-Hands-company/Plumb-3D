//! Screen-Space Ambient Occlusion (SSAO) for the real-time viewport.
//!
//! CPU-side hemisphere sampling against the linearized depth buffer.
//! Output is a per-pixel AO factor [0.0, 1.0] that the compositor multiplies
//! onto the lit color before display.

use core_math::{vec3, Mat4, Vec3};

/// SSAO configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SsaoSettings {
    pub enabled: bool,
    /// World-space sample hemisphere radius.
    pub radius: f32,
    /// Depth bias to avoid self-occlusion acne.
    pub bias: f32,
    /// Number of hemisphere samples (more = better quality, higher cost).
    pub samples: usize,
    /// AO intensity exponent (1.0 = linear, >1 = darker shadows).
    pub power: f32,
}

impl Default for SsaoSettings {
    fn default() -> Self {
        Self { enabled: true, radius: 0.5, bias: 0.025, samples: 16, power: 1.8 }
    }
}

/// SSAO kernel — holds the fixed hemisphere sample offsets.
#[derive(Debug, Clone)]
pub struct SsaoKernel {
    samples: Vec<Vec3>,
}

impl SsaoKernel {
    #[must_use]
    pub fn new(count: usize) -> Self {
        let mut samples = Vec::with_capacity(count);
        for i in 0..count {
            let t = i as f32 / count as f32;
            // Halton (2,3) for the hemisphere direction
            let phi = halton(i + 1, 2) * std::f32::consts::TAU;
            let cos_theta = halton(i + 1, 3);
            let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
            let scale = lerp(0.1, 1.0, t * t); // cluster near origin
            samples.push(vec3(
                phi.cos() * sin_theta * scale,
                phi.sin() * sin_theta * scale,
                cos_theta * scale,
            ));
        }
        Self { samples }
    }

    /// Compute per-pixel AO from a linearized depth buffer and a normal buffer.
    ///
    /// `depth_linear[y * w + x]` holds eye-space Z (positive into screen).
    /// `normals[y * w + x]` holds view-space normals (may be `[0,0,1]` if no geometry).
    /// Returns AO values in `[0.0, 1.0]` — 0.0 is fully occluded.
    #[must_use]
    pub fn compute(
        &self,
        depth_linear: &[f32],
        normals: &[[f32; 3]],
        width: usize,
        height: usize,
        proj: &Mat4,
        settings: &SsaoSettings,
    ) -> Vec<f32> {
        if !settings.enabled || depth_linear.is_empty() {
            return vec![1.0; width * height];
        }

        let inv_proj = proj.inverse();
        let mut ao = vec![1.0_f32; width * height];
        let scale = settings.radius;
        let bias = settings.bias;
        let power = settings.power;

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let frag_depth = depth_linear[idx];
                if frag_depth >= 0.999 {
                    continue; // background
                }

                let ndc_x = (x as f32 + 0.5) / width as f32 * 2.0 - 1.0;
                let ndc_y = 1.0 - (y as f32 + 0.5) / height as f32 * 2.0;
                let frag_pos = unproject(ndc_x, ndc_y, frag_depth, &inv_proj);

                let normal = {
                    let n = normals[idx];
                    let v = vec3(n[0], n[1], n[2]);
                    if v.length_squared() < 1e-6 { vec3(0.0, 0.0, 1.0) } else { v.normalize() }
                };

                let (tangent, bitangent) = build_tbn(normal);
                let mut occlusion = 0.0_f32;

                for sample in &self.samples {
                    // Rotate sample into view-space hemisphere
                    let s = tangent * sample.x + bitangent * sample.y + normal * sample.z;
                    let sample_pos = frag_pos + s * scale;

                    // Project sample to get its depth
                    let clip = proj.transform_point3(sample_pos);
                    let sx = ((clip.x * 0.5 + 0.5) * width as f32) as isize;
                    let sy = (((1.0 - clip.y) * 0.5) * height as f32) as isize;

                    if sx < 0 || sy < 0 || sx >= width as isize || sy >= height as isize {
                        continue;
                    }
                    let sample_depth = depth_linear[sy as usize * width + sx as usize];
                    let range_check = smoothstep(0.0, 1.0, scale / (frag_pos.z - sample_pos.z).abs().max(1e-5));
                    if sample_depth + bias < clip.z * 0.5 + 0.5 {
                        occlusion += range_check;
                    }
                }

                let raw = 1.0 - occlusion / self.samples.len() as f32;
                ao[idx] = raw.clamp(0.0, 1.0).powf(power);
            }
        }
        ao
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn halton(mut index: usize, base: usize) -> f32 {
    let mut result = 0.0_f32;
    let mut denom = 1.0_f32;
    while index > 0 {
        denom *= base as f32;
        result += (index % base) as f32 / denom;
        index /= base;
    }
    result
}

#[inline] fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline] fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn unproject(ndcx: f32, ndcy: f32, depth_01: f32, inv_proj: &Mat4) -> Vec3 {
    let ndc_z = depth_01 * 2.0 - 1.0;
    let clip = vec3(ndcx, ndcy, ndc_z);
    inv_proj.transform_point3(clip)
}

fn build_tbn(normal: Vec3) -> (Vec3, Vec3) {
    let up = if normal.z.abs() < 0.999 { vec3(0.0, 0.0, 1.0) } else { vec3(1.0, 0.0, 0.0) };
    let tangent = normal.cross(up).normalize();
    let bitangent = normal.cross(tangent);
    (tangent, bitangent)
}
