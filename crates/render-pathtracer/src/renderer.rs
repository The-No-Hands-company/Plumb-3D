use crate::camera::PathtracerCamera;
use crate::integrator::trace_path_with_aovs;
use crate::scene::PathTracerScene;
use core_math::Vec3;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// Diagnostic / AOV pass view mode for inspecting path-traced buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderPassView {
    #[default]
    Beauty,
    Albedo,
    Normal,
    Depth,
    ObjectId,
    Emission,
    Roughness,
    Metallic,
    AmbientOcclusion,
}

/// Configuration parameters for an offline production render job
#[derive(Debug, Clone, Copy)]
pub struct RenderSettings {
    pub width: u32,
    pub height: u32,
    pub max_bounces: u32,
    pub target_samples: u32,
    /// Adaptive noise threshold (0.0 disables adaptive early-out; ~0.015 skips converged pixels).
    pub adaptive_threshold: f32,
    /// Motion blur shutter duration in frames (0.0 = off, 1.0 = full-frame shutter).
    pub motion_blur_shutter: f32,
    /// Shadow cascade count for directional lights (1 = single map, up to 4).
    pub shadow_cascade_count: u32,
    /// Per-cascade split depths override (None = automatic logarithmic splits).
    pub shadow_cascade_splits: Option<[f32; 4]>,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            width: 640,
            height: 360,
            max_bounces: 4,
            target_samples: 64,
            adaptive_threshold: 0.015,
            motion_blur_shutter: 0.0,
            shadow_cascade_count: 1,
            shadow_cascade_splits: None,
        }
    }
}

/// Computes logarithmic + uniform blend cascade split depths for a given view frustum.
#[must_use]
pub fn compute_cascade_splits(near: f32, far: f32, count: u32, lambda: f32) -> Vec<f32> {
    let count = count.clamp(1, 4) as usize;
    let mut splits = Vec::with_capacity(count);
    for i in 1..=count {
        let t = i as f32 / count as f32;
        let log = near * (far / near.max(1e-5)).powf(t);
        let uniform = near + (far - near) * t;
        splits.push(lambda * log + (1.0 - lambda) * uniform);
    }
    splits
}

/// Accumulating progressive floating-point radiance buffer with first-hit feature AOVs
/// and per-pixel adaptive sampling statistics.
#[derive(Debug, Clone)]
pub struct RenderBuffer {
    pub width: u32,
    pub height: u32,
    pub accumulated_radiance: Vec<Vec3>,
    pub albedo_aov: Vec<Vec3>,
    pub normal_aov: Vec<Vec3>,
    pub depth_aov: Vec<f32>,
    pub id_aov: Vec<u32>,
    pub emission_aov: Vec<Vec3>,
    pub roughness_aov: Vec<f32>,
    pub metallic_aov: Vec<f32>,
    pub ao_aov: Vec<f32>,
    pub accumulated_lum_sq: Vec<f32>,
    pub pixel_sample_counts: Vec<u32>,
    pub converged_mask: Vec<bool>,
    pub samples_rendered: u32,
}

impl RenderBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            accumulated_radiance: vec![Vec3::ZERO; size],
            albedo_aov: vec![Vec3::ZERO; size],
            normal_aov: vec![Vec3::ZERO; size],
            depth_aov: vec![0.0; size],
            id_aov: vec![0; size],
            emission_aov: vec![Vec3::ZERO; size],
            roughness_aov: vec![0.0; size],
            metallic_aov: vec![0.0; size],
            ao_aov: vec![1.0; size],
            accumulated_lum_sq: vec![0.0; size],
            pixel_sample_counts: vec![0; size],
            converged_mask: vec![false; size],
            samples_rendered: 0,
        }
    }

    pub fn clear(&mut self) {
        self.accumulated_radiance.fill(Vec3::ZERO);
        self.albedo_aov.fill(Vec3::ZERO);
        self.normal_aov.fill(Vec3::ZERO);
        self.depth_aov.fill(0.0);
        self.id_aov.fill(0);
        self.emission_aov.fill(Vec3::ZERO);
        self.roughness_aov.fill(0.0);
        self.metallic_aov.fill(0.0);
        self.ao_aov.fill(1.0);
        self.accumulated_lum_sq.fill(0.0);
        self.pixel_sample_counts.fill(0);
        self.converged_mask.fill(false);
        self.samples_rendered = 0;
    }

    /// Fraction of pixels that have converged under adaptive sampling (`0.0..=1.0`).
    pub fn converged_ratio(&self) -> f32 {
        if self.converged_mask.is_empty() {
            return 0.0;
        }
        let conv = self.converged_mask.iter().filter(|&&c| c).count();
        conv as f32 / self.converged_mask.len() as f32
    }

    /// Renders one complete progressive sample pass across all pixels in parallel using Rayon
    pub fn render_sample_pass(
        &mut self,
        scene: &PathTracerScene,
        camera: &PathtracerCamera,
        max_bounces: u32,
        cancel_token: Option<&AtomicBool>,
    ) -> bool {
        self.render_sample_pass_adaptive(scene, camera, max_bounces, 0.0, cancel_token)
    }

    /// Renders one progressive sample pass, skipping pixels whose luminance standard error
    /// has converged below `adaptive_threshold` (when `adaptive_threshold > 0.0` and `samples >= 8`).
    pub fn render_sample_pass_adaptive(
        &mut self,
        scene: &PathTracerScene,
        camera: &PathtracerCamera,
        max_bounces: u32,
        adaptive_threshold: f32,
        cancel_token: Option<&AtomicBool>,
    ) -> bool {
        if let Some(token) = cancel_token {
            if token.load(Ordering::Relaxed) {
                return false;
            }
        }

        let width = self.width;
        let height = self.height;
        let sample_idx = self.samples_rendered;

        // Parallel scanline iteration via Rayon
        let w_usize = width as usize;
        self.accumulated_radiance
            .par_chunks_exact_mut(w_usize)
            .zip(self.albedo_aov.par_chunks_exact_mut(w_usize))
            .zip(self.normal_aov.par_chunks_exact_mut(w_usize))
            .zip(self.depth_aov.par_chunks_exact_mut(w_usize))
            .zip(self.id_aov.par_chunks_exact_mut(w_usize))
            .zip(self.accumulated_lum_sq.par_chunks_exact_mut(w_usize))
            .zip(self.pixel_sample_counts.par_chunks_exact_mut(w_usize))
            .zip(self.converged_mask.par_chunks_exact_mut(w_usize))
            .enumerate()
            .for_each(
                |(y_idx, (((((((row, alb_row), norm_row), depth_row), id_row), lum_sq_row), cnt_row), conv_row))| {
                    let y = (height - 1 - y_idx as u32) as f32;
                    let mut seed =
                        ((y_idx as u64) << 32) | ((sample_idx as u64) << 16) | (0x9E3779B97F4A7C15);

                    let mut rng = || {
                        seed = seed
                            .wrapping_mul(6364136223846793005)
                            .wrapping_add(1442695040888963407);
                        ((seed >> 32) as u32 as f32) / (u32::MAX as f32)
                    };

                    for x_idx in 0..w_usize {
                        if conv_row[x_idx] {
                            continue;
                        }
                        let x = x_idx as f32;
                        let u = (x + rng()) / (width as f32);
                        let v = (y + rng()) / (height as f32);

                        let ray = camera.get_ray(u, v, &mut rng);
                        let sample = trace_path_with_aovs(scene, &ray, max_bounces, &mut rng);

                        let color = sample.radiance;
                        let valid_color =
                            if color.x.is_finite() && color.y.is_finite() && color.z.is_finite() {
                                color.max(Vec3::ZERO)
                            } else {
                                Vec3::ZERO
                            };

                        row[x_idx] += valid_color;
                        if sample.albedo.is_finite() {
                            alb_row[x_idx] += sample.albedo.max(Vec3::ZERO);
                        }
                        if sample.normal.is_finite() {
                            norm_row[x_idx] += sample.normal;
                        }
                        if sample.depth.is_finite() {
                            depth_row[x_idx] += sample.depth;
                        }
                        if sample.material_id > 0 {
                            id_row[x_idx] = sample.material_id;
                        }
                        let lum =
                            0.2126 * valid_color.x + 0.7152 * valid_color.y + 0.0722 * valid_color.z;
                        lum_sq_row[x_idx] += lum * lum;
                        cnt_row[x_idx] += 1;

                        let n = cnt_row[x_idx];
                        if adaptive_threshold > 0.0 && n >= 8 {
                            let inv_n = 1.0 / n as f32;
                            let mean_vec = row[x_idx] * inv_n;
                            let mean_lum =
                                0.2126 * mean_vec.x + 0.7152 * mean_vec.y + 0.0722 * mean_vec.z;
                            let var = (lum_sq_row[x_idx] * inv_n - mean_lum * mean_lum).max(0.0);
                            let std_err = (var * inv_n).sqrt() / (mean_lum + 0.05);
                            if std_err < adaptive_threshold {
                                conv_row[x_idx] = true;
                            }
                        }
                    }
                },
            );

        self.samples_rendered += 1;
        true
    }

    /// Converts the floating-point radiance buffer into an sRGB 8-bit RGBA image
    pub fn to_rgba8(&self) -> Vec<u8> {
        self.to_rgba8_internal(false)
    }

    /// Converts using ACES Filmic tone mapping for rich cinematic contrast and highlights
    pub fn to_rgba8_filmic(&self) -> Vec<u8> {
        self.to_rgba8_internal(true)
    }

    fn to_rgba8_internal(&self, filmic: bool) -> Vec<u8> {
        let size = (self.width * self.height) as usize;
        let mut bytes = Vec::with_capacity(size * 4);

        let inv_samples = if self.samples_rendered > 0 {
            1.0 / self.samples_rendered as f32
        } else {
            1.0
        };

        for &radiance in &self.accumulated_radiance {
            let color = radiance * inv_samples;

            let mapped = if filmic {
                // ACES Filmic tone mapping curve (Krzysztof Narkowicz)
                let a = 2.51_f32;
                let b = 0.03_f32;
                let c = 2.43_f32;
                let d = 0.59_f32;
                let e = 0.14_f32;
                ((color * (a * color + b)) / (color * (c * color + d) + e))
                    .clamp(Vec3::ZERO, Vec3::ONE)
            } else {
                // Reinhard tone mapping: c / (1 + c)
                color / (Vec3::ONE + color)
            };

            // sRGB gamma correction (approx 2.2)
            let gamma = 1.0 / 2.2;
            let r = (mapped.x.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;
            let g = (mapped.y.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;
            let b = (mapped.z.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;

            bytes.push(r);
            bytes.push(g);
            bytes.push(b);
            bytes.push(255);
        }

        bytes
    }

    /// Saves the current render buffer to a PNG file on disk
    pub fn save_png(&self, path: &str) -> Result<(), String> {
        self.save_png_filmic(path, false)
    }

    /// Saves the current render buffer using ACES filmic tone mapping
    pub fn save_png_filmic(&self, path: &str, filmic: bool) -> Result<(), String> {
        let rgba = self.to_rgba8_internal(filmic);
        image::save_buffer(
            path,
            &rgba,
            self.width,
            self.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("Failed to save render to {}: {}", path, e))
    }

    /// Converts using full post-production pipeline (bloom, vignette, color grading, ACES filmic)
    pub fn to_rgba8_post_processed(
        &self,
        settings: &crate::post_process::PostProcessSettings,
    ) -> Vec<u8> {
        let size = (self.width * self.height) as usize;
        if self.pixel_sample_counts.len() == size
            && self.pixel_sample_counts.iter().any(|&c| c > 0)
        {
            let mut norm_rad = Vec::with_capacity(size);
            let mut norm_alb = Vec::with_capacity(size);
            let mut norm_nrm = Vec::with_capacity(size);
            for i in 0..size {
                let inv = 1.0 / self.pixel_sample_counts[i].max(1) as f32;
                norm_rad.push(self.accumulated_radiance[i] * inv);
                norm_alb.push(self.albedo_aov[i] * inv);
                norm_nrm.push((self.normal_aov[i] * inv).normalize_or_zero());
            }
            return crate::post_process::apply_post_processing_with_aovs(
                &norm_rad,
                &norm_alb,
                &norm_nrm,
                self.width,
                self.height,
                1,
                settings,
            );
        }
        crate::post_process::apply_post_processing_with_aovs(
            &self.accumulated_radiance,
            &self.albedo_aov,
            &self.normal_aov,
            self.width,
            self.height,
            self.samples_rendered,
            settings,
        )
    }

    /// Converts the selected AOV / diagnostic pass (`Beauty`, `Albedo`, or `Normal`) into RGBA8 bytes.
    pub fn to_rgba8_pass(
        &self,
        pass: RenderPassView,
        settings: &crate::post_process::PostProcessSettings,
    ) -> Vec<u8> {
        match pass {
            RenderPassView::Beauty => self.to_rgba8_post_processed(settings),
            RenderPassView::Albedo => self
                .albedo_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &a)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let c = (a * inv).clamp(Vec3::ZERO, Vec3::ONE);
                    let g = 1.0 / 2.2;
                    [
                        (c.x.powf(g) * 255.0) as u8,
                        (c.y.powf(g) * 255.0) as u8,
                        (c.z.powf(g) * 255.0) as u8,
                        255,
                    ]
                })
                .collect(),
            RenderPassView::Normal => self
                .normal_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &n)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let c = ((n * inv).normalize_or_zero() * 0.5 + Vec3::splat(0.5))
                        .clamp(Vec3::ZERO, Vec3::ONE);
                    [
                        (c.x * 255.0) as u8,
                        (c.y * 255.0) as u8,
                        (c.z * 255.0) as u8,
                        255,
                    ]
                })
                .collect(),
            RenderPassView::Depth => self
                .depth_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &d)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let avg_d = d * inv;
                    let v = (1.0 - (avg_d / 30.0).clamp(0.0, 1.0)) * 255.0;
                    let b = v as u8;
                    [b, b, b, 255]
                })
                .collect(),
            RenderPassView::ObjectId => self
                .id_aov
                .iter()
                .flat_map(|&id| {
                    if id == 0 {
                        [0_u8, 0, 0, 255]
                    } else {
                        let h = id.wrapping_mul(2654435761);
                        [
                            ((h >> 16) & 0xFF) as u8,
                            ((h >> 8) & 0xFF) as u8,
                            (h & 0xFF) as u8,
                            255,
                        ]
                    }
                })
                .collect(),
            RenderPassView::Emission => self
                .emission_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &e)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let c = (e * inv).clamp(Vec3::ZERO, Vec3::ONE);
                    let g = 1.0 / 2.2;
                    [(c.x.powf(g) * 255.0) as u8, (c.y.powf(g) * 255.0) as u8, (c.z.powf(g) * 255.0) as u8, 255]
                })
                .collect(),
            RenderPassView::Roughness => self
                .roughness_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &r)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let v = (r * inv).clamp(0.0, 1.0);
                    let b = (v * 255.0) as u8;
                    [b, b, b, 255]
                })
                .collect(),
            RenderPassView::Metallic => self
                .metallic_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &m)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let v = (m * inv).clamp(0.0, 1.0);
                    let b = (v * 255.0) as u8;
                    [b, b, b, 255]
                })
                .collect(),
            RenderPassView::AmbientOcclusion => self
                .ao_aov
                .iter()
                .enumerate()
                .flat_map(|(i, &ao)| {
                    let inv = 1.0 / self.pixel_sample_counts.get(i).copied().unwrap_or(self.samples_rendered).max(1) as f32;
                    let v = (ao * inv).clamp(0.0, 1.0);
                    let b = (v * 255.0) as u8;
                    [b, b, b, 255]
                })
                .collect(),
        }
    }

    /// Saves the current render buffer with post-processing to a PNG file on disk
    pub fn save_png_post_processed(
        &self,
        path: &str,
        settings: &crate::post_process::PostProcessSettings,
    ) -> Result<(), String> {
        let rgba = self.to_rgba8_post_processed(settings);
        image::save_buffer(
            path,
            &rgba,
            self.width,
            self.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("Failed to save render to {}: {}", path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::post_process::PostProcessSettings;

    #[test]
    fn test_adaptive_sampling_and_aov_pass_views() {
        let scene = PathTracerScene::new(Vec::new(), vec![Material::lambertian(Vec3::ONE)]);
        let cam = PathtracerCamera::new(
            Vec3::new(0.0, 2.0, 6.0),
            Vec3::ZERO,
            Vec3::Y,
            45.0_f32.to_radians(),
            1.0,
        );
        let mut buf = RenderBuffer::new(8, 8);
        for _ in 0..10 {
            assert!(buf.render_sample_pass_adaptive(&scene, &cam, 2, 0.05, None));
        }
        assert!(
            buf.converged_ratio() > 0.5,
            "Uniform sky pixels should converge under adaptive sampling"
        );
        let post = PostProcessSettings::default();
        assert_eq!(buf.to_rgba8_pass(RenderPassView::Beauty, &post).len(), 8 * 8 * 4);
        assert_eq!(buf.to_rgba8_pass(RenderPassView::Albedo, &post).len(), 8 * 8 * 4);
        assert_eq!(buf.to_rgba8_pass(RenderPassView::Normal, &post).len(), 8 * 8 * 4);
    }
}
