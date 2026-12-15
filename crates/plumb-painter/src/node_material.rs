//! Embedded `graph-engine` [`ShaderNodeGraph`] evaluator for live Painter layers.

use geo_kernel::PaintTexture;
use graph_engine::material_presets::BuiltInPreset;
use graph_engine::shader_nodes::ShaderNodeKind;
use graph_engine::ShaderNodeGraph;
use rayon::prelude::*;

use crate::mesh_maps::BakedMeshMaps;
use crate::procedural_ops::{blend_rgba, fbm_noise_2d, sample_color_ramp, voronoi_2d};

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

/// Evaluates a custom user-wired [`ShaderNodeGraph`] per pixel into `(albedo, roughness, metallic, height)`
/// textures, supporting `NoiseTexture`, `VoronoiTexture`, `ColorRamp`, `MixRgb`, `AmbientOcclusion`,
/// `Bump`, and `PrincipledBsdf` nodes.
#[must_use]
pub fn evaluate_custom_graph_per_pixel(
    graph: &ShaderNodeGraph,
    width: usize,
    height: usize,
    baked: Option<&BakedMeshMaps>,
) -> (PaintTexture, PaintTexture, PaintTexture, PaintTexture) {
    let w = width.max(1);
    let h = height.max(1);

    let mut albedo = PaintTexture::new(w, h, [200, 200, 200, 255]);
    let mut roughness = PaintTexture::new(w, h, [128, 128, 128, 255]);
    let mut metallic = PaintTexture::new(w, h, [0, 0, 0, 255]);
    let mut height_tex = PaintTexture::new(w, h, [128, 128, 128, 255]);

    let principled_idx = find_principled_index(graph);
    let bump_idx = find_bump_index(graph);

    albedo
        .data
        .par_iter_mut()
        .zip(roughness.data.par_iter_mut())
        .zip(metallic.data.par_iter_mut())
        .zip(height_tex.data.par_iter_mut())
        .enumerate()
        .for_each(|(idx, (((a_px, r_px), m_px), h_px))| {
            let px = idx % w;
            let py = idx / w;
            let u = (px as f32 + 0.5) / w as f32;
            let v = (py as f32 + 0.5) / h as f32;
            let ao_sample = sample_baked_ao(baked, u, v);

            let (col, rough_v, metal_v, bump_v) =
                eval_pixel_pbr(graph, principled_idx, bump_idx, u, v, ao_sample);

            *a_px = [
                (col[0].clamp(0.0, 1.0) * 255.0) as u8,
                (col[1].clamp(0.0, 1.0) * 255.0) as u8,
                (col[2].clamp(0.0, 1.0) * 255.0) as u8,
                255,
            ];
            let rb = (rough_v.clamp(0.04, 1.0) * 255.0) as u8;
            *r_px = [rb, rb, rb, 255];
            let mb = (metal_v.clamp(0.0, 1.0) * 255.0) as u8;
            *m_px = [mb, mb, mb, 255];
            let hb = (bump_v.clamp(0.0, 1.0) * 255.0) as u8;
            *h_px = [hb, hb, hb, 255];
        });

    (albedo, roughness, metallic, height_tex)
}

fn find_principled_index(graph: &ShaderNodeGraph) -> Option<usize> {
    if let Some(out_idx) = graph.output_node {
        if let Some(link) = graph
            .links
            .iter()
            .find(|l| l.to_node == out_idx && l.to_socket == 0)
        {
            return Some(link.from_node);
        }
    }
    graph
        .nodes
        .iter()
        .position(|n| matches!(n, ShaderNodeKind::PrincipledBsdf { .. }))
}

fn find_bump_index(graph: &ShaderNodeGraph) -> Option<usize> {
    graph
        .nodes
        .iter()
        .position(|n| matches!(n, ShaderNodeKind::Bump { .. }))
}

fn sample_baked_ao(baked: Option<&BakedMeshMaps>, u: f32, v: f32) -> f32 {
    let Some(maps) = baked else {
        return 1.0;
    };
    let x = ((u.clamp(0.0, 0.9999)) * maps.ao.width as f32) as usize;
    let y = ((v.clamp(0.0, 0.9999)) * maps.ao.height as f32) as usize;
    maps.ao.get_pixel(x, y)[0] as f32 / 255.0
}

fn eval_pixel_pbr(
    graph: &ShaderNodeGraph,
    principled_idx: Option<usize>,
    bump_idx: Option<usize>,
    u: f32,
    v: f32,
    ao_sample: f32,
) -> ([f32; 4], f32, f32, f32) {
    let mut base_col = [0.78, 0.78, 0.78, 1.0];
    let mut rough = 0.5;
    let mut metal = 0.0;
    let mut height_val = 0.5;

    if let Some(p_idx) = principled_idx {
        if let Some(ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        }) = graph.nodes.get(p_idx)
        {
            base_col = *base_color;
            rough = *roughness;
            metal = *metallic;
        }
        if let Some(link) = incoming_link(graph, p_idx, 0) {
            base_col = eval_node_rgba(graph, link.from_node, u, v, ao_sample, 0);
        }
        if let Some(link) = incoming_link(graph, p_idx, 1) {
            metal = eval_node_scalar(graph, link.from_node, u, v, ao_sample, 0);
        }
        if let Some(link) = incoming_link(graph, p_idx, 2) {
            rough = eval_node_scalar(graph, link.from_node, u, v, ao_sample, 0);
        }
        if let Some(link) = incoming_link(graph, p_idx, 3) {
            height_val = eval_node_scalar(graph, link.from_node, u, v, ao_sample, 0);
        }
    }

    if let Some(b_idx) = bump_idx {
        height_val = eval_node_scalar(graph, b_idx, u, v, ao_sample, 0);
    }

    (base_col, rough, metal, height_val)
}

fn incoming_link(
    graph: &ShaderNodeGraph,
    to_node: usize,
    to_socket: usize,
) -> Option<&graph_engine::ShaderLink> {
    graph
        .links
        .iter()
        .find(|l| l.to_node == to_node && l.to_socket == to_socket)
}

fn eval_node_scalar(
    graph: &ShaderNodeGraph,
    node_idx: usize,
    u: f32,
    v: f32,
    ao_sample: f32,
    depth: u32,
) -> f32 {
    if depth > 16 {
        return 0.5;
    }
    let rgba = eval_node_rgba(graph, node_idx, u, v, ao_sample, depth);
    (rgba[0] * 0.299 + rgba[1] * 0.587 + rgba[2] * 0.114).clamp(0.0, 1.0)
}

fn eval_node_rgba(
    graph: &ShaderNodeGraph,
    node_idx: usize,
    u: f32,
    v: f32,
    ao_sample: f32,
    depth: u32,
) -> [f32; 4] {
    if depth > 16 {
        return [0.5, 0.5, 0.5, 1.0];
    }
    let Some(kind) = graph.nodes.get(node_idx) else {
        return [0.5, 0.5, 0.5, 1.0];
    };
    match kind {
        ShaderNodeKind::PrincipledBsdf { base_color, .. } => *base_color,
        ShaderNodeKind::NoiseTexture {
            scale,
            detail,
            roughness,
            distortion,
        } => {
            let n = fbm_noise_2d(u, v, *scale, *detail, *roughness, *distortion);
            [n, n, n, 1.0]
        }
        ShaderNodeKind::VoronoiTexture { scale, feature } => {
            voronoi_2d(u, v, *scale, *feature)
        }
        ShaderNodeKind::ColorRamp { stops } => {
            let t = if let Some(link) = incoming_link(graph, node_idx, 0) {
                eval_node_scalar(graph, link.from_node, u, v, ao_sample, depth + 1)
            } else {
                u
            };
            sample_color_ramp(stops, t)
        }
        ShaderNodeKind::MixRgb { blend_type, factor } => {
            let a = if let Some(link) = incoming_link(graph, node_idx, 0) {
                eval_node_rgba(graph, link.from_node, u, v, ao_sample, depth + 1)
            } else {
                [0.2, 0.2, 0.2, 1.0]
            };
            let b = if let Some(link) = incoming_link(graph, node_idx, 1) {
                eval_node_rgba(graph, link.from_node, u, v, ao_sample, depth + 1)
            } else {
                [0.8, 0.8, 0.8, 1.0]
            };
            let fac = if let Some(link) = incoming_link(graph, node_idx, 2) {
                eval_node_scalar(graph, link.from_node, u, v, ao_sample, depth + 1)
            } else {
                *factor
            };
            blend_rgba(*blend_type, a, b, fac.clamp(0.0, 1.0))
        }
        ShaderNodeKind::AmbientOcclusion { distance, .. } => {
            let weighted = (1.0 - (1.0 - ao_sample) * distance.clamp(0.1, 2.0)).clamp(0.0, 1.0);
            if let Some(link) = incoming_link(graph, node_idx, 0) {
                let c = eval_node_rgba(graph, link.from_node, u, v, ao_sample, depth + 1);
                [c[0] * weighted, c[1] * weighted, c[2] * weighted, c[3]]
            } else {
                [weighted, weighted, weighted, 1.0]
            }
        }
        ShaderNodeKind::Bump { strength, .. } => {
            let h_in = if let Some(link) = incoming_link(graph, node_idx, 0) {
                eval_node_scalar(graph, link.from_node, u, v, ao_sample, depth + 1)
            } else {
                0.5
            };
            let out_h = (0.5 + (h_in - 0.5) * strength.clamp(0.0, 2.0)).clamp(0.0, 1.0);
            [out_h, out_h, out_h, 1.0]
        }
        _ => [0.65, 0.65, 0.65, 1.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph_engine::ShaderLink;

    #[test]
    fn test_evaluate_node_graph_preset_should_emit_for_emission_light() {
        let (albedo, _, _, emi) =
            evaluate_node_graph_preset(BuiltInPreset::EmissionLight, 16, 16, 1.0);
        assert_eq!(albedo.width, 16);
        assert!(emi.is_some());
    }

    #[test]
    fn test_evaluate_custom_graph_per_pixel_should_vary_across_pixels() {
        let mut graph = ShaderNodeGraph::new_principled("Custom");
        let noise_id = graph.add_node(ShaderNodeKind::NoiseTexture {
            scale: 5.0,
            detail: 3.0,
            roughness: 0.5,
            distortion: 0.2,
        });
        let ramp_id = graph.add_node(ShaderNodeKind::ColorRamp {
            stops: vec![
                (0.2, [0.1, 0.2, 0.4, 1.0]),
                (0.8, [0.9, 0.5, 0.1, 1.0]),
            ],
        });
        let bump_id = graph.add_node(ShaderNodeKind::Bump {
            strength: 1.0,
            distance: 0.1,
        });
        graph.links.push(ShaderLink {
            from_node: noise_id,
            from_socket: 0,
            to_node: ramp_id,
            to_socket: 0,
        });
        graph.links.push(ShaderLink {
            from_node: ramp_id,
            from_socket: 0,
            to_node: 0,
            to_socket: 0,
        });
        graph.links.push(ShaderLink {
            from_node: noise_id,
            from_socket: 0,
            to_node: bump_id,
            to_socket: 0,
        });

        let (albedo, _, _, height) =
            evaluate_custom_graph_per_pixel(&graph, 32, 32, None);
        let first = albedo.get_pixel(0, 0);
        let has_variation = (0..32).any(|x| albedo.get_pixel(x, 16) != first);
        assert!(has_variation, "Per-pixel ColorRamp+Noise should produce pixel variation");
        let h0 = height.get_pixel(0, 0);
        let h_var = (0..32).any(|x| height.get_pixel(x, 16) != h0);
        assert!(h_var, "Bump node should produce varying height map");
    }
}
