//! Embedded `graph-engine` [`ShaderNodeGraph`] evaluator for live Painter layers.

use geo_kernel::PaintTexture;
use graph_engine::material_presets::BuiltInPreset;
use graph_engine::ShaderNodeGraph;
use rayon::prelude::*;

/// Evaluates a `graph-engine` [`BuiltInPreset`] `ShaderNodeGraph` into PBR textures
/// (`albedo`, `roughness`, `metallic`, `emissive`) at `width x height`.
#[must_use]
pub fn evaluate_node_graph_preset(
    preset: BuiltInPreset,
    width: usize,
    height: usize,
    scale: f32,
) -> (PaintTexture, PaintTexture, PaintTexture, Option<PaintTexture>) {
    let graph: ShaderNodeGraph = preset.build_graph();
    let mat = graph.evaluate_to_pbr();

    let base_r = (mat.base_color[0].clamp(0.0, 1.0) * 255.0) as u8;
    let base_g = (mat.base_color[1].clamp(0.0, 1.0) * 255.0) as u8;
    let base_b = (mat.base_color[2].clamp(0.0, 1.0) * 255.0) as u8;
    let rough_b = (mat.roughness.clamp(0.04, 1.0) * 255.0) as u8;
    let metal_b = (mat.metallic.clamp(0.0, 1.0) * 255.0) as u8;

    let mut albedo = PaintTexture::new(width, height, [base_r, base_g, base_b, 255]);
    let mut roughness = PaintTexture::new(width, height, [rough_b, rough_b, rough_b, 255]);
    let metallic = PaintTexture::new(width, height, [metal_b, metal_b, metal_b, 255]);

    let sc = scale.clamp(0.25, 6.0);
    albedo
        .data
        .par_iter_mut()
        .zip(roughness.data.par_iter_mut())
        .enumerate()
        .for_each(|(idx, (a_px, r_px))| {
            let x = idx % width;
            let y = idx / width;
            let mapped = graph.apply_mapping_uv([
                (x as f32 / width as f32) * sc,
                (y as f32 / height as f32) * sc,
            ]);
            let micro = ((mapped[0] * 18.0).sin() * (mapped[1] * 18.0).cos()) * 0.08;
            a_px[0] = (base_r as f32 * (1.0 + micro)).clamp(0.0, 255.0) as u8;
            a_px[1] = (base_g as f32 * (1.0 + micro)).clamp(0.0, 255.0) as u8;
            a_px[2] = (base_b as f32 * (1.0 + micro)).clamp(0.0, 255.0) as u8;
            let rb = (rough_b as f32 * (1.0 - micro * 0.6)).clamp(10.0, 255.0) as u8;
            *r_px = [rb, rb, rb, 255];
        });

    let emissive = if mat.emissive > 0.01 {
        let e_scale = mat.emissive.clamp(0.0, 1.0);
        Some(PaintTexture::new(
            width,
            height,
            [
                (base_r as f32 * e_scale) as u8,
                (base_g as f32 * e_scale) as u8,
                (base_b as f32 * e_scale) as u8,
                255,
            ],
        ))
    } else {
        None
    };

    (albedo, roughness, metallic, emissive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_node_graph_preset_should_emit_for_emission_light() {
        let (albedo, _, _, emi) =
            evaluate_node_graph_preset(BuiltInPreset::EmissionLight, 16, 16, 1.0);
        assert_eq!(albedo.width, 16);
        assert!(emi.is_some());
    }
}
