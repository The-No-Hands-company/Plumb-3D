//! Geometry-driven smart mask generators powered by baked mesh maps.

use geo_kernel::PaintTexture;

use crate::mesh_maps::BakedMeshMaps;

/// Procedural mask generator mode driven by baked AO, curvature, and world normal maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartMaskGenerator {
    EdgeWearCurvature,
    CreviceDirtAo,
    TopDustNormalY,
    BottomGrimeNormalY,
    GroundMudPosition,
    ThicknessSubsurface,
}

impl SmartMaskGenerator {
    pub const ALL: [Self; 6] = [
        Self::EdgeWearCurvature,
        Self::CreviceDirtAo,
        Self::TopDustNormalY,
        Self::BottomGrimeNormalY,
        Self::GroundMudPosition,
        Self::ThicknessSubsurface,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EdgeWearCurvature => "Edge Wear (Curvature)",
            Self::CreviceDirtAo => "Crevice Dirt (AO)",
            Self::TopDustNormalY => "Top Dust / Moss (Normal Y+)",
            Self::BottomGrimeNormalY => "Bottom Grime (Normal Y-)",
            Self::GroundMudPosition => "Ground Mud (Position Y)",
            Self::ThicknessSubsurface => "Thin Edges (Thickness)",
        }
    }
}

/// Generates a grayscale mask (`[m, m, m, 255]`) at `(width, height)` from baked mesh maps.
#[must_use]
pub fn generate_smart_mask(
    maps: &BakedMeshMaps,
    generator: SmartMaskGenerator,
    width: usize,
    height: usize,
    strength: f32,
    contrast: f32,
) -> PaintTexture {
    let mut out = PaintTexture::new(width, height, [0, 0, 0, 255]);
    let s = strength.clamp(0.0, 2.0);
    let c = contrast.clamp(0.2, 6.0);

    for y in 0..height {
        let my = (y * maps.height / height.max(1)).min(maps.height.saturating_sub(1));
        for x in 0..width {
            let mx = (x * maps.width / width.max(1)).min(maps.width.saturating_sub(1));
            let raw = match generator {
                SmartMaskGenerator::EdgeWearCurvature => {
                    let curv = maps.curvature.get_pixel(mx, my)[0] as f32 / 255.0;
                    ((curv - 0.5) * 2.0).max(0.0)
                }
                SmartMaskGenerator::CreviceDirtAo => {
                    let ao = maps.ao.get_pixel(mx, my)[0] as f32 / 255.0;
                    (1.0 - ao).clamp(0.0, 1.0)
                }
                SmartMaskGenerator::TopDustNormalY => {
                    let ny = maps.world_normal.get_pixel(mx, my)[1] as f32 / 255.0 * 2.0 - 1.0;
                    ny.max(0.0)
                }
                SmartMaskGenerator::BottomGrimeNormalY => {
                    let ny = maps.world_normal.get_pixel(mx, my)[1] as f32 / 255.0 * 2.0 - 1.0;
                    (-ny).max(0.0)
                }
                SmartMaskGenerator::GroundMudPosition => {
                    let pos_y = maps.position.get_pixel(mx, my)[1] as f32 / 255.0;
                    (1.0 - pos_y).clamp(0.0, 1.0)
                }
                SmartMaskGenerator::ThicknessSubsurface => {
                    let th = maps.thickness.get_pixel(mx, my)[0] as f32 / 255.0;
                    (1.0 - th).clamp(0.0, 1.0)
                }
            };

            let shaped = (raw * s).clamp(0.0, 1.0).powf(c);
            let b = (shaped * 255.0).round() as u8;
            out.set_pixel(x, y, [b, b, b, 255]);
        }
    }

    out
}

/// Generates a grayscale layer mask isolating pixels matching `target_rgb` in `id_map`.
#[must_use]
pub fn generate_id_color_mask(
    id_map: &PaintTexture,
    target_rgb: [u8; 3],
    tolerance: f32,
) -> PaintTexture {
    let w = id_map.width.max(1);
    let h = id_map.height.max(1);
    let tol = (tolerance.clamp(0.01, 1.0) * 441.67).max(4.0);
    let mut out = PaintTexture::new(w, h, [0, 0, 0, 255]);
    for (dst, src) in out.data.iter_mut().zip(id_map.data.iter()) {
        let dr = src[0] as f32 - target_rgb[0] as f32;
        let dg = src[1] as f32 - target_rgb[1] as f32;
        let db = src[2] as f32 - target_rgb[2] as f32;
        let dist = (dr * dr + dg * dg + db * db).sqrt();
        let m = if dist <= tol {
            255
        } else {
            (255.0 * (1.0 - ((dist - tol) / (tol * 0.5)).clamp(0.0, 1.0))) as u8
        };
        *dst = [m, m, m, 255];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_smart_mask_when_normal_faces_up_should_mask_top_dust() {
        let ao = PaintTexture::new(4, 4, [255, 255, 255, 255]);
        let curvature = PaintTexture::new(4, 4, [230, 230, 230, 255]);
        let world_normal = PaintTexture::new(4, 4, [128, 255, 128, 255]);
        let maps = BakedMeshMaps {
            width: 4,
            height: 4,
            ao,
            curvature,
            world_normal,
            position: PaintTexture::new(4, 4, [128, 128, 128, 255]),
            thickness: PaintTexture::new(4, 4, [200, 200, 200, 255]),
            material_id: PaintTexture::new(4, 4, [64, 128, 192, 255]),
        };
        let top = generate_smart_mask(&maps, SmartMaskGenerator::TopDustNormalY, 4, 4, 1.0, 1.0);
        let bot =
            generate_smart_mask(&maps, SmartMaskGenerator::BottomGrimeNormalY, 4, 4, 1.0, 1.0);
        assert!(top.get_pixel(0, 0)[0] > 240);
        assert_eq!(bot.get_pixel(0, 0)[0], 0);
    }

    #[test]
    fn test_material_id_eyedropper_mask_isolation() {
        let mut id_map = PaintTexture::new(4, 4, [20, 40, 200, 255]);
        id_map.set_pixel(1, 1, [210, 50, 30, 255]);
        let mask = generate_id_color_mask(&id_map, [210, 50, 30], 0.1);
        assert_eq!(mask.get_pixel(1, 1)[0], 255);
        assert_eq!(mask.get_pixel(0, 0)[0], 0);
    }
}
