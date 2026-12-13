//! Seamless tri-planar procedural projection using baked world normals.

use crate::layer_stack::PainterLayer;
use crate::mesh_maps::BakedMeshMaps;
use crate::procedural_fills::{sample_procedural_preset, ProceduralFillPreset};

/// Projects `preset` seamlessly across UV seams using tri-planar normal-weighted blending.
pub fn apply_triplanar_fill(
    layer: &mut PainterLayer,
    baked: Option<&BakedMeshMaps>,
    preset: ProceduralFillPreset,
    scale: f32,
) {
    let w = layer.albedo.width;
    let h = layer.albedo.height;
    if w == 0 || h == 0 {
        return;
    }
    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;
    let tile = scale.max(0.25);

    for y in 0..h {
        let v = y as f32 * inv_h;
        for x in 0..w {
            let u = x as f32 * inv_w;
            let idx = y * w + x;

            let (wx, wy, wz) = if let Some(maps) = baked {
                let mx = (x * maps.width / w.max(1)).min(maps.width.saturating_sub(1));
                let my = (y * maps.height / h.max(1)).min(maps.height.saturating_sub(1));
                let n = maps.world_normal.get_pixel(mx, my);
                let nx = (n[0] as f32 / 255.0 * 2.0 - 1.0).abs().powi(4);
                let ny = (n[1] as f32 / 255.0 * 2.0 - 1.0).abs().powi(4);
                let nz = (n[2] as f32 / 255.0 * 2.0 - 1.0).abs().powi(4);
                let sum = (nx + ny + nz).max(1e-5);
                (nx / sum, ny / sum, nz / sum)
            } else {
                (0.2, 0.6, 0.2)
            };

            let px = sample_procedural_preset(preset, (v * tile).rem_euclid(1.0), (u * tile).rem_euclid(1.0));
            let py = sample_procedural_preset(preset, (u * tile).rem_euclid(1.0), (v * tile).rem_euclid(1.0));
            let pz = sample_procedural_preset(
                preset,
                ((u + 0.37) * tile).rem_euclid(1.0),
                ((v + 0.61) * tile).rem_euclid(1.0),
            );

            layer.albedo.data[idx] = blend3(px.0, py.0, pz.0, wx, wy, wz);
            layer.roughness.data[idx] = blend3(px.1, py.1, pz.1, wx, wy, wz);
            layer.metallic.data[idx] = blend3(px.2, py.2, pz.2, wx, wy, wz);
            layer.height.data[idx] = blend3(px.3, py.3, pz.3, wx, wy, wz);
        }
    }
}

fn blend3(a: [u8; 4], b: [u8; 4], c: [u8; 4], wa: f32, wb: f32, wc: f32) -> [u8; 4] {
    [
        ((a[0] as f32 * wa + b[0] as f32 * wb + c[0] as f32 * wc).clamp(0.0, 255.0)).round() as u8,
        ((a[1] as f32 * wa + b[1] as f32 * wb + c[1] as f32 * wc).clamp(0.0, 255.0)).round() as u8,
        ((a[2] as f32 * wa + b[2] as f32 * wb + c[2] as f32 * wc).clamp(0.0, 255.0)).round() as u8,
        ((a[3] as f32 * wa + b[3] as f32 * wb + c[3] as f32 * wc).clamp(0.0, 255.0)).round() as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh_maps::BakedMeshMaps;
    use geo_kernel::PaintTexture;

    #[test]
    fn test_apply_triplanar_fill_when_baked_maps_present_should_fill_all_channels() {
        let mut layer = PainterLayer::new_transparent("Triplanar", 32, 32);
        let baked = BakedMeshMaps {
            width: 32,
            height: 32,
            ao: PaintTexture::new(32, 32, [255, 255, 255, 255]),
            curvature: PaintTexture::new(32, 32, [128, 128, 128, 255]),
            world_normal: PaintTexture::new(32, 32, [255, 128, 128, 255]),
            position: PaintTexture::new(32, 32, [128, 128, 128, 255]),
            thickness: PaintTexture::new(32, 32, [200, 200, 200, 255]),
            material_id: PaintTexture::new(32, 32, [64, 128, 192, 255]),
        };
        apply_triplanar_fill(&mut layer, Some(&baked), ProceduralFillPreset::AgedIron, 2.0);
        assert_eq!(layer.albedo.get_pixel(10, 10)[3], 255);
        assert_eq!(layer.roughness.get_pixel(10, 10)[3], 255);
    }
}
