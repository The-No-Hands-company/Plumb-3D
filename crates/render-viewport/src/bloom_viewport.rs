//! Viewport Bloom — multi-pass Gaussian threshold + blur composited additively.
//!
//! Works on a linear RGBA `&mut [[f32; 4]]` pixel buffer that the caller
//! extracts from the rendered frame, processes, and writes back.

/// Viewport bloom configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportBloomSettings {
    pub enabled: bool,
    /// Luminance threshold above which a pixel contributes to bloom.
    pub threshold: f32,
    /// Knee softness around the threshold (0 = hard clip, 1 = very soft).
    pub knee: f32,
    /// Additive blend intensity of the blurred glow on the final image.
    pub intensity: f32,
    /// Blur spread in pixels (approximate standard deviation).
    pub radius: f32,
}

impl Default for ViewportBloomSettings {
    fn default() -> Self {
        Self { enabled: true, threshold: 0.9, knee: 0.3, intensity: 0.6, radius: 4.0 }
    }
}

/// Applies bloom in-place on a linear RGBA pixel buffer (`width × height`).
///
/// The buffer is modified: bright pixels bleed glow additively into neighbours.
/// Expects and produces linear-light values (not gamma-corrected).
pub fn apply_bloom(
    pixels: &mut [[f32; 4]],
    width: usize,
    height: usize,
    settings: &ViewportBloomSettings,
) {
    if !settings.enabled || width == 0 || height == 0 {
        return;
    }

    // 1. Extract bright-pass
    let mut bright: Vec<[f32; 4]> = pixels
        .iter()
        .map(|&p| {
            let lum = 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
            let w = threshold_weight(lum, settings.threshold, settings.knee);
            [p[0] * w, p[1] * w, p[2] * w, p[3]]
        })
        .collect();

    // 2. Two-pass separable Gaussian blur (horizontal then vertical)
    let radius = settings.radius.round() as usize;
    let kernel = gaussian_kernel(radius);
    let mut tmp = vec![[0.0_f32; 4]; width * height];

    // Horizontal pass
    for y in 0..height {
        for x in 0..width {
            let mut acc = [0.0_f32; 4];
            let mut weight_sum = 0.0_f32;
            for (k, &w) in kernel.iter().enumerate() {
                let sx = x as isize + k as isize - radius as isize;
                if sx >= 0 && sx < width as isize {
                    let p = bright[y * width + sx as usize];
                    acc[0] += p[0] * w;
                    acc[1] += p[1] * w;
                    acc[2] += p[2] * w;
                    weight_sum += w;
                }
            }
            if weight_sum > 0.0 {
                tmp[y * width + x] = [acc[0] / weight_sum, acc[1] / weight_sum, acc[2] / weight_sum, 1.0];
            }
        }
    }

    // Vertical pass
    for y in 0..height {
        for x in 0..width {
            let mut acc = [0.0_f32; 4];
            let mut weight_sum = 0.0_f32;
            for (k, &w) in kernel.iter().enumerate() {
                let sy = y as isize + k as isize - radius as isize;
                if sy >= 0 && sy < height as isize {
                    let p = tmp[sy as usize * width + x];
                    acc[0] += p[0] * w;
                    acc[1] += p[1] * w;
                    acc[2] += p[2] * w;
                    weight_sum += w;
                }
            }
            if weight_sum > 0.0 {
                bright[y * width + x] = [acc[0] / weight_sum, acc[1] / weight_sum, acc[2] / weight_sum, 1.0];
            }
        }
    }

    // 3. Additive composite
    let s = settings.intensity;
    for (dst, src) in pixels.iter_mut().zip(bright.iter()) {
        dst[0] = (dst[0] + src[0] * s).min(1.0);
        dst[1] = (dst[1] + src[1] * s).min(1.0);
        dst[2] = (dst[2] + src[2] * s).min(1.0);
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn threshold_weight(lum: f32, threshold: f32, knee: f32) -> f32 {
    let soft = threshold * knee.max(1e-5);
    if lum < threshold - soft {
        0.0
    } else if lum < threshold + soft {
        // quadratic curve in the knee region
        let remap = lum - (threshold - soft);
        (remap / (2.0 * soft)).min(1.0).powf(2.0)
    } else {
        1.0
    }
}

fn gaussian_kernel(radius: usize) -> Vec<f32> {
    let sigma = (radius as f32 / 2.0).max(0.5);
    let size = 2 * radius + 1;
    let mut k: Vec<f32> = (0..size)
        .map(|i| {
            let x = i as f32 - radius as f32;
            (-0.5 * (x / sigma).powi(2)).exp()
        })
        .collect();
    let sum: f32 = k.iter().sum();
    if sum > 0.0 { k.iter_mut().for_each(|v| *v /= sum); }
    k
}
