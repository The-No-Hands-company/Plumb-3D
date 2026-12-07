use core_math::{vec3, Vec3};

/// Post-production compositor settings for production path tracer renders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostProcessSettings {
    pub enabled: bool,
    pub bloom_enabled: bool,
    pub bloom_threshold: f32,
    pub bloom_intensity: f32,
    pub bloom_radius: usize,
    pub vignette_intensity: f32,
    pub chromatic_aberration: f32,
    pub temperature: f32,
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub filmic_tonemap: bool,
    pub agx_tonemap: bool,
    pub denoise_enabled: bool,
    pub denoise_settings: crate::denoiser::DenoiseSettings,
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            bloom_enabled: true,
            bloom_threshold: 1.15,
            bloom_intensity: 0.35,
            bloom_radius: 12,
            vignette_intensity: 0.28,
            chromatic_aberration: 0.0,
            temperature: 0.0,
            exposure: 1.0,
            contrast: 1.08,
            saturation: 1.12,
            filmic_tonemap: true,
            agx_tonemap: true,
            denoise_enabled: true,
            denoise_settings: crate::denoiser::DenoiseSettings::default(),
        }
    }
}

/// AgX cinematic tone mapper (Blender 4.x+ / 2026 standard): preserves hue linearity in highlights.
#[must_use]
pub fn agx_tonemap(col: Vec3) -> Vec3 {
    let c = col.max(Vec3::splat(1e-6));
    let mut v = vec3(
        0.84247906 * c.x + 0.078_433_6 * c.y + 0.07922375 * c.z,
        0.04232824 * c.x + 0.87846864 * c.y + 0.07916613 * c.z,
        0.04237565 * c.x + 0.078_433_6 * c.y + 0.879_143 * c.z,
    );
    let min_ev = -12.47393_f32;
    let max_ev = 4.026069_f32;
    v = vec3(
        v.x.max(1e-6).log2().clamp(min_ev, max_ev),
        v.y.max(1e-6).log2().clamp(min_ev, max_ev),
        v.z.max(1e-6).log2().clamp(min_ev, max_ev),
    );
    let t = (v - Vec3::splat(min_ev)) / (max_ev - min_ev);
    let t2 = t * t;
    let t4 = t2 * t2;
    let s = 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2
        + 0.1191 * t
        - Vec3::splat(0.00232);
    let out = vec3(
        1.196_879 * s.x - 0.09802088 * s.y - 0.09902974 * s.z,
        -0.05289685 * s.x + 1.151_903_2 * s.y - 0.09896118 * s.z,
        -0.05297163 * s.x - 0.09804345 * s.y + 1.151_073_7 * s.z,
    )
    .max(Vec3::ZERO);
    vec3(out.x.powf(2.2), out.y.powf(2.2), out.z.powf(2.2)).clamp(Vec3::ZERO, Vec3::ONE)
}

/// Applies high-end post-production (bloom, vignette, color grading, ACES filmic) to linear radiance.
pub fn apply_post_processing(
    radiance: &[Vec3],
    width: u32,
    height: u32,
    samples: u32,
    settings: &PostProcessSettings,
) -> Vec<u8> {
    apply_post_processing_impl(radiance, None, None, width, height, samples, settings)
}

/// Feature-guided post-production using first-hit Albedo and Normal AOVs for sharper denoising.
pub fn apply_post_processing_with_aovs(
    radiance: &[Vec3],
    albedo_aov: &[Vec3],
    normal_aov: &[Vec3],
    width: u32,
    height: u32,
    samples: u32,
    settings: &PostProcessSettings,
) -> Vec<u8> {
    apply_post_processing_impl(
        radiance,
        Some(albedo_aov),
        Some(normal_aov),
        width,
        height,
        samples,
        settings,
    )
}

fn apply_post_processing_impl(
    radiance: &[Vec3],
    albedo_aov: Option<&[Vec3]>,
    normal_aov: Option<&[Vec3]>,
    width: u32,
    height: u32,
    samples: u32,
    settings: &PostProcessSettings,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let size = w * h;
    let inv_samples = if samples > 0 {
        1.0 / samples as f32
    } else {
        1.0
    };

    let mut linear_colors: Vec<Vec3> = radiance
        .iter()
        .map(|&rad| rad * inv_samples * settings.exposure.max(0.01))
        .collect();

    // 0. Wavelet Denoising (Feature-guided Edge-Avoiding Â-Trous Bilateral filter)
    if settings.enabled && settings.denoise_enabled {
        linear_colors = match (albedo_aov, normal_aov) {
            (Some(alb), Some(norm)) if alb.len() == size && norm.len() == size => {
                let alb_avg: Vec<Vec3> = alb.iter().map(|&a| a * inv_samples).collect();
                let norm_avg: Vec<Vec3> = norm
                    .iter()
                    .map(|&n| (n * inv_samples).normalize_or_zero())
                    .collect();
                crate::denoiser::denoise_radiance_guided(
                    &linear_colors,
                    &alb_avg,
                    &norm_avg,
                    width,
                    height,
                    &settings.denoise_settings,
                )
            }
            _ => crate::denoiser::denoise_radiance(
                &linear_colors,
                width,
                height,
                &settings.denoise_settings,
            ),
        };
    }

    // 1. Bloom Extraction & Multi-pass Separable Gaussian Blur
    if settings.enabled && settings.bloom_enabled && settings.bloom_intensity > 0.001 {
        let mut bloom_buf: Vec<Vec3> = linear_colors
            .iter()
            .map(|&c| {
                let max_ch = c.x.max(c.y).max(c.z);
                if max_ch > settings.bloom_threshold {
                    c * ((max_ch - settings.bloom_threshold) / max_ch.max(1e-4))
                } else {
                    Vec3::ZERO
                }
            })
            .collect();

        // Horizontal blur pass
        let radius = settings.bloom_radius.clamp(2, 24) as i32;
        let mut temp_buf = vec![Vec3::ZERO; size];
        for y in 0..h {
            for x in 0..w {
                let mut acc = Vec3::ZERO;
                let mut weight_sum = 0.0_f32;
                for k in -radius..=radius {
                    let nx = (x as i32 + k).clamp(0, w as i32 - 1) as usize;
                    let weight = (-((k * k) as f32) / (2.0 * (radius as f32 * 0.45).powi(2))).exp();
                    acc += bloom_buf[y * w + nx] * weight;
                    weight_sum += weight;
                }
                temp_buf[y * w + x] = acc / weight_sum.max(1e-4);
            }
        }

        // Vertical blur pass
        for x in 0..w {
            for y in 0..h {
                let mut acc = Vec3::ZERO;
                let mut weight_sum = 0.0_f32;
                for k in -radius..=radius {
                    let ny = (y as i32 + k).clamp(0, h as i32 - 1) as usize;
                    let weight = (-((k * k) as f32) / (2.0 * (radius as f32 * 0.45).powi(2))).exp();
                    acc += temp_buf[ny * w + x] * weight;
                    weight_sum += weight;
                }
                bloom_buf[y * w + x] = acc / weight_sum.max(1e-4);
            }
        }

        // Composite bloom back into scene linear buffer
        let intensity = settings.bloom_intensity;
        for i in 0..size {
            linear_colors[i] += bloom_buf[i] * intensity;
        }
    }

    // 2. Vignette, Chromatic Aberration, Color Grading, Tone Mapping, Gamma
    let mut out_bytes = Vec::with_capacity(size * 4);
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let max_dist_sq = cx * cx + cy * cy;

    for y in 0..h {
        let dy = y as f32 - cy;
        for x in 0..w {
            let dx = x as f32 - cx;
            let dist_sq = dx * dx + dy * dy;

            // Chromatic Aberration: radial channel displacement
            let mut color = if settings.enabled && settings.chromatic_aberration > 0.001 {
                let r_norm = (dist_sq / max_dist_sq).sqrt();
                let shift = settings.chromatic_aberration * 4.0 * r_norm;
                let inv_dist = if dist_sq > 1e-4 {
                    1.0 / dist_sq.sqrt()
                } else {
                    0.0
                };
                let dir_x = dx * inv_dist;
                let dir_y = dy * inv_dist;
                let rx =
                    ((x as f32 + dir_x * shift).round() as isize).clamp(0, w as isize - 1) as usize;
                let ry =
                    ((y as f32 + dir_y * shift).round() as isize).clamp(0, h as isize - 1) as usize;
                let bx =
                    ((x as f32 - dir_x * shift).round() as isize).clamp(0, w as isize - 1) as usize;
                let by =
                    ((y as f32 - dir_y * shift).round() as isize).clamp(0, h as isize - 1) as usize;

                let r_sample = linear_colors[ry * w + rx].x;
                let g_sample = linear_colors[y * w + x].y;
                let b_sample = linear_colors[by * w + bx].z;
                vec3(r_sample, g_sample, b_sample)
            } else {
                linear_colors[y * w + x]
            };

            if settings.enabled {
                // Vignette: smooth falloff toward screen corners
                if settings.vignette_intensity > 0.001 {
                    let vig_factor = (dist_sq / max_dist_sq).clamp(0.0, 1.0);
                    let vig = 1.0 - vig_factor * settings.vignette_intensity.clamp(0.0, 0.95);
                    color *= vig;
                }

                // White Balance / Temperature grading (-1.0 cool/blue to +1.0 warm/amber)
                if settings.temperature.abs() > 0.001 {
                    let t = settings.temperature.clamp(-1.0, 1.0);
                    if t > 0.0 {
                        color.x *= 1.0 + t * 0.25;
                        color.y *= 1.0 + t * 0.08;
                        color.z *= (1.0 - t * 0.18).max(0.0);
                    } else {
                        let ct = -t;
                        color.x *= (1.0 - ct * 0.18).max(0.0);
                        color.y *= 1.0 + ct * 0.05;
                        color.z *= 1.0 + ct * 0.28;
                    }
                }

                // Color Grading: Saturation
                let lum = color.x * 0.2126 + color.y * 0.7152 + color.z * 0.0722;
                color = vec3(lum, lum, lum).lerp(color, settings.saturation.max(0.0));

                // Color Grading: Contrast S-curve around midtone (0.18)
                color = ((color - 0.18) * settings.contrast.max(0.1) + 0.18).max(Vec3::ZERO);
            }

            // Tone Mapping
            let mapped = if settings.filmic_tonemap && settings.agx_tonemap {
                agx_tonemap(color)
            } else if settings.filmic_tonemap {
                // ACES Filmic curve
                let a = 2.51_f32;
                let b = 0.03_f32;
                let c = 2.43_f32;
                let d = 0.59_f32;
                let e = 0.14_f32;
                ((color * (a * color + b)) / (color * (c * color + d) + e))
                    .clamp(Vec3::ZERO, Vec3::ONE)
            } else {
                color / (Vec3::ONE + color)
            };

            // sRGB Gamma 2.2
            let gamma = 1.0 / 2.2;
            let r = (mapped.x.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;
            let g = (mapped.y.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;
            let b = (mapped.z.powf(gamma).clamp(0.0, 1.0) * 255.0) as u8;

            out_bytes.push(r);
            out_bytes.push(g);
            out_bytes.push(b);
            out_bytes.push(255);
        }
    }

    out_bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agx_tonemap_when_hdr_input_should_compress_safely_in_unit_range() {
        let hdr = vec3(12.0, 2.5, 0.4);
        let mapped = agx_tonemap(hdr);
        assert!(mapped.is_finite());
        assert!(mapped.x >= 0.0 && mapped.x <= 1.0);
        assert!(mapped.y >= 0.0 && mapped.y <= 1.0);
        assert!(mapped.z >= 0.0 && mapped.z <= 1.0);
        assert!(mapped.x > mapped.y && mapped.y > mapped.z);
    }
}
