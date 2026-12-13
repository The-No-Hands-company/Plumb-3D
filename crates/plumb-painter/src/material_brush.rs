//! True 4-channel PBR material brush presets stamping Albedo, Roughness, Metallic, and Height.

use geo_kernel::PaintBlendMode;

use crate::brush_alphas::{stamp_brush_2d_with_custom, BrushAlphaStamp, CustomAlphaImage};
use crate::layer_stack::PainterLayer;

/// Pre-calibrated 4-channel PBR material brush definition for prop painting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialBrushPreset {
    OakWood,
    AgedIron,
    BurnishedGold,
    WetMud,
    Moss,
    Rust,
    Stone,
    Plaster,
}

impl MaterialBrushPreset {
    pub const ALL: [Self; 8] = [
        Self::OakWood,
        Self::AgedIron,
        Self::BurnishedGold,
        Self::WetMud,
        Self::Moss,
        Self::Rust,
        Self::Stone,
        Self::Plaster,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OakWood => "Oak Wood",
            Self::AgedIron => "Aged Iron",
            Self::BurnishedGold => "Gold",
            Self::WetMud => "Wet Mud",
            Self::Moss => "Moss",
            Self::Rust => "Rust",
            Self::Stone => "Stone",
            Self::Plaster => "Plaster",
        }
    }

    /// Returns `(albedo_rgba, roughness_u8, metallic_u8, height_u8)`.
    #[must_use]
    pub const fn channels(self) -> ([u8; 4], u8, u8, u8) {
        match self {
            Self::OakWood => ([136, 92, 54, 255], 178, 0, 148),
            Self::AgedIron => ([74, 78, 84, 255], 102, 224, 152),
            Self::BurnishedGold => ([218, 174, 68, 255], 64, 248, 160),
            Self::WetMud => ([68, 52, 36, 255], 88, 0, 112),
            Self::Moss => ([72, 102, 46, 255], 228, 0, 168),
            Self::Rust => ([132, 62, 32, 255], 218, 42, 120),
            Self::Stone => ([138, 136, 130, 255], 208, 0, 158),
            Self::Plaster => ([212, 204, 188, 255], 224, 0, 142),
        }
    }
}

/// Stamps all four PBR channels simultaneously onto `layer` at UV `(u, v)`.
#[allow(clippy::too_many_arguments)]
pub fn stamp_material_dab_2d(
    layer: &mut PainterLayer,
    u: f32,
    v: f32,
    radius_uv: f32,
    strength: f32,
    albedo_rgba: [u8; 4],
    roughness_u8: u8,
    metallic_u8: u8,
    height_u8: u8,
    blend_mode: PaintBlendMode,
    stamp: BrushAlphaStamp,
    custom_alpha: Option<&CustomAlphaImage>,
) {
    stamp_brush_2d_with_custom(
        &mut layer.albedo,
        u,
        v,
        radius_uv,
        strength,
        albedo_rgba,
        blend_mode,
        stamp,
        custom_alpha,
    );
    stamp_brush_2d_with_custom(
        &mut layer.roughness,
        u,
        v,
        radius_uv,
        strength,
        [roughness_u8, roughness_u8, roughness_u8, 255],
        blend_mode,
        stamp,
        custom_alpha,
    );
    stamp_brush_2d_with_custom(
        &mut layer.metallic,
        u,
        v,
        radius_uv,
        strength,
        [metallic_u8, metallic_u8, metallic_u8, 255],
        blend_mode,
        stamp,
        custom_alpha,
    );
    stamp_brush_2d_with_custom(
        &mut layer.height,
        u,
        v,
        radius_uv,
        strength,
        [height_u8, height_u8, height_u8, 255],
        blend_mode,
        stamp,
        custom_alpha,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stamp_material_dab_when_gold_should_write_all_four_channels() {
        let mut layer = PainterLayer::new_transparent("GoldPaint", 64, 64);
        let (albedo, rough, metal, height) = MaterialBrushPreset::BurnishedGold.channels();
        stamp_material_dab_2d(
            &mut layer,
            0.5,
            0.5,
            0.15,
            1.0,
            albedo,
            rough,
            metal,
            height,
            PaintBlendMode::Mix,
            BrushAlphaStamp::HardRound,
            None,
        );
        assert!(layer.albedo.get_pixel(32, 32)[0] > 200);
        assert_eq!(layer.roughness.get_pixel(32, 32)[0], rough);
        assert_eq!(layer.metallic.get_pixel(32, 32)[0], metal);
        assert_eq!(layer.height.get_pixel(32, 32)[0], height);
    }
}
