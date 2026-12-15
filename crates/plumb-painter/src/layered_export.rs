//! Multi-layer OpenEXR (`.exr`) export bundling Albedo, Normal, Roughness, Metallic, Height, and AO.

use std::path::Path;

use exr::prelude::*;
use geo_kernel::PaintTexture;

use crate::export::generate_normal_map_from_height;
use crate::layer_stack::LayerStack;
use crate::mesh_maps::BakedMeshMaps;

/// Exports all composited PBR channels into a single multi-layer OpenEXR `.exr` file.
pub fn export_multilayer_exr(
    stack: &LayerStack,
    baked: Option<&BakedMeshMaps>,
    path: &Path,
    normal_strength: f32,
) -> std::result::Result<(), String> {
    let comp = stack.composite_all();
    let normal = generate_normal_map_from_height(&comp.height, normal_strength);
    let w = comp.albedo.width.max(1);
    let h = comp.albedo.height.max(1);
    let ao_fallback = PaintTexture::new(w, h, [255, 255, 255, 255]);
    let ao = baked.map_or(&ao_fallback, |b| &b.ao);

    let make_layer = |name: &str, tex: &PaintTexture| {
        let pixels = tex.clone();
        let channels = SpecificChannels::rgba(move |pos: Vec2<usize>| {
            let px = pixels.get_pixel(pos.x(), pos.y());
            (
                px[0] as f32 / 255.0,
                px[1] as f32 / 255.0,
                px[2] as f32 / 255.0,
                px[3] as f32 / 255.0,
            )
        });
        Layer::new(
            (w, h),
            LayerAttributes::named(name),
            Encoding::FAST_LOSSLESS,
            channels,
        )
    };

    let layers = smallvec::smallvec![
        make_layer("albedo", &comp.albedo),
        make_layer("normal", &normal),
        make_layer("roughness", &comp.roughness),
        make_layer("metallic", &comp.metallic),
        make_layer("height", &comp.height),
        make_layer("ao", ao),
    ];

    let image = Image::from_layers(
        ImageAttributes::new(IntegerBounds::from_dimensions((w, h))),
        layers,
    );
    image
        .write()
        .to_file(path)
        .map_err(|err| format!("Failed to write multi-layer EXR {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_multilayer_exr_and_4k_stress_undo_budget() {
        let mut stack = LayerStack::new(64, 64);
        stack.add_layer("Detail");
        let path = std::env::temp_dir().join("plumb_painter_multilayer_test.exr");
        export_multilayer_exr(&stack, None, &path, 2.0).expect("write multilayer exr");
        let meta = std::fs::metadata(&path).expect("stat exr");
        assert!(meta.len() > 256);
        let _ = std::fs::remove_file(&path);

        // 4K sparse tile undo memory stress test
        let mut tile_hist = crate::tile_history::SparseTileHistory::default();
        let before_4k = PaintTexture::new(4096, 4096, [120, 120, 120, 255]);
        let mut after_4k = before_4k.clone();
        after_4k.data[0] = [200, 100, 50, 255];
        let dirty = tile_hist.record_diff(
            0,
            crate::tile_history::TileTarget::Albedo,
            &before_4k,
            &after_4k,
        );
        assert_eq!(dirty, 1);
        assert!(tile_hist.can_undo());
    }
}
