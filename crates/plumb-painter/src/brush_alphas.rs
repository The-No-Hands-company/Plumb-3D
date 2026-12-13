//! Procedural brush alpha stamps for 2D UV and detail painting.

use geo_kernel::{PaintBlendMode, PaintTexture};

/// Brush tip alpha shape applied when stamping paint onto a 2D canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrushAlphaStamp {
    #[default]
    SoftRound,
    HardRound,
    WoodGrain,
    Scratches,
    Splatter,
    Pores,
    Cracks,
}

impl BrushAlphaStamp {
    pub const ALL: [Self; 7] = [
        Self::SoftRound,
        Self::HardRound,
        Self::WoodGrain,
        Self::Scratches,
        Self::Splatter,
        Self::Pores,
        Self::Cracks,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SoftRound => "Soft Round",
            Self::HardRound => "Hard Round",
            Self::WoodGrain => "Wood Grain",
            Self::Scratches => "Scratches",
            Self::Splatter => "Splatter",
            Self::Pores => "Pores",
            Self::Cracks => "Cracks",
        }
    }
}

/// Evaluates the normalized alpha `[0.0, 1.0]` at local stamp offset `(nx, ny)` in `[-1.0, 1.0]`.
#[must_use]
pub fn evaluate_alpha(stamp: BrushAlphaStamp, nx: f32, ny: f32) -> f32 {
    let dist_sq = nx * nx + ny * ny;
    if dist_sq >= 1.0 {
        return 0.0;
    }
    let dist = dist_sq.sqrt();
    let radial = (1.0 - dist).clamp(0.0, 1.0);
    let smooth_radial = radial * radial * (3.0 - 2.0 * radial);

    match stamp {
        BrushAlphaStamp::SoftRound => smooth_radial,
        BrushAlphaStamp::HardRound => {
            if dist < 0.88 {
                1.0
            } else {
                ((1.0 - dist) / 0.12).clamp(0.0, 1.0)
            }
        }
        BrushAlphaStamp::WoodGrain => {
            let rings = ((ny * 14.0 + (nx * 3.0).sin() * 1.4).sin() * 0.5 + 0.5).powf(0.9);
            smooth_radial * (0.25 + 0.75 * rings)
        }
        BrushAlphaStamp::Scratches => {
            let s1 = (1.0 - ((nx * 0.85 + ny * 0.52).abs() * 18.0)).clamp(0.0, 1.0);
            let s2 = (1.0 - ((nx * -0.4 + ny * 0.9 - 0.18).abs() * 20.0)).clamp(0.0, 1.0);
            smooth_radial * s1.max(s2)
        }
        BrushAlphaStamp::Splatter => {
            let n = stamp_hash((nx * 19.0).round() as i32, (ny * 19.0).round() as i32);
            if n > 0.56 {
                smooth_radial * ((n - 0.56) / 0.44).clamp(0.0, 1.0)
            } else {
                0.0
            }
        }
        BrushAlphaStamp::Pores => {
            let gx = (nx * 6.0).sin() * (ny * 6.0).sin();
            let dots = (gx - 0.45).max(0.0) / 0.55;
            smooth_radial * dots
        }
        BrushAlphaStamp::Cracks => {
            let c1 = (1.0 - ((nx * 2.0 - (ny * 5.0).sin() * 0.3).abs() * 14.0)).clamp(0.0, 1.0);
            let c2 = (1.0 - ((ny * 1.8 + (nx * 4.0).cos() * 0.25).abs() * 16.0)).clamp(0.0, 1.0);
            smooth_radial * c1.max(c2)
        }
    }
}

/// Stamps a single brush dab onto `tex` centered at normalized UV `(u, v)`.
pub fn stamp_brush_2d(
    tex: &mut PaintTexture,
    u: f32,
    v: f32,
    radius_uv: f32,
    strength: f32,
    color_rgba: [u8; 4],
    blend_mode: PaintBlendMode,
    stamp: BrushAlphaStamp,
) {
    let w = tex.width;
    let h = tex.height;
    if w == 0 || h == 0 {
        return;
    }
    let rx = (radius_uv * w as f32).max(1.0);
    let ry = (radius_uv * h as f32).max(1.0);
    let cx = u.clamp(0.0, 1.0) * (w as f32 - 1.0);
    let cy = v.clamp(0.0, 1.0) * (h as f32 - 1.0);

    let min_x = (cx - rx).floor().max(0.0) as usize;
    let max_x = (cx + rx).ceil().min(w as f32 - 1.0) as usize;
    let min_y = (cy - ry).floor().max(0.0) as usize;
    let max_y = (cy + ry).ceil().min(h as f32 - 1.0) as usize;

    for y in min_y..=max_y {
        let ny = (y as f32 - cy) / ry;
        for x in min_x..=max_x {
            let nx = (x as f32 - cx) / rx;
            let a = evaluate_alpha(stamp, nx, ny) * strength.clamp(0.0, 1.0);
            if a <= 0.002 {
                continue;
            }
            tex.blend_pixel(x, y, color_rgba, a, blend_mode);
        }
    }
}

fn stamp_hash(x: i32, y: i32) -> f32 {
    let n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    let n = n ^ (n >> 16);
    (n as u32) as f32 / (u32::MAX as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_alpha_when_outside_unit_circle_should_return_zero() {
        for stamp in BrushAlphaStamp::ALL {
            assert_eq!(evaluate_alpha(stamp, 1.1, 0.0), 0.0);
            assert!(evaluate_alpha(stamp, 0.0, 0.0) >= 0.0);
        }
    }

    #[test]
    fn test_stamp_brush_2d_when_applied_should_modify_center_pixel() {
        let mut tex = PaintTexture::new(64, 64, [10, 10, 10, 255]);
        stamp_brush_2d(
            &mut tex,
            0.5,
            0.5,
            0.12,
            1.0,
            [240, 100, 40, 255],
            PaintBlendMode::Mix,
            BrushAlphaStamp::HardRound,
        );
        assert!(tex.get_pixel(32, 32)[0] > 200);
        assert_eq!(tex.get_pixel(0, 0)[0], 10);
    }
}
