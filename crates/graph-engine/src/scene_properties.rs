use serde::{Deserialize, Serialize};

// ── Output file format ────────────────────────────────────────────────────────

/// Still-image and movie output container/codec choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OutputFormat {
    #[default]
    Png,
    Jpeg,
    OpenExr,
    OpenExrMultiLayer,
    Tiff,
    Bmp,
    WebP,
    Hdr,
    // Video containers
    Mp4H264,
    MkvH265,
    WebMVp9,
    AvifSequence,
}

impl OutputFormat {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::OpenExr => "OpenEXR",
            Self::OpenExrMultiLayer => "OpenEXR MultiLayer",
            Self::Tiff => "TIFF",
            Self::Bmp => "BMP",
            Self::WebP => "WebP",
            Self::Hdr => "Radiance HDR",
            Self::Mp4H264 => "MP4 (H.264)",
            Self::MkvH265 => "MKV (H.265)",
            Self::WebMVp9 => "WebM (VP9)",
            Self::AvifSequence => "AVIF Sequence",
        }
    }

    #[must_use]
    pub fn default_extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::OpenExr | Self::OpenExrMultiLayer => "exr",
            Self::Tiff => "tif",
            Self::Bmp => "bmp",
            Self::WebP => "webp",
            Self::Hdr => "hdr",
            Self::Mp4H264 => "mp4",
            Self::MkvH265 => "mkv",
            Self::WebMVp9 => "webm",
            Self::AvifSequence => "avif",
        }
    }

    #[must_use]
    pub fn is_video(self) -> bool {
        matches!(self, Self::Mp4H264 | Self::MkvH265 | Self::WebMVp9 | Self::AvifSequence)
    }
}

/// Colour depth for still-image formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorDepth {
    #[default]
    Bits8,
    Bits16,
    Bits32Float,
}

// ── Output properties ─────────────────────────────────────────────────────────

/// Scene-level output configuration (Output Properties panel).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputProperties {
    /// Directory path for rendered frames / final video.
    pub output_path: String,
    pub format: OutputFormat,
    pub color_depth: ColorDepth,
    /// JPEG/WebP compression quality [0, 100].
    pub quality: u8,
    /// Include alpha channel in supported formats.
    pub save_alpha: bool,
    /// Render width in pixels.
    pub resolution_x: u32,
    /// Render height in pixels.
    pub resolution_y: u32,
    /// Percentage scale applied to resolution (1–200).
    pub resolution_percent: u32,
    /// Output aspect ratio X.
    pub pixel_aspect_x: f32,
    /// Output aspect ratio Y.
    pub pixel_aspect_y: f32,
    /// Border render: crop to this sub-region [x_min, y_min, x_max, y_max] in [0, 1].
    pub crop_region: Option<[f32; 4]>,
    /// Enable stereoscopic (side-by-side) output.
    pub stereo3d: bool,
}

impl Default for OutputProperties {
    fn default() -> Self {
        Self {
            output_path: "//render/".into(),
            format: OutputFormat::Png,
            color_depth: ColorDepth::Bits8,
            quality: 90,
            save_alpha: false,
            resolution_x: 1920,
            resolution_y: 1080,
            resolution_percent: 100,
            pixel_aspect_x: 1.0,
            pixel_aspect_y: 1.0,
            crop_region: None,
            stereo3d: false,
        }
    }
}

impl OutputProperties {
    #[must_use]
    pub fn effective_resolution(&self) -> (u32, u32) {
        let s = self.resolution_percent as f32 / 100.0;
        (
            ((self.resolution_x as f32 * s).round() as u32).max(1),
            ((self.resolution_y as f32 * s).round() as u32).max(1),
        )
    }
}

// ── Scene properties ──────────────────────────────────────────────────────────

/// Scene-level animation and physics configuration (Scene Properties panel).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneProperties {
    // ── Frame range ─────────────────────────────────────────────────────────
    pub frame_start: i32,
    pub frame_end: i32,
    pub frame_step: u32,
    /// Frames per second (numerator).
    pub fps: u32,
    /// FPS denominator (1 for integer FPS; 1001 for NTSC drop-frame, etc.).
    pub fps_base: u32,
    // ── Audio ────────────────────────────────────────────────────────────────
    pub audio_volume: f32,
    pub audio_muted: bool,
    // ── Units ────────────────────────────────────────────────────────────────
    pub unit_system: UnitSystem,
    pub length_unit: LengthUnit,
    pub mass_unit: MassUnit,
    pub time_unit: TimeUnit,
    // ── Gravity ──────────────────────────────────────────────────────────────
    pub gravity: [f32; 3],
    pub gravity_enabled: bool,
    // ── Background ───────────────────────────────────────────────────────────
    pub background_color: [f32; 4],
}

impl Default for SceneProperties {
    fn default() -> Self {
        Self {
            frame_start: 1,
            frame_end: 250,
            frame_step: 1,
            fps: 24,
            fps_base: 1,
            audio_volume: 1.0,
            audio_muted: false,
            unit_system: UnitSystem::Metric,
            length_unit: LengthUnit::Meters,
            mass_unit: MassUnit::Kilograms,
            time_unit: TimeUnit::Seconds,
            gravity: [0.0, 0.0, -9.81],
            gravity_enabled: true,
            background_color: [0.05, 0.05, 0.05, 1.0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UnitSystem { #[default] Metric, Imperial, None }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LengthUnit {
    Kilometers, #[default] Meters, Centimeters, Millimeters, Micrometers,
    Miles, Feet, Inches, Thou,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MassUnit { #[default] Kilograms, Grams, Milligrams, Tonnes, Pounds, Ounces }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TimeUnit { #[default] Seconds, Milliseconds, Minutes, Hours }

impl LengthUnit {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Kilometers => "km", Self::Meters => "m", Self::Centimeters => "cm",
            Self::Millimeters => "mm", Self::Micrometers => "µm",
            Self::Miles => "mi", Self::Feet => "ft", Self::Inches => "in", Self::Thou => "thou",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effective_resolution_percent() {
        let mut p = OutputProperties::default();
        p.resolution_percent = 50;
        let (w, h) = p.effective_resolution();
        assert_eq!(w, 960);
        assert_eq!(h, 540);
    }

    #[test]
    fn test_output_format_is_video() {
        assert!(OutputFormat::Mp4H264.is_video());
        assert!(!OutputFormat::Png.is_video());
    }
}
