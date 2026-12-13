//! Non-destructive per-layer adjustment filter stack evaluated during compositing.

use geo_kernel::PaintTexture;
use rayon::prelude::*;

/// Non-destructive filter node evaluated on top of a layer's base pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerFilterNode {
    pub enabled: bool,
    pub kind: LayerFilterKind,
}

/// Filter operation and editable parameters.
#[derive(Debug, Clone, PartialEq)]
pub enum LayerFilterKind {
    Invert,
    Levels {
        black: f32,
        white: f32,
        gamma: f32,
    },
    Hsl {
        sat_scale: f32,
        light_offset: f32,
    },
    SoftBlur,
    Sharpen {
        amount: f32,
    },
}

impl LayerFilterKind {
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Invert => "Invert",
            Self::Levels { .. } => "Levels",
            Self::Hsl { .. } => "HSL",
            Self::SoftBlur => "Soft Blur",
            Self::Sharpen { .. } => "Sharpen",
        }
    }

    #[must_use]
    pub fn default_levels() -> Self {
        Self::Levels {
            black: 0.05,
            white: 0.95,
            gamma: 1.0,
        }
    }

    #[must_use]
    pub fn default_hsl() -> Self {
        Self::Hsl {
            sat_scale: 1.15,
            light_offset: 0.0,
        }
    }

    #[must_use]
    pub fn default_sharpen() -> Self {
        Self::Sharpen { amount: 0.65 }
    }
}

/// Evaluates an ordered list of non-destructive filters over `base`, returning a filtered copy.
#[must_use]
pub fn evaluate_filter_stack(base: &PaintTexture, filters: &[LayerFilterNode]) -> PaintTexture {
    if filters.iter().all(|f| !f.enabled) {
        return base.clone();
    }
    let mut out = base.clone();
    for node in filters {
        if !node.enabled {
            continue;
        }
        apply_node_in_place(&mut out, &node.kind);
    }
    out
}

fn apply_node_in_place(tex: &mut PaintTexture, kind: &LayerFilterKind) {
    match *kind {
        LayerFilterKind::Invert => {
            tex.data.par_iter_mut().for_each(|px| {
                px[0] = 255 - px[0];
                px[1] = 255 - px[1];
                px[2] = 255 - px[2];
            });
        }
        LayerFilterKind::Levels {
            black,
            white,
            gamma,
        } => {
            let bp = black.clamp(0.0, 0.95);
            let wp = white.clamp(bp + 0.02, 1.0);
            let inv_span = 1.0 / (wp - bp);
            let inv_gamma = 1.0 / gamma.clamp(0.2, 4.0);
            tex.data.par_iter_mut().for_each(|px| {
                for c in px.iter_mut().take(3) {
                    let v = ((*c as f32 / 255.0 - bp) * inv_span).clamp(0.0, 1.0);
                    *c = (v.powf(inv_gamma) * 255.0).round() as u8;
                }
            });
        }
        LayerFilterKind::Hsl {
            sat_scale,
            light_offset,
        } => {
            let sat = sat_scale.clamp(0.0, 2.5);
            let light = light_offset.clamp(-0.5, 0.5);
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
        LayerFilterKind::SoftBlur => apply_box_blur(tex),
        LayerFilterKind::Sharpen { amount } => apply_sharpen(tex, amount),
    }
}

fn apply_box_blur(tex: &mut PaintTexture) {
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

fn apply_sharpen(tex: &mut PaintTexture, amount: f32) {
    let w = tex.width;
    let h = tex.height;
    if w < 3 || h < 3 {
        return;
    }
    let k = amount.clamp(0.0, 2.5);
    let src = tex.data.clone();
    tex.data.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for (x, out_px) in row.iter_mut().enumerate() {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            let c = src[y * w + x];
            let l = src[y * w + xm];
            let r = src[y * w + xp];
            let u = src[ym * w + x];
            let d = src[yp * w + x];
            for ch in 0..3 {
                let cv = c[ch] as f32;
                let avg = (l[ch] as f32 + r[ch] as f32 + u[ch] as f32 + d[ch] as f32) * 0.25;
                out_px[ch] = (cv + (cv - avg) * k).clamp(0.0, 255.0).round() as u8;
            }
            out_px[3] = c[3];
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_stack_when_disabled_should_preserve_base_pixels() {
        let base = PaintTexture::new(8, 8, [40, 80, 120, 255]);
        let filters = vec![LayerFilterNode {
            enabled: false,
            kind: LayerFilterKind::Invert,
        }];
        let out = evaluate_filter_stack(&base, &filters);
        assert_eq!(out.get_pixel(2, 2), [40, 80, 120, 255]);
    }

    #[test]
    fn test_filter_stack_when_invert_enabled_should_not_mutate_base() {
        let base = PaintTexture::new(8, 8, [40, 80, 120, 255]);
        let filters = vec![LayerFilterNode {
            enabled: true,
            kind: LayerFilterKind::Invert,
        }];
        let out = evaluate_filter_stack(&base, &filters);
        assert_eq!(out.get_pixel(2, 2), [215, 175, 135, 255]);
        assert_eq!(base.get_pixel(2, 2), [40, 80, 120, 255]);
    }
}
