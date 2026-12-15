//! Equirectangular `.hdr`/`.exr` IBL environment loader for LookDev viewport parity.

use std::path::Path;

use crate::lookdev_udim::{LookDevEnvConfig, StudioHdriPreset};

/// Summary extracted from an equirectangular `.hdr`/`.exr` environment map.
#[derive(Debug, Clone)]
pub struct LoadedHdriSummary {
    pub label: String,
    pub zenith_rgb: [f32; 3],
    pub horizon_rgb: [f32; 3],
    pub floor_rgb: [f32; 3],
    pub peak_azimuth_deg: f32,
    pub recommended_intensity: f32,
}

/// Loads an equirectangular `.hdr`, `.exr`, or standard image and extracts IBL directional lighting.
pub fn load_equirectangular_hdri(path: &Path) -> Result<LoadedHdriSummary, String> {
    let img = image::open(path)
        .map_err(|err| format!("Failed to open HDRI {}: {err}", path.display()))?;
    let rgb = img.to_rgb32f();
    let w = rgb.width().max(1);
    let h = rgb.height().max(1);

    let mut zenith = [0.0_f64; 3];
    let mut horizon = [0.0_f64; 3];
    let mut floor = [0.0_f64; 3];
    let mut z_cnt = 0_u64;
    let mut h_cnt = 0_u64;
    let mut f_cnt = 0_u64;
    let mut peak_lum = 0.0_f32;
    let mut peak_x = 0_u32;

    let step_x = (w / 64).max(1);
    let step_y = (h / 32).max(1);
    for y in (0..h).step_by(step_y as usize) {
        let v = y as f32 / h as f32;
        for x in (0..w).step_by(step_x as usize) {
            let p = rgb.get_pixel(x, y).0;
            let lum = p[0] * 0.2126 + p[1] * 0.7152 + p[2] * 0.0722;
            if lum > peak_lum {
                peak_lum = lum;
                peak_x = x;
            }
            if v < 0.33 {
                zenith[0] += p[0] as f64;
                zenith[1] += p[1] as f64;
                zenith[2] += p[2] as f64;
                z_cnt += 1;
            } else if v < 0.67 {
                horizon[0] += p[0] as f64;
                horizon[1] += p[1] as f64;
                horizon[2] += p[2] as f64;
                h_cnt += 1;
            } else {
                floor[0] += p[0] as f64;
                floor[1] += p[1] as f64;
                floor[2] += p[2] as f64;
                f_cnt += 1;
            }
        }
    }

    let avg = |acc: [f64; 3], cnt: u64| -> [f32; 3] {
        let d = cnt.max(1) as f64;
        [(acc[0] / d) as f32, (acc[1] / d) as f32, (acc[2] / d) as f32]
    };
    let zenith_rgb = avg(zenith, z_cnt);
    let horizon_rgb = avg(horizon, h_cnt);
    let floor_rgb = avg(floor, f_cnt);
    let avg_lum = (horizon_rgb[0] + horizon_rgb[1] + horizon_rgb[2]) / 3.0;
    let label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("custom.hdr")
        .to_string();

    Ok(LoadedHdriSummary {
        label,
        zenith_rgb,
        horizon_rgb,
        floor_rgb,
        peak_azimuth_deg: (peak_x as f32 / w as f32) * 360.0,
        recommended_intensity: (avg_lum * 1.4).clamp(0.4, 2.5),
    })
}

/// Maps a [`LoadedHdriSummary`] into [`LookDevEnvConfig`].
#[must_use]
pub fn config_from_hdri(summary: &LoadedHdriSummary, current: LookDevEnvConfig) -> LookDevEnvConfig {
    let warmth = summary.horizon_rgb[0] - summary.horizon_rgb[2];
    let preset = if warmth > 0.2 {
        StudioHdriPreset::DungeonTorch
    } else if summary.zenith_rgb[2] > summary.zenith_rgb[0] * 1.15 {
        StudioHdriPreset::OutdoorSun
    } else {
        StudioHdriPreset::OvercastSky
    };
    LookDevEnvConfig {
        preset,
        rotation_deg: summary.peak_azimuth_deg,
        intensity: summary.recommended_intensity,
        bloom_strength: current.bloom_strength,
        use_custom_hdri_tex: true,
    }
}

/// Creates a compact 4x2 default `Rgba16Float` environment texture at startup.
#[must_use]
pub fn create_default_hdri_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (wgpu::Texture, wgpu::TextureView) {
    let w = 4_u32;
    let h = 2_u32;
    let mut bytes = Vec::with_capacity((w * h * 8) as usize);
    for y in 0..h {
        let rgb = if y == 0 { [0.45, 0.52, 0.64] } else { [0.14, 0.15, 0.18] };
        for _ in 0..w {
            for c in rgb {
                bytes.extend_from_slice(&f32_to_f16(c).to_le_bytes());
            }
            bytes.extend_from_slice(&f32_to_f16(1.0).to_le_bytes());
        }
    }
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Default LookDev HDRI"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(w * 8),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// Uploads an equirectangular `.hdr`/`.exr` file as a mipmapped `Rgba16Float` GPU texture.
pub fn upload_equirectangular_hdri_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    path: &Path,
) -> Result<(wgpu::Texture, wgpu::TextureView, LoadedHdriSummary), String> {
    let summary = load_equirectangular_hdri(path)?;
    let img = image::open(path)
        .map_err(|err| format!("Failed to open HDRI {}: {err}", path.display()))?;
    let base_w = img.width().clamp(8, 1024);
    let base_h = img.height().clamp(4, 512);
    let resized = img.resize_exact(base_w, base_h, image::imageops::FilterType::Triangle);
    let rgb = resized.to_rgb32f();

    let mips = 4_u32;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Equirectangular HDRI IBL"),
        size: wgpu::Extent3d {
            width: base_w,
            height: base_h,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    let mut cur_w = base_w as usize;
    let mut cur_h = base_h as usize;
    let mut cur_rgb: Vec<[f32; 3]> = rgb.pixels().map(|p| p.0).collect();

    for mip in 0..mips {
        let mut bytes = Vec::with_capacity(cur_w * cur_h * 8);
        for px in &cur_rgb {
            bytes.extend_from_slice(&f32_to_f16(px[0]).to_le_bytes());
            bytes.extend_from_slice(&f32_to_f16(px[1]).to_le_bytes());
            bytes.extend_from_slice(&f32_to_f16(px[2]).to_le_bytes());
            bytes.extend_from_slice(&f32_to_f16(1.0).to_le_bytes());
        }
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &tex,
                mip_level: mip,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some((cur_w * 8) as u32),
                rows_per_image: Some(cur_h as u32),
            },
            wgpu::Extent3d {
                width: cur_w as u32,
                height: cur_h as u32,
                depth_or_array_layers: 1,
            },
        );
        if mip + 1 < mips {
            let nw = (cur_w / 2).max(1);
            let nh = (cur_h / 2).max(1);
            let mut next = vec![[0.0_f32; 3]; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    let sx = (x * 2).min(cur_w - 1);
                    let sy = (y * 2).min(cur_h - 1);
                    let sx1 = (sx + 1).min(cur_w - 1);
                    let sy1 = (sy + 1).min(cur_h - 1);
                    let c0 = cur_rgb[sy * cur_w + sx];
                    let c1 = cur_rgb[sy * cur_w + sx1];
                    let c2 = cur_rgb[sy1 * cur_w + sx];
                    let c3 = cur_rgb[sy1 * cur_w + sx1];
                    next[y * nw + x] = [
                        (c0[0] + c1[0] + c2[0] + c3[0]) * 0.25,
                        (c0[1] + c1[1] + c2[1] + c3[1]) * 0.25,
                        (c0[2] + c1[2] + c2[2] + c3[2]) * 0.25,
                    ];
                }
            }
            cur_w = nw;
            cur_h = nh;
            cur_rgb = next;
        }
    }

    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    Ok((tex, view, summary))
}

fn f32_to_f16(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    let mant = (bits >> 13) & 0x03FF;
    if exp <= 0 {
        sign
    } else if exp >= 31 {
        sign | 0x7C00
    } else {
        sign | ((exp as u16) << 10) | (mant as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_from_hdri_should_preserve_bloom_and_set_rotation() {
        let summary = LoadedHdriSummary {
            label: "sunset.hdr".to_string(),
            zenith_rgb: [0.3, 0.4, 0.7],
            horizon_rgb: [0.9, 0.5, 0.2],
            floor_rgb: [0.1, 0.1, 0.1],
            peak_azimuth_deg: 215.0,
            recommended_intensity: 1.35,
        };
        let cfg = config_from_hdri(&summary, LookDevEnvConfig::default());
        assert_eq!(cfg.preset, StudioHdriPreset::DungeonTorch);
        assert!((cfg.rotation_deg - 215.0).abs() < 1e-3);
        assert!((cfg.intensity - 1.35).abs() < 1e-3);
    }
}
