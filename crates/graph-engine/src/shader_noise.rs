//! Pure-math helpers for procedural shader node evaluation.
//!
//! All functions are deterministic and allocation-free; safe to call per-texel.

use crate::shader_nodes::{GradientType, MathOp, MixBlendType};

// ─── Hash & noise ─────────────────────────────────────────────────────────────

#[inline]
fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hash2d(x: f32, y: f32) -> f32 {
    let n = x * 127.1 + y * 311.7;
    let n = n.sin() * 43_758.547;
    n - n.floor()
}

fn smooth_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = x - ix;
    let fy = y - iy;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2d(ix, iy);
    let b = hash2d(ix + 1.0, iy);
    let c = hash2d(ix, iy + 1.0);
    let d = hash2d(ix + 1.0, iy + 1.0);
    lerp_f(lerp_f(a, b, ux), lerp_f(c, d, ux), uy)
}

/// Fractal Brownian Motion (layered value noise).
pub(crate) fn fbm(x: f32, y: f32, octaves: usize, roughness: f32) -> f32 {
    let (mut val, mut amp, mut freq, mut sum) = (0.0_f32, 1.0_f32, 1.0_f32, 0.0_f32);
    for _ in 0..octaves.min(8) {
        val += smooth_noise(x * freq, y * freq) * amp;
        sum += amp;
        amp *= roughness.clamp(0.0, 1.0);
        freq *= 2.0;
    }
    val / sum.max(1e-6)
}

/// F1 Voronoi distance (nearest-cell distance, clamped to [0, 1]).
pub(crate) fn voronoi_f1(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let mut min_d = f32::MAX;
    for cy in -1_i32..=1 {
        for cx in -1_i32..=1 {
            let (cx, cy) = (cx as f32, cy as f32);
            let px = ix + cx + hash2d(ix + cx, iy + cy);
            let py = iy + cy + hash2d(ix + cx + 7.1, iy + cy + 13.7);
            let d = (x - px).hypot(y - py);
            if d < min_d {
                min_d = d;
            }
        }
    }
    min_d.min(1.0)
}

/// Per-cell random colour for Voronoi colour mode.
pub(crate) fn voronoi_color(x: f32, y: f32) -> [f32; 4] {
    let (ix, iy) = (x.floor(), y.floor());
    let mut min_d = f32::MAX;
    let (mut cx_min, mut cy_min) = (0.0_f32, 0.0_f32);
    for cy in -1_i32..=1 {
        for cx in -1_i32..=1 {
            let (cx, cy) = (cx as f32, cy as f32);
            let px = ix + cx + hash2d(ix + cx, iy + cy);
            let py = iy + cy + hash2d(ix + cx + 7.1, iy + cy + 13.7);
            let d = (x - px).hypot(y - py);
            if d < min_d {
                min_d = d;
                cx_min = ix + cx;
                cy_min = iy + cy;
            }
        }
    }
    let r = hash2d(cx_min, cy_min);
    let g = hash2d(cx_min + 31.3, cy_min + 71.1);
    let b = hash2d(cx_min + 97.7, cy_min + 43.3);
    [r, g, b, 1.0]
}

/// Wave texture — sinusoidal bands with optional FBM distortion.
pub(crate) fn wave_bands(x: f32, y: f32, scale: f32, distortion: f32, detail: f32) -> f32 {
    let p = (x + y) * scale;
    let d = fbm(x * scale * 0.5, y * scale * 0.5, 2, 0.5) * distortion;
    let wave = ((p + d) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
    if detail > 0.0 {
        let n = fbm(x * scale, y * scale, 4, 0.5);
        wave * (1.0 - detail.clamp(0.0, 1.0)) + n * detail.clamp(0.0, 1.0)
    } else {
        wave
    }
}

/// Wave texture — concentric rings with optional FBM distortion.
pub(crate) fn wave_rings(x: f32, y: f32, scale: f32, distortion: f32) -> f32 {
    let (cx, cy) = (x - 0.5, y - 0.5);
    let r = cx.hypot(cy) * scale;
    let d = fbm(x * scale * 0.5, y * scale * 0.5, 2, 0.5) * distortion;
    ((r + d) * std::f32::consts::TAU).sin() * 0.5 + 0.5
}

/// Checker texture — returns 0.0 for even cells, 1.0 for odd cells.
pub(crate) fn checker2d(x: f32, y: f32, scale: f32) -> f32 {
    let ix = (x * scale).floor() as i32;
    let iy = (y * scale).floor() as i32;
    if (ix + iy) % 2 == 0 {
        0.0
    } else {
        1.0
    }
}

// ─── Gradient textures ────────────────────────────────────────────────────────

/// Dispatches to the correct gradient function for `gradient_type`.
pub(crate) fn eval_gradient(gradient_type: GradientType, uv: [f32; 2]) -> f32 {
    match gradient_type {
        GradientType::Linear => uv[0].clamp(0.0, 1.0),
        GradientType::Quadratic => {
            let t = uv[0].clamp(0.0, 1.0);
            t * t
        }
        GradientType::Easing => {
            let t = uv[0].clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        }
        GradientType::Diagonal => ((uv[0] + uv[1]) * 0.5).clamp(0.0, 1.0),
        GradientType::Spherical => {
            let (cx, cy) = (uv[0] - 0.5, uv[1] - 0.5);
            (1.0 - cx.hypot(cy) * 2.0).clamp(0.0, 1.0)
        }
        GradientType::Radial => {
            let (cx, cy) = (uv[0] - 0.5, uv[1] - 0.5);
            (cx.atan2(cy) / std::f32::consts::TAU + 0.5).clamp(0.0, 1.0)
        }
    }
}

// ─── Sky texture ──────────────────────────────────────────────────────────────

/// Simplified sky colour: zenith gradient modulated by sun elevation and turbidity.
pub(crate) fn sky_color(sun_dir: [f32; 3], view_y: f32, turbidity: f32) -> [f32; 4] {
    let sky_zenith = [0.18_f32, 0.47, 0.82];
    let horizon = [0.75_f32, 0.85, 0.95];
    let sun_col = [1.0_f32, 0.95, 0.80];
    let elev = sun_dir[1].clamp(-1.0, 1.0);
    let t = view_y.clamp(0.0, 1.0);
    let haze = (turbidity / 10.0).clamp(0.0, 1.0);
    let sun_tint = (elev.max(0.0) * (1.0 - haze) * 0.3).min(0.3);
    let sky: [f32; 3] = core::array::from_fn(|i| {
        lerp_f(lerp_f(horizon[i], sky_zenith[i], t), sun_col[i], sun_tint)
    });
    [sky[0], sky[1], sky[2], 1.0]
}

// ─── HSV ──────────────────────────────────────────────────────────────────────

pub(crate) fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = (rgb[0], rgb[1], rgb[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta < 1e-6 {
        0.0
    } else if max == r {
        (((g - b) / delta) % 6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let s = if max < 1e-6 { 0.0 } else { delta / max };
    [h.rem_euclid(1.0), s, max]
}

pub(crate) fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0], hsv[1], hsv[2]);
    if s < 1e-6 {
        return [v, v, v];
    }
    let hi = (h * 6.0).floor() as i32 % 6;
    let f = h * 6.0 - hi as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match hi {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

// ─── Math ops ─────────────────────────────────────────────────────────────────

#[inline]
fn safe_div(a: f32, b: f32) -> f32 {
    if b.abs() < 1e-10 {
        0.0
    } else {
        a / b
    }
}

/// Dispatches a scalar math operation.
pub(crate) fn apply_math_op(op: MathOp, a: f32, b: f32) -> f32 {
    match op {
        MathOp::Add => a + b,
        MathOp::Subtract => a - b,
        MathOp::Multiply => a * b,
        MathOp::Divide => safe_div(a, b),
        MathOp::Power => a.powf(b),
        MathOp::Log => {
            if a > 0.0 {
                a.log(b.max(1.000_1))
            } else {
                0.0
            }
        }
        MathOp::Sqrt => a.abs().sqrt(),
        MathOp::Abs => a.abs(),
        MathOp::Round => a.round(),
        MathOp::Floor => a.floor(),
        MathOp::Ceil => a.ceil(),
        MathOp::Fraction => a - a.floor(),
        MathOp::Modulo => {
            if b.abs() < 1e-10 {
                0.0
            } else {
                a.rem_euclid(b)
            }
        }
        MathOp::Minimum => a.min(b),
        MathOp::Maximum => a.max(b),
        MathOp::Sin => a.sin(),
        MathOp::Cos => a.cos(),
        MathOp::Tan => a.tan(),
        MathOp::Arcsin => a.clamp(-1.0, 1.0).asin(),
        MathOp::Arccos => a.clamp(-1.0, 1.0).acos(),
        MathOp::Arctan => a.atan(),
        MathOp::Arctan2 => a.atan2(b),
        MathOp::Sign => a.signum(),
        MathOp::Wrap => {
            let r = b - a;
            if r.abs() < 1e-10 {
                0.0
            } else {
                a - (a / r).floor() * r
            }
        }
    }
}

// ─── Mix RGB blend modes ──────────────────────────────────────────────────────

#[inline]
fn overlay(a: f32, b: f32) -> f32 {
    if a < 0.5 {
        2.0 * a * b
    } else {
        1.0 - 2.0 * (1.0 - a) * (1.0 - b)
    }
}

/// Blends two RGBA colours with the given `blend` mode and `factor`.
pub(crate) fn apply_mix_blend(blend: MixBlendType, a: [f32; 4], b: [f32; 4], f: f32) -> [f32; 4] {
    let rgb: [f32; 3] = match blend {
        MixBlendType::Mix => core::array::from_fn(|i| lerp_f(a[i], b[i], f)),
        MixBlendType::Add => core::array::from_fn(|i| lerp_f(a[i], a[i] + b[i], f)),
        MixBlendType::Subtract => core::array::from_fn(|i| lerp_f(a[i], a[i] - b[i], f)),
        MixBlendType::Multiply => core::array::from_fn(|i| lerp_f(a[i], a[i] * b[i], f)),
        MixBlendType::Screen => {
            core::array::from_fn(|i| lerp_f(a[i], 1.0 - (1.0 - a[i]) * (1.0 - b[i]), f))
        }
        MixBlendType::Divide => core::array::from_fn(|i| lerp_f(a[i], safe_div(a[i], b[i]), f)),
        MixBlendType::Difference => {
            core::array::from_fn(|i| lerp_f(a[i], (a[i] - b[i]).abs(), f))
        }
        MixBlendType::Darken => core::array::from_fn(|i| lerp_f(a[i], a[i].min(b[i]), f)),
        MixBlendType::Lighten => core::array::from_fn(|i| lerp_f(a[i], a[i].max(b[i]), f)),
        MixBlendType::Overlay => core::array::from_fn(|i| lerp_f(a[i], overlay(a[i], b[i]), f)),
        MixBlendType::Dodge => {
            core::array::from_fn(|i| lerp_f(a[i], safe_div(a[i], 1.0 - b[i]), f))
        }
        MixBlendType::Burn => {
            core::array::from_fn(|i| lerp_f(a[i], 1.0 - safe_div(1.0 - a[i], b[i]), f))
        }
        MixBlendType::HueBlend => {
            let hsva = rgb_to_hsv([a[0], a[1], a[2]]);
            let hsvb = rgb_to_hsv([b[0], b[1], b[2]]);
            hsv_to_rgb([lerp_f(hsva[0], hsvb[0], f), hsva[1], hsva[2]])
        }
        MixBlendType::SaturationBlend => {
            let hsva = rgb_to_hsv([a[0], a[1], a[2]]);
            let hsvb = rgb_to_hsv([b[0], b[1], b[2]]);
            hsv_to_rgb([hsva[0], lerp_f(hsva[1], hsvb[1], f), hsva[2]])
        }
        MixBlendType::ColorBlend => {
            let hsva = rgb_to_hsv([a[0], a[1], a[2]]);
            let hsvb = rgb_to_hsv([b[0], b[1], b[2]]);
            hsv_to_rgb([lerp_f(hsva[0], hsvb[0], f), lerp_f(hsva[1], hsvb[1], f), hsva[2]])
        }
        MixBlendType::ValueBlend => {
            let hsva = rgb_to_hsv([a[0], a[1], a[2]]);
            let hsvb = rgb_to_hsv([b[0], b[1], b[2]]);
            hsv_to_rgb([hsva[0], hsva[1], lerp_f(hsva[2], hsvb[2], f)])
        }
    };
    [
        rgb[0].clamp(0.0, 1.0),
        rgb[1].clamp(0.0, 1.0),
        rgb[2].clamp(0.0, 1.0),
        lerp_f(a[3], b[3], f),
    ]
}

// ─── RGB Curves ───────────────────────────────────────────────────────────────

/// Applies a piecewise-linear tone curve (control points sorted by x) to all RGB channels.
pub(crate) fn rgb_curves_apply(points: &[(f32, f32)], col: [f32; 4]) -> [f32; 4] {
    let apply = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        let Some(first) = points.first() else {
            return v;
        };
        if v <= first.0 {
            return first.1;
        }
        for w in points.windows(2) {
            let (t0, v0) = w[0];
            let (t1, v1) = w[1];
            if v <= t1 {
                let t = ((v - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
                return lerp_f(v0, v1, t);
            }
        }
        points[points.len() - 1].1
    };
    [apply(col[0]), apply(col[1]), apply(col[2]), col[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fbm_when_called_should_return_value_in_zero_one() {
        let v = fbm(0.5, 0.5, 4, 0.5);
        assert!(v >= 0.0 && v <= 1.0, "fbm out of range: {v}");
    }

    #[test]
    fn test_checker2d_when_even_cell_should_return_zero() {
        // Cell (0,0) → even → 0.0
        assert!((checker2d(0.1, 0.1, 1.0)).abs() < 1e-5);
        // Cell (1,0) → odd → 1.0
        assert!((checker2d(1.6, 0.1, 1.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_hsv_roundtrip_should_recover_original_rgb() {
        let orig = [0.3, 0.7, 0.9_f32];
        let hsv = rgb_to_hsv(orig);
        let back = hsv_to_rgb(hsv);
        for i in 0..3 {
            assert!((back[i] - orig[i]).abs() < 1e-5, "channel {i} mismatch");
        }
    }

    #[test]
    fn test_apply_math_op_when_divide_by_zero_should_return_zero() {
        assert!((apply_math_op(MathOp::Divide, 1.0, 0.0)).abs() < 1e-5);
    }
}
