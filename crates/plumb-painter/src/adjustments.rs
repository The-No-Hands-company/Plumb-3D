//! Parallel image adjustment filters for paint layers and masks (`Levels`, `HSL`, `Blur`, `Invert`).

use geo_kernel::PaintTexture;
use rayon::prelude::*;

/// Supported adjustment filters applied to the active layer channel or mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerAdjustmentFilter {
    Invert,
    Levels,
    Hsl,
    BoxBlur,
}

impl LayerAdjustmentFilter {
    pub const ALL: [Self; 4] = [Self::Invert, Self::Levels, Self::Hsl, Self::BoxBlur];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Invert => "Invert",
            Self::Levels => "Levels",
            Self::Hsl => "Hue / Sat / Light",
            Self::BoxBlur => "Soft Blur",
        }
    }
}

/// Parameters controlling [`apply_adjustment_filter`].
#[derive(Debug, Clone, Copy)]
pub struct AdjustmentParams {
    pub levels_black: f32,
    pub levels_white: f32,
    pub levels_gamma: f32,
    pub sat_scale: f32,
    pub light_offset: f32,
}

impl Default for AdjustmentParams {
    fn default() -> Self {
        Self {
            levels_black: 0.05,
            levels_white: 0.95,
            levels_gamma: 1.0,
            sat_scale: 1.15,
            light_offset: 0.0,
        }
    }
}

/// Applies an adjustment filter in-place across `tex` using `rayon` parallel iteration.
pub fn apply_adjustment_filter(
    tex: &mut PaintTexture,
    filter: LayerAdjustmentFilter,
    params: AdjustmentParams,
) {
    match filter {
        LayerAdjustmentFilter::Invert => {
            tex.data.par_iter_mut().for_each(|px| {
                px[0] = 255 - px[0];
                px[1] = 255 - px[1];
                px[2] = 255 - px[2];
            });
        }
        LayerAdjustmentFilter::Levels => {
            let bp = params.levels_black.clamp(0.0, 0.95);
            let wp = params.levels_white.clamp(bp + 0.02, 1.0);
            let inv_span = 1.0 / (wp - bp);
            let inv_gamma = 1.0 / params.levels_gamma.clamp(0.2, 4.0);
            tex.data.par_iter_mut().for_each(|px| {
                for c in px.iter_mut().take(3) {
                    let v = ((*c as f32 / 255.0 - bp) * inv_span).clamp(0.0, 1.0);
                    *c = (v.powf(inv_gamma) * 255.0).round() as u8;
                }
            });
        }
        LayerAdjustmentFilter::Hsl => {
            let sat = params.sat_scale.clamp(0.0, 2.5);
            let light = params.light_offset.clamp(-0.5, 0.5);
            tex.data.par_iter_mut().for_each(|px| {
                let r = px[0] as f32 / 255.0;
                let g = px[1] as f32 / 255.0;
                let b = px[2] as f32 / 255.0;
                let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                px[0] = ((luma + (r - luma) * sat + light).clamp(0.0, 1.0) * 255.0).round() as u8;
                px[1] = ((luma + (g - luma) * sat + light).clamp(0.0, 1.0) * 255.0).round() as u8;
                px[2] = ((luma + (b - luma) * sat + light).clamp(0.0, 1.0) * 255.0).round() as u8;
            });
        }
        LayerAdjustmentFilter::BoxBlur => {
            let w = tex.width;
            let h = tex.height;
            if w == 0 || h == 0 {
                return;
            }
            let src = tex.data.clone();
            tex.data.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
                let y0 = y.saturating_sub(1);
                let y1 = (y + 1).min(h - 1);
                for (x, out_px) in row.iter_mut().enumerate() {
                    let x0 = x.saturating_sub(1);
                    let x1 = (x + 1).min(w - 1);
                    let mut acc = [0u32; 4];
                    let mut n = 0u32;
                    for sy in y0..=y1 {
                        for sx in x0..=x1 {
                            let p = src[sy * w + sx];
                            acc[0] += p[0] as u32;
                            acc[1] += p[1] as u32;
                            acc[2] += p[2] as u32;
                            acc[3] += p[3] as u32;
                            n += 1;
                        }
                    }
                    if let Some(d) = n.checked_div(1) {
                        *out_px = [
                            (acc[0] / d) as u8,
                            (acc[1] / d) as u8,
                            (acc[2] / d) as u8,
                            (acc[3] / d) as u8,
                        ];
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invert_filter_when_applied_should_flip_rgb_channels() {
        let mut tex = PaintTexture::new(16, 16, [20, 100, 200, 255]);
        apply_adjustment_filter(&mut tex, LayerAdjustmentFilter::Invert, AdjustmentParams::default());
        assert_eq!(tex.get_pixel(4, 4), [235, 155, 55, 255]);
    }

    #[test]
    fn test_blur_filter_when_applied_should_soften_impulse_pixel() {
        let mut tex = PaintTexture::new(8, 8, [0, 0, 0, 255]);
        tex.set_pixel(4, 4, [255, 255, 255, 255]);
        apply_adjustment_filter(&mut tex, LayerAdjustmentFilter::BoxBlur, AdjustmentParams::default());
        assert!(tex.get_pixel(4, 4)[0] < 255);
        assert!(tex.get_pixel(3, 4)[0] > 0);
    }
}
