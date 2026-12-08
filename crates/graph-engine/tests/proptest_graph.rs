use graph_engine::shader_nodes::{ShaderLink, ShaderNodeGraph, ShaderNodeKind};
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_shader_graph_compile_pbr_always_produces_finite_clamped_material(
        r in -5.0_f32..5.0,
        g in -5.0_f32..5.0,
        b in -5.0_f32..5.0,
        metallic in -2.0_f32..3.0,
        roughness in -2.0_f32..3.0,
        mix_factor in -1.0_f32..2.0,
    ) {
        let mut graph = ShaderNodeGraph::new_principled("prop_mat");
        let rgb_idx = graph.add_node(ShaderNodeKind::Rgb([r, g, b, 1.0]));
        let val_idx = graph.add_node(ShaderNodeKind::Value(roughness));
        let mix_idx = graph.add_node(ShaderNodeKind::MixShader { factor: mix_factor });
        let p2_idx = graph.add_node(ShaderNodeKind::PrincipledBsdf {
            base_color: [0.2, 0.4, 0.8, 1.0],
            metallic,
            roughness: 0.5,
            emissive: 0.0,
            ior: 1.45,
            subsurface: 0.0,
            coat: 0.0,
        });

        graph.links.push(ShaderLink {
            from_node: rgb_idx,
            from_socket: 0,
            to_node: 0,
            to_socket: 0,
        });
        graph.links.push(ShaderLink {
            from_node: val_idx,
            from_socket: 0,
            to_node: 0,
            to_socket: 2,
        });
        graph.links.push(ShaderLink {
            from_node: 0,
            from_socket: 0,
            to_node: mix_idx,
            to_socket: 0,
        });
        graph.links.push(ShaderLink {
            from_node: p2_idx,
            from_socket: 0,
            to_node: mix_idx,
            to_socket: 1,
        });
        if let Some(out_idx) = graph.output_node {
            graph.links.retain(|l| l.to_node != out_idx);
            graph.links.push(ShaderLink {
                from_node: mix_idx,
                from_socket: 0,
                to_node: out_idx,
                to_socket: 0,
            });
        }

        let mat = graph.evaluate_to_pbr();
        prop_assert!(mat.metallic.is_finite());
        prop_assert!((0.0..=1.0).contains(&mat.metallic));
        prop_assert!(mat.roughness.is_finite());
        prop_assert!((0.0..=1.0).contains(&mat.roughness));
        for c in mat.base_color {
            prop_assert!(c.is_finite());
        }
    }
}
