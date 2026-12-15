//! Deterministic 2D procedural noise, Voronoi, color ramp, and RGBA blend helpers
//! for per-pixel [`graph_engine::ShaderNodeGraph`] evaluation.

use graph_engine::shader_nodes::{MixBlendType, VoronoiFeature};

fn hash2(ix: i32, iy: i32) -> f32 {
    let n = (ix.wrapping_mul(374_761_393))
        .wrapping_add(iy.wrapping_mul(668_265_263))
        .wrapping_add(1_442_695_041);
    let m = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((m ^ (m >> 16)) as u32 as f32) / u32::MAX as f32
}

fn value_noise_2d(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy);
    let b = hash2(ix + 1, iy);
    let c = hash2(ix, iy + 1);
    let d = hash2(ix + 1, iy + 1);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

/// Evaluates 2D FBM value noise with octave detail, roughness, and domain distortion.
#[must_use]
pub fn fbm_noise_2d(
    u: f32,
    v: f32,
    scale: f32,
    detail: f32,
    roughness: f32,
    distortion: f32,
) -> f32 {
    let sc = scale.max(0.1);
    let dx = (value_noise_2d(u * sc + 13.7, v * sc + 5.1) - 0.5) * distortion;
    let dy = (value_noise_2d(u * sc + 2.3, v * sc + 19.4) - 0.5) * distortion;
    let octaves = (detail.round() as usize).clamp(1, 6);
    let pers = roughness.clamp(0.1, 0.9);
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut freq = sc;
    let mut norm = 0.0;
    for _ in 0..octaves {
        sum += value_noise_2d((u + dx) * freq, (v + dy) * freq) * amp;
        norm += amp;
        amp *= pers;
        freq *= 2.0;
    }
    (sum / norm.max(1e-5)).clamp(0.0, 1.0)
}

/// Evaluates 2D cellular Voronoi (`F1`, `F2`, `SmoothF1`, `Distance`, or `Color`).
#[must_use]
pub fn voronoi_2d(u: f32, v: f32, scale: f32, feature: VoronoiFeature) -> [f32; 4] {
    let sc = scale.max(0.1);
    let px = u * sc;
    let py = v * sc;
    let ix = px.floor() as i32;
    let iy = py.floor() as i32;
    let mut f1 = 1e9_f32;
    let mut f2 = 1e9_f32;
    let mut cell_col = [0.5, 0.5, 0.5];

    for oy in -1..=1 {
        for ox in -1..=1 {
            let cx = ix + ox;
            let cy = iy + oy;
            let jx = cx as f32 + hash2(cx, cy);
            let jy = cy as f32 + hash2(cx + 97, cy + 53);
            let d = ((px - jx).powi(2) + (py - jy).powi(2)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
                cell_col = [
                    hash2(cx + 11, cy + 7),
                    hash2(cx + 31, cy + 17),
                    hash2(cx + 61, cy + 43),
                ];
            } else if d < f2 {
                f2 = d;
            }
        }
    }

    match feature {
        VoronoiFeature::Color => [cell_col[0], cell_col[1], cell_col[2], 1.0],
        VoronoiFeature::F2 => {
            let d = (f2 * 0.7).clamp(0.0, 1.0);
            [d, d, d, 1.0]
        }
        VoronoiFeature::SmoothF1 => {
            let d = (f1 * 0.7 + f2 * 0.25).clamp(0.0, 1.0);
            [d, d, d, 1.0]
        }
        VoronoiFeature::F1 | VoronoiFeature::Distance => {
            let d = f1.clamp(0.0, 1.0);
            [d, d, d, 1.0]
        }
    }
}

/// Samples a sorted RGBA [`ColorRamp`] stop list at scalar `t` in `[0, 1]`.
#[must_use]
pub fn sample_color_ramp(stops: &[(f32, [f32; 4])], t: f32) -> [f32; 4] {
    if stops.is_empty() {
        return [t, t, t, 1.0];
    }
    let mut sorted = stops.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tc = t.clamp(0.0, 1.0);
    if tc <= sorted[0].0 {
        return sorted[0].1;
    }
    for pair in sorted.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if tc <= t1 {
            let span = (t1 - t0).max(1e-5);
            let f = ((tc - t0) / span).clamp(0.0, 1.0);
            return [
                c0[0] + (c1[0] - c0[0]) * f,
                c0[1] + (c1[1] - c0[1]) * f,
                c0[2] + (c1[2] - c0[2]) * f,
                c0[3] + (c1[3] - c0[3]) * f,
            ];
        }
    }
    sorted.last().map_or([tc, tc, tc, 1.0], |s| s.1)
}

/// Blends two RGBA colors using `MixBlendType` and factor `fac`.
#[must_use]
pub fn blend_rgba(mode: MixBlendType, a: [f32; 4], b: [f32; 4], fac: f32) -> [f32; 4] {
    let mut out = [0.0; 4];
    for i in 0..3 {
        let mixed = match mode {
            MixBlendType::Add => (a[i] + b[i]).clamp(0.0, 1.0),
            MixBlendType::Subtract => (a[i] - b[i]).clamp(0.0, 1.0),
            MixBlendType::Multiply => a[i] * b[i],
            MixBlendType::Screen => 1.0 - (1.0 - a[i]) * (1.0 - b[i]),
            MixBlendType::Difference => (a[i] - b[i]).abs(),
            MixBlendType::Darken => a[i].min(b[i]),
            MixBlendType::Lighten => a[i].max(b[i]),
            MixBlendType::Overlay => {
                if a[i] < 0.5 {
                    2.0 * a[i] * b[i]
                } else {
                    1.0 - 2.0 * (1.0 - a[i]) * (1.0 - b[i])
                }
            }
            _ => b[i],
        };
        out[i] = a[i] + (mixed - a[i]) * fac;
    }
    out[3] = a[3] + (b[3] - a[3]) * fac;
    out
}
