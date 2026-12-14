//! Procedural Shader-Graph-style fill patterns and Emissive map generation.

use geo_kernel::PaintTexture;
use rayon::prelude::*;

/// Procedural pattern generators inspired by `graph-engine`'s material nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderPatternKind {
    MagmaEmissive,
    ArcaneRunes,
    DungeonBrick,
    MarbleVeins,
}

impl ShaderPatternKind {
    pub const ALL: [Self; 4] = [
        Self::MagmaEmissive,
        Self::ArcaneRunes,
        Self::DungeonBrick,
        Self::MarbleVeins,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MagmaEmissive => "Magma Glow",
            Self::ArcaneRunes => "Arcane Runes",
            Self::DungeonBrick => "Dungeon Brick",
            Self::MarbleVeins => "Marble Veins",
        }
    }
}

/// Live non-destructive parameters for procedural Shader-Graph fills.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShaderFillParams {
    pub scale: f32,
    pub contrast: f32,
    pub emissive_boost: f32,
}

impl Default for ShaderFillParams {
    fn default() -> Self {
        Self {
            scale: 1.0,
            contrast: 1.0,
            emissive_boost: 1.0,
        }
    }
}

/// Evaluates a procedural shader pattern into `(albedo, emissive)` textures with live parameters.
#[must_use]
pub fn evaluate_shader_fill_with_params(
    kind: ShaderPatternKind,
    width: usize,
    height: usize,
    params: ShaderFillParams,
) -> (PaintTexture, PaintTexture) {
    let mut albedo = PaintTexture::new(width, height, [40, 40, 44, 255]);
    let mut emissive = PaintTexture::new(width, height, [0, 0, 0, 255]);
    let sc = params.scale.clamp(0.25, 4.0);
    let ct = params.contrast.clamp(0.4, 2.5);
    let eb = params.emissive_boost.clamp(0.0, 2.5);

    albedo
        .data
        .par_iter_mut()
        .zip(emissive.data.par_iter_mut())
        .enumerate()
        .for_each(|(idx, (a_px, e_px))| {
            let x = idx % width;
            let y = idx / width;
            let u = (x as f32 / width as f32) * sc;
            let v = (y as f32 / height as f32) * sc;
            let (col, emi) = match kind {
                ShaderPatternKind::MagmaEmissive => {
                    let wave = ((u * 26.0).sin() * (v * 22.0).cos()).abs();
                    let crack = ((1.0 - wave * 2.2) * ct).clamp(0.0, 1.0);
                    let r = (34.0 + crack * 221.0) as u8;
                    let g = (28.0 + crack * crack * 140.0) as u8;
                    let b = (30.0 + crack * crack * crack * 40.0) as u8;
                    (
                        [r, g, b, 255],
                        [
                            (crack * 255.0 * eb).clamp(0.0, 255.0) as u8,
                            (crack * crack * 110.0 * eb).clamp(0.0, 255.0) as u8,
                            0,
                            255,
                        ],
                    )
                }
                ShaderPatternKind::ArcaneRunes => {
                    let cx = (u * 4.0).fract() - 0.5;
                    let cy = (v * 4.0).fract() - 0.5;
                    let d = (cx * cx + cy * cy).sqrt();
                    let ring = (1.0 - ((d - 0.30).abs() * 24.0)).clamp(0.0, 1.0);
                    let cross = (1.0 - (cx.abs().min(cy.abs()) * 32.0)).clamp(0.0, 1.0)
                        * if d < 0.24 { 1.0 } else { 0.0 };
                    let glow = (ring.max(cross) * ct).clamp(0.0, 1.0);
                    (
                        [
                            (38.0 + glow * 85.0) as u8,
                            (44.0 + glow * 175.0) as u8,
                            (62.0 + glow * 193.0) as u8,
                            255,
                        ],
                        [
                            (glow * 45.0 * eb).clamp(0.0, 255.0) as u8,
                            (glow * 185.0 * eb).clamp(0.0, 255.0) as u8,
                            (glow * 255.0 * eb).clamp(0.0, 255.0) as u8,
                            255,
                        ],
                    )
                }
                ShaderPatternKind::DungeonBrick => {
                    let row = (v * 8.0).floor();
                    let shift = if (row as i32) % 2 == 0 { 0.0 } else { 0.5 };
                    let bu = (u * 4.0 + shift).fract();
                    let bv = (v * 8.0).fract();
                    let mortar = if bu < 0.06 || bu > 0.94 || bv < 0.10 || bv > 0.90 {
                        1.0
                    } else {
                        0.0
                    };
                    let shade = (0.85 + 0.15 * ((u * 40.0).sin() * (v * 35.0).cos()) * ct).clamp(0.4, 1.2);
                    let c = if mortar > 0.5 {
                        [72, 68, 64, 255]
                    } else {
                        [
                            (128.0 * shade).clamp(0.0, 255.0) as u8,
                            (116.0 * shade).clamp(0.0, 255.0) as u8,
                            (104.0 * shade).clamp(0.0, 255.0) as u8,
                            255,
                        ]
                    };
                    (c, [0, 0, 0, 255])
                }
                ShaderPatternKind::MarbleVeins => {
                    let warp = (u * 12.0).sin() * 0.18 + (v * 9.0).cos() * 0.14;
                    let vein = (((u + v + warp) * 14.0).sin().abs().powf(0.35) * ct).clamp(0.0, 1.0);
                    let base = (165.0 + vein * 72.0).clamp(0.0, 255.0) as u8;
                    ([base, base.saturating_sub(4), base.saturating_sub(8), 255], [0, 0, 0, 255])
                }
            };
            *a_px = col;
            *e_px = emi;
        });

    (albedo, emissive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_shader_fill_should_emit_glow_for_magma() {
        let (albedo, emissive) = evaluate_shader_fill_with_params(
            ShaderPatternKind::MagmaEmissive,
            32,
            32,
            ShaderFillParams::default(),
        );
        assert_eq!(albedo.data.len(), 32 * 32);
        assert!(emissive.data.iter().any(|px| px[0] > 180));
    }
}
