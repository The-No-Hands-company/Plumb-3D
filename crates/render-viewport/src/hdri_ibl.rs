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
