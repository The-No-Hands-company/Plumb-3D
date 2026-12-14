//! Image-based Stencil / Decal projection onto paint layer channels or masks.

use std::path::Path;

use geo_kernel::{PaintBlendMode, PaintTexture};

/// Loaded decal/stencil image with transform and opacity controls.
#[derive(Debug, Clone)]
pub struct StencilDecal {
    pub label: String,
    pub image: PaintTexture,
    pub offset_u: f32,
    pub offset_v: f32,
    pub scale: f32,
    pub rotation_rad: f32,
    pub opacity: f32,
}

/// Loads any supported image (`PNG`, `JPG`, `WebP`, `TGA`, `BMP`, `EXR`, `HDR`) as a decal stencil.
pub fn load_stencil_image(path: &Path) -> Result<StencilDecal, String> {
    let img = image::open(path)
        .map_err(|err| format!("Failed to open stencil {}: {err}", path.display()))?;
    let rgba = img.to_rgba8();
    let w = rgba.width() as usize;
    let h = rgba.height() as usize;
    let mut data = Vec::with_capacity(w * h);
    for px in rgba.pixels() {
        data.push(px.0);
    }
    let label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("decal")
        .to_string();
    Ok(StencilDecal {
        label,
        image: PaintTexture {
            width: w,
            height: h,
            data,
        },
        offset_u: 0.5,
        offset_v: 0.5,
        scale: 0.5,
        rotation_rad: 0.0,
        opacity: 1.0,
    })
}

/// Stamps `stencil` onto `target` centered at `(offset_u, offset_v)` using `scale` and `opacity`.
pub fn project_stencil_onto_texture(
    target: &mut PaintTexture,
    stencil: &StencilDecal,
    blend_mode: PaintBlendMode,
) {
    let tw = target.width;
    let th = target.height;
    let sw = stencil.image.width;
    let sh = stencil.image.height;
    if tw == 0 || th == 0 || sw == 0 || sh == 0 {
        return;
    }
    let half = (stencil.scale.clamp(0.05, 2.0)) * 0.5;
    let min_x = ((stencil.offset_u - half).clamp(0.0, 1.0) * (tw - 1) as f32).floor() as usize;
    let max_x = ((stencil.offset_u + half).clamp(0.0, 1.0) * (tw - 1) as f32).ceil() as usize;
    let min_y = ((stencil.offset_v - half).clamp(0.0, 1.0) * (th - 1) as f32).floor() as usize;
    let max_y = ((stencil.offset_v + half).clamp(0.0, 1.0) * (th - 1) as f32).ceil() as usize;
    let span = (half * 2.0).max(1e-4);
    let (sin_r, cos_r) = stencil.rotation_rad.sin_cos();

    for y in min_y..=max_y {
        let v = y as f32 / (th - 1).max(1) as f32;
        let dv = (v - stencil.offset_v) / span;
        for x in min_x..=max_x {
            let u = x as f32 / (tw - 1).max(1) as f32;
            let du = (u - stencil.offset_u) / span;
            let ru = du * cos_r - dv * sin_r + 0.5;
            let rv = du * sin_r + dv * cos_r + 0.5;
            if !(0.0..=1.0).contains(&ru) || !(0.0..=1.0).contains(&rv) {
                continue;
            }
            let sx = ((ru * (sw - 1) as f32).round() as usize).min(sw - 1);
            let sy = ((rv * (sh - 1) as f32).round() as usize).min(sh - 1);
            let src = stencil.image.get_pixel(sx, sy);
            if src[3] == 0 {
                continue;
            }
            target.blend_pixel(x, y, src, stencil.opacity, blend_mode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_stencil_when_centered_should_stamp_center_and_leave_corners() {
        let mut target = PaintTexture::new(64, 64, [20, 20, 20, 255]);
        let stencil = StencilDecal {
            label: "Rune".to_string(),
            image: PaintTexture::new(8, 8, [240, 180, 60, 255]),
            offset_u: 0.5,
            offset_v: 0.5,
            scale: 0.25,
            rotation_rad: 0.0,
            opacity: 1.0,
        };
        project_stencil_onto_texture(&mut target, &stencil, PaintBlendMode::Mix);
        assert!(target.get_pixel(32, 32)[0] > 200);
        assert_eq!(target.get_pixel(0, 0)[0], 20);
    }
}
