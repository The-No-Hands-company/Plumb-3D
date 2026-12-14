//! Multi-tile UDIM viewport atlas synthesis and real-time HDR emissive bloom pass.

use geo_kernel::PaintTexture;
use render_viewport::{apply_bloom, ViewportBloomSettings};

use crate::udim_set::UdimTileSet;

/// Composites up to 4 active UDIM tiles (`1001`..`1004`) into a 2x2 unified preview atlas
/// so multi-tile props display simultaneously in the 3D viewport.
#[must_use]
pub fn composite_udim_preview_atlas(udims: &UdimTileSet) -> PaintTexture {
    let ids = udims.tile_ids();
    if ids.len() <= 1 {
        return udims
            .tiles
            .get(&udims.active_tile)
            .map_or_else(|| PaintTexture::new(64, 64, [180, 180, 180, 255]), |s| {
                s.composite_all().albedo
            });
    }
    let tile_dim = 512usize;
    let mut atlas = PaintTexture::new(tile_dim * 2, tile_dim * 2, [40, 40, 44, 255]);
    for (slot, id) in ids.iter().take(4).enumerate() {
        let Some(stack) = udims.tiles.get(id) else {
            continue;
        };
        let tex = stack.composite_all().albedo;
        let ox = (slot % 2) * tile_dim;
        let oy = (slot / 2) * tile_dim;
        for y in 0..tile_dim {
            let sy = (y * tex.height / tile_dim).min(tex.height.saturating_sub(1));
            for x in 0..tile_dim {
                let sx = (x * tex.width / tile_dim).min(tex.width.saturating_sub(1));
                atlas.set_pixel(ox + x, oy + y, tex.get_pixel(sx, sy));
            }
        }
    }
    atlas
}

/// Applies real-time linear HDR bloom (`render_viewport::apply_bloom`) from `emissive` onto `albedo`.
pub fn apply_emissive_bloom_to_albedo(
    albedo: &mut PaintTexture,
    emissive: &PaintTexture,
    boost: f32,
    intensity: f32,
) {
    let w = albedo.width;
    let h = albedo.height;
    let len = albedo.data.len().min(emissive.data.len());
    let mut linear = vec![[0.0_f32; 4]; w * h];
    let eb = boost.clamp(0.2, 4.0);
    for i in 0..len {
        linear[i] = [
            albedo.data[i][0] as f32 / 255.0 + (emissive.data[i][0] as f32 / 255.0) * eb,
            albedo.data[i][1] as f32 / 255.0 + (emissive.data[i][1] as f32 / 255.0) * eb,
            albedo.data[i][2] as f32 / 255.0 + (emissive.data[i][2] as f32 / 255.0) * eb,
            1.0,
        ];
    }
    let settings = ViewportBloomSettings {
        enabled: true,
        threshold: 0.95,
        knee: 0.35,
        intensity: intensity.clamp(0.1, 2.0),
        radius: 3.5,
    };
    apply_bloom(&mut linear, w, h, &settings);
    for i in 0..len {
        albedo.data[i][0] = (linear[i][0].clamp(0.0, 1.0) * 255.0).round() as u8;
        albedo.data[i][1] = (linear[i][1].clamp(0.0, 1.0) * 255.0).round() as u8;
        albedo.data[i][2] = (linear[i][2].clamp(0.0, 1.0) * 255.0).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_emissive_bloom_should_glow_neighbors() {
        let mut albedo = PaintTexture::new(16, 16, [10, 10, 10, 255]);
        let mut emi = PaintTexture::new(16, 16, [0, 0, 0, 255]);
        emi.set_pixel(8, 8, [255, 220, 120, 255]);
        apply_emissive_bloom_to_albedo(&mut albedo, &emi, 2.0, 1.0);
        assert!(albedo.get_pixel(9, 8)[0] > 10);
    }
}
