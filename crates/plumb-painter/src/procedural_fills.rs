//! Deterministic procedural PBR fill presets tailored for fantasy RPG props.

use crate::layer_stack::PainterLayer;

/// Deterministic procedural fill presets tailored for fantasy RPG props.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProceduralFillPreset {
    OakWoodGrain,
    DarkBark,
    AgedIron,
    EdgeWear,
    CreviceDirt,
    MossAndRust,
}

impl ProceduralFillPreset {
    pub const ALL: [Self; 6] = [
        Self::OakWoodGrain,
        Self::DarkBark,
        Self::AgedIron,
        Self::EdgeWear,
        Self::CreviceDirt,
        Self::MossAndRust,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OakWoodGrain => "Oak Wood Grain",
            Self::DarkBark => "Dark Bark",
            Self::AgedIron => "Aged Iron",
            Self::EdgeWear => "Edge Wear",
            Self::CreviceDirt => "Crevice Dirt",
            Self::MossAndRust => "Moss & Rust",
        }
    }
}


/// Populates all four channels of `layer` using a deterministic procedural prop preset.
pub fn apply_procedural_fill(layer: &mut PainterLayer, preset: ProceduralFillPreset) {
    let w = layer.albedo.width;
    let h = layer.albedo.height;
    if w == 0 || h == 0 {
        return;
    }
    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;
    for y in 0..h {
        let v = y as f32 * inv_h;
        for x in 0..w {
            let u = x as f32 * inv_w;
            let idx = y * w + x;
            let (a, r, m, ht) = sample_procedural_preset(preset, u, v);
            layer.albedo.data[idx] = a;
            layer.roughness.data[idx] = r;
            layer.metallic.data[idx] = m;
            layer.height.data[idx] = ht;
        }
    }
}

fn hash2(x: i32, y: i32) -> f32 {
    let n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    let n = n ^ (n >> 16);
    (n as u32) as f32 / (u32::MAX as f32)
}

fn value_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let n00 = hash2(ix, iy);
    let n10 = hash2(ix + 1, iy);
    let n01 = hash2(ix, iy + 1);
    let n11 = hash2(ix + 1, iy + 1);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

fn fbm(x: f32, y: f32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    for _ in 0..4 {
        sum += amp * value_noise(x * freq, y * freq);
        freq *= 2.03;
        amp *= 0.5;
    }
    sum
}

fn to_gray_rgba(v: f32, a: u8) -> [u8; 4] {
    let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [b, b, b, a]
}

fn lerp_rgb(c0: [f32; 3], c1: [f32; 3], t: f32, a: u8) -> [u8; 4] {
    let k = t.clamp(0.0, 1.0);
    [
        ((c0[0] + (c1[0] - c0[0]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((c0[1] + (c1[1] - c0[1]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((c0[2] + (c1[2] - c0[2]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        a,
    ]
}

pub(crate) fn sample_procedural_preset(
    preset: ProceduralFillPreset,
    u: f32,
    v: f32,
) -> ([u8; 4], [u8; 4], [u8; 4], [u8; 4]) {
    match preset {
        ProceduralFillPreset::OakWoodGrain => {
            let warp = fbm(u * 4.0, v * 12.0);
            let rings = ((v * 22.0 + warp * 5.0).sin() * 0.5 + 0.5).powf(0.8);
            let fibers = value_noise(u * 90.0, v * 12.0);
            let t = (rings * 0.72 + fibers * 0.28).clamp(0.0, 1.0);
            (
                lerp_rgb([0.33, 0.21, 0.12], [0.64, 0.45, 0.28], t, 255),
                to_gray_rgba(0.55 + (1.0 - t) * 0.30, 255),
                to_gray_rgba(0.0, 255),
                to_gray_rgba(0.35 + t * 0.35, 255),
            )
        }
        ProceduralFillPreset::DarkBark => {
            let ridge = fbm(u * 24.0, v * 6.0);
            let cracks = (ridge - 0.35).clamp(0.0, 1.0) / 0.65;
            (
                lerp_rgb([0.14, 0.10, 0.08], [0.36, 0.27, 0.20], cracks, 255),
                to_gray_rgba(0.82 + (1.0 - cracks) * 0.14, 255),
                to_gray_rgba(0.0, 255),
                to_gray_rgba(cracks, 255),
            )
        }
        ProceduralFillPreset::AgedIron => {
            let n = fbm(u * 14.0, v * 14.0);
            let patina = (n - 0.52).max(0.0) * 1.6;
            (
                lerp_rgb([0.24, 0.25, 0.27], [0.46, 0.31, 0.22], patina, 255),
                to_gray_rgba(0.36 + patina * 0.48, 255),
                to_gray_rgba((0.92 - patina * 0.65).max(0.1), 255),
                to_gray_rgba(0.45 + n * 0.2, 255),
            )
        }
        ProceduralFillPreset::EdgeWear => {
            let edge_u = u.min(1.0 - u) * 2.0;
            let edge_v = v.min(1.0 - v) * 2.0;
            let edge = 1.0 - (edge_u.min(edge_v) / 0.18).clamp(0.0, 1.0);
            let chip = fbm(u * 32.0, v * 32.0);
            let mask = (edge * 1.25 - (1.0 - chip) * 0.55).clamp(0.0, 1.0);
            let alpha = (mask * 230.0).round() as u8;
            (
                [215, 204, 185, alpha],
                to_gray_rgba(0.38, alpha),
                to_gray_rgba(0.25, alpha),
                to_gray_rgba(0.62, alpha),
            )
        }
        ProceduralFillPreset::CreviceDirt => {
            let edge_u = u.min(1.0 - u) * 2.0;
            let edge_v = v.min(1.0 - v) * 2.0;
            let border = 1.0 - (edge_u.min(edge_v) / 0.28).clamp(0.0, 1.0);
            let grime = fbm(u * 18.0, v * 18.0);
            let mask = (border * 0.8 + grime * 0.45 - 0.30).clamp(0.0, 1.0);
            let alpha = (mask * 215.0).round() as u8;
            (
                [52, 42, 32, alpha],
                to_gray_rgba(0.92, alpha),
                to_gray_rgba(0.0, alpha),
                to_gray_rgba(0.42, alpha),
            )
        }
        ProceduralFillPreset::MossAndRust => {
            let blotch = fbm(u * 10.0, v * 10.0);
            let mask = ((blotch - 0.42) * 2.6).clamp(0.0, 1.0);
            let alpha = (mask * 225.0).round() as u8;
            let color = if v > 0.5 {
                lerp_rgb([0.22, 0.30, 0.14], [0.38, 0.48, 0.20], blotch, alpha)
            } else {
                lerp_rgb([0.38, 0.18, 0.09], [0.58, 0.28, 0.12], blotch, alpha)
            };
            (
                color,
                to_gray_rgba(0.88, alpha),
                to_gray_rgba(0.0, alpha),
                to_gray_rgba(0.55 + mask * 0.25, alpha),
            )
        }
    }
}

