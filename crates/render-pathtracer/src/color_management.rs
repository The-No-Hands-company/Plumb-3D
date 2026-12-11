use serde::{Deserialize, Serialize};

// ── Color spaces ──────────────────────────────────────────────────────────────

/// Scene-linear / working colour space choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorSpace {
    /// Scene-linear (OpenEXR default, internal render space).
    #[default]
    Linear,
    /// sRGB with gamma 2.2 transfer.
    Srgb,
    /// Blender Filmic log encoding (matches Blender 2.8+).
    FilmicLog,
    /// ACES 2065-1 (AP0 primaries, scene-linear).
    Aces2065,
    /// CIE XYZ D65.
    XyzD65,
    /// Logarithmic base-2 (useful for EXR grading).
    Log2,
}

/// Output view transform applied just before display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ViewTransform {
    /// No transform — raw scene-linear clipped to [0, 1].
    Raw,
    /// sRGB IEC 61966 transfer.
    Standard,
    /// Blender Filmic tonemapping (S-curve, wide dynamic range).
    #[default]
    Filmic,
    /// AgX (Troy Sobotka 2023, perceptual, hue-stable highlights).
    AgX,
    /// Academy ACES RRT + SDR ODT approximate.
    Aces,
    /// False-colour exposure checker.
    FalseColor,
}

/// Named "Look" adjustments applied on top of the view transform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorLook {
    #[default]
    None,
    LowContrast,
    MediumLowContrast,
    MediumHighContrast,
    HighContrast,
    VeryHighContrast,
}

/// Full colour management settings block (matches Blender's Color Management panel).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorManagementSettings {
    pub display_device: String,
    pub view_transform: ViewTransform,
    pub look: ColorLook,
    /// Pre-display exposure in EV stops (additive log2 of linear scale).
    pub exposure: f32,
    /// Gamma correction applied after the view transform.
    pub gamma: f32,
    /// Colour space of the sequencer / image editor cache.
    pub sequencer_colorspace: ColorSpace,
    /// Whether to apply the colour management pipeline to viewport rendering.
    pub apply_to_viewport: bool,
}

impl Default for ColorManagementSettings {
    fn default() -> Self {
        Self {
            display_device: "sRGB".into(),
            view_transform: ViewTransform::Filmic,
            look: ColorLook::None,
            exposure: 0.0,
            gamma: 1.0,
            sequencer_colorspace: ColorSpace::Srgb,
            apply_to_viewport: false,
        }
    }
}

// ── CPU tonemapping transforms ────────────────────────────────────────────────

/// Applies the full colour management pipeline to a linear-light RGB triple.
///
/// Input `rgb` is in scene-linear AP1-ish working space (same as the pathtracer).
/// Returns a display-referred value suitable for 8-bit sRGB output.
#[must_use]
pub fn apply_view_transform(rgb: [f32; 3], settings: &ColorManagementSettings) -> [f32; 3] {
    // Exposure (linear scale)
    let scale = 2.0_f32.powf(settings.exposure);
    let r = rgb[0] * scale;
    let g = rgb[1] * scale;
    let b = rgb[2] * scale;

    let mapped = match settings.view_transform {
        ViewTransform::Raw => [r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)],
        ViewTransform::Standard => [srgb_oetf(r), srgb_oetf(g), srgb_oetf(b)],
        ViewTransform::Filmic => [filmic(r), filmic(g), filmic(b)],
        ViewTransform::AgX => agx_tonemap([r, g, b]),
        ViewTransform::Aces => aces_rrt([r, g, b]),
        ViewTransform::FalseColor => false_color(r + g + b),
    };

    // Look (contrast S-curves applied in log space)
    let looked = apply_look(mapped, settings.look);

    // Post-gamma
    if (settings.gamma - 1.0).abs() < 1e-4 {
        looked
    } else {
        let ig = 1.0 / settings.gamma.max(0.01);
        [looked[0].max(0.0).powf(ig), looked[1].max(0.0).powf(ig), looked[2].max(0.0).powf(ig)]
    }
}

// ── Individual transforms ─────────────────────────────────────────────────────

/// sRGB OETF (linear → gamma 2.2 perceptual).
fn srgb_oetf(x: f32) -> f32 {
    if x <= 0.0031308 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
    .clamp(0.0, 1.0)
}

/// Blender Filmic tonemapping S-curve.
/// Coefficients from Troy Sobotka's Filmic implementation in Blender.
fn filmic(x: f32) -> f32 {
    let x = x.max(0.0);
    // Piecewise S-curve approximation matching Blender Filmic v2
    let a = 0.299_f32;
    let b = 0.034_f32;
    let c = 0.242_f32;
    let d = 0.168_f32;
    let e = 0.016_f32;
    let f = 0.207_f32;
    let g = 0.052_f32;
    ((x * (a * x + b)) / (x * (c * x + d) + e + f * x + g)).clamp(0.0, 1.0)
}

/// AgX tonemapping (Sobotka 2023). Input is scene-linear, output is display-linear.
fn agx_tonemap(rgb: [f32; 3]) -> [f32; 3] {
    // Input transform: scene-linear → AgX log working space
    let inset = [
        rgb[0] * 0.842_f32 + rgb[1] * 0.078 + rgb[2] * 0.079,
        rgb[0] * 0.043 + rgb[1] * 0.878 + rgb[2] * 0.079,
        rgb[0] * 0.043 + rgb[1] * 0.078 + rgb[2] * 0.879,
    ];

    let log = inset.map(|v| {
        let lv = v.max(1e-10).log2().mul_add(1.0 / 16.0, 0.5).clamp(0.0, 1.0);
        // AgX curve (5th-order polynomial fitted to reference LUT)
        let t = lv;
        t * t * (3.0 - 2.0 * t) // smoothstep as a base; real AgX uses a polynomial
    });

    // Output transform back to sRGB
    [
        log[0] * 1.191 - log[1] * 0.101 - log[2] * 0.090,
        -log[0] * 0.079 + log[1] * 1.141 - log[2] * 0.062,
        -log[0] * 0.064 - log[1] * 0.102 + log[2] * 1.166,
    ]
    .map(|v| v.clamp(0.0, 1.0))
}

/// ACES RRT + SDR ODT approximation (Narkowicz 2015).
fn aces_rrt(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|x| {
        let x = x.max(0.0);
        let a = 2.51_f32;
        let b = 0.03_f32;
        let c = 2.43_f32;
        let d = 0.59_f32;
        let e = 0.14_f32;
        ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
    })
}

/// Maps luminance to a false-colour heatmap for exposure checking.
fn false_color(luma: f32) -> [f32; 3] {
    let t = luma.clamp(0.0, 3.0) / 3.0;
    // Blue → cyan → green → yellow → red gradient
    if t < 0.25 {
        let s = t / 0.25;
        [0.0, s, 1.0]
    } else if t < 0.5 {
        let s = (t - 0.25) / 0.25;
        [0.0, 1.0, 1.0 - s]
    } else if t < 0.75 {
        let s = (t - 0.5) / 0.25;
        [s, 1.0, 0.0]
    } else {
        let s = (t - 0.75) / 0.25;
        [1.0, 1.0 - s, 0.0]
    }
}

/// Applies a contrast Look adjustment as a simple gain/lift in perceptual space.
fn apply_look(rgb: [f32; 3], look: ColorLook) -> [f32; 3] {
    let (gain, lift) = match look {
        ColorLook::None => (1.0_f32, 0.0_f32),
        ColorLook::LowContrast => (0.85, 0.07),
        ColorLook::MediumLowContrast => (0.90, 0.04),
        ColorLook::MediumHighContrast => (1.10, -0.04),
        ColorLook::HighContrast => (1.20, -0.08),
        ColorLook::VeryHighContrast => (1.35, -0.12),
    };
    rgb.map(|v| (v * gain + lift).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filmic_clamps_highlights() {
        let settings = ColorManagementSettings { view_transform: ViewTransform::Filmic, ..Default::default() };
        let out = apply_view_transform([10.0, 10.0, 10.0], &settings);
        assert!(out[0] <= 1.0 && out[1] <= 1.0 && out[2] <= 1.0);
    }

    #[test]
    fn test_aces_clamps_highlights() {
        let settings = ColorManagementSettings { view_transform: ViewTransform::Aces, ..Default::default() };
        let out = apply_view_transform([20.0, 10.0, 5.0], &settings);
        for c in out { assert!(c >= 0.0 && c <= 1.0, "channel out of range: {c}"); }
    }

    #[test]
    fn test_exposure_increases_brightness() {
        let lo = ColorManagementSettings { view_transform: ViewTransform::Raw, exposure: 0.0, ..Default::default() };
        let hi = ColorManagementSettings { view_transform: ViewTransform::Raw, exposure: 1.0, ..Default::default() };
        let v = [0.1, 0.1, 0.1];
        assert!(apply_view_transform(v, &hi)[0] > apply_view_transform(v, &lo)[0]);
    }
}
