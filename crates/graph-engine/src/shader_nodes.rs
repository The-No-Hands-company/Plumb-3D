//! Visual Shader Node Graph Foundation (`ShaderNodeGraph`).
//!
//! Pure-Rust Cycles/EEVEE-style material node graph that compiles down to
//! `graph_engine::Material` PBR parameters for real-time viewport & path tracer evaluation.

mod kinds;
pub use kinds::{
    BooleanMathOp, GradientType, MathOp, MixBlendType, ShaderNodeKind, VectorMathOp,
    VoronoiFeature, WaveType,
};

use crate::material::Material;
use serde::{Deserialize, Serialize};

/// Compiled world environment shader parameters from a `WorldShader` node.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldShaderParams {
    pub sky_top: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub ambient: [f32; 3],
    pub sun_intensity: f32,
}

impl Default for WorldShaderParams {
    fn default() -> Self {
        Self {
            sky_top: [0.14, 0.22, 0.36],
            sky_horizon: [0.32, 0.36, 0.44],
            ambient: [0.08, 0.08, 0.10],
            sun_intensity: 1.0,
        }
    }
}

/// Directed socket link inside a `ShaderNodeGraph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderLink {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
}

/// Visual shader node graph for procedural PBR materials.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShaderNodeGraph {
    pub name: String,
    pub nodes: Vec<ShaderNodeKind>,
    pub links: Vec<ShaderLink>,
    pub output_node: Option<usize>,
}

impl ShaderNodeGraph {
    /// Creates a default `PrincipledBsdf -> MaterialOutput` shader graph.
    #[must_use]
    pub fn new_principled(name: impl Into<String>) -> Self {
        let mut graph = Self {
            name: name.into(),
            nodes: Vec::with_capacity(2),
            links: Vec::with_capacity(1),
            output_node: None,
        };
        let bsdf = graph.add_node(ShaderNodeKind::PrincipledBsdf {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.45,
            emissive: 0.0,
            ior: 1.45,
            subsurface: 0.0,
            coat: 0.0,
        });
        let out = graph.add_node(ShaderNodeKind::MaterialOutput);
        graph.output_node = Some(out);
        graph.link(bsdf, 0, out, 0);
        graph
    }

    pub fn add_node(&mut self, kind: ShaderNodeKind) -> usize {
        let idx = self.nodes.len();
        if matches!(kind, ShaderNodeKind::MaterialOutput) && self.output_node.is_none() {
            self.output_node = Some(idx);
        }
        self.nodes.push(kind);
        idx
    }

    pub fn link(
        &mut self,
        from_node: usize,
        from_socket: usize,
        to_node: usize,
        to_socket: usize,
    ) {
        self.links
            .retain(|l| !(l.to_node == to_node && l.to_socket == to_socket));
        self.links.push(ShaderLink {
            from_node,
            from_socket,
            to_node,
            to_socket,
        });
    }

    pub(crate) fn upstream_node(&self, to_node: usize, to_socket: usize) -> Option<usize> {
        self.links
            .iter()
            .find(|l| l.to_node == to_node && l.to_socket == to_socket)
            .map(|l| l.from_node)
    }

    fn eval_float(&self, node_idx: usize, depth: usize) -> Option<f32> {
        if depth > 16 {
            return None;
        }
        match self.nodes.get(node_idx)? {
            ShaderNodeKind::Value(v) => Some(*v),
            ShaderNodeKind::Fresnel { ior } => Some(((ior - 1.0) / (ior + 1.0)).powi(2)),
            _ => None,
        }
    }

    fn eval_color(&self, node_idx: usize, depth: usize) -> Option<[f32; 4]> {
        if depth > 16 {
            return None;
        }
        match self.nodes.get(node_idx)? {
            ShaderNodeKind::Rgb(c) => Some(*c),
            ShaderNodeKind::ColorRamp { stops } => {
                let mut fac = self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_float(src, depth + 1))
                    .unwrap_or(0.5);
                if let Some(src) = self.upstream_node(node_idx, 0) {
                    if let Some(ShaderNodeKind::Mapping { offset, scale }) = self.nodes.get(src) {
                        fac = (fac * scale[0] + offset[0]).clamp(0.0, 1.0);
                    }
                }
                let fac = fac.clamp(0.0, 1.0);
                if stops.is_empty() {
                    return Some([fac, fac, fac, 1.0]);
                }
                if fac <= stops[0].0 {
                    return Some(stops[0].1);
                }
                for win in stops.windows(2) {
                    let (t0, c0) = win[0];
                    let (t1, c1) = win[1];
                    if fac <= t1 {
                        let f = ((fac - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
                        return Some([
                            c0[0] + (c1[0] - c0[0]) * f,
                            c0[1] + (c1[1] - c0[1]) * f,
                            c0[2] + (c1[2] - c0[2]) * f,
                            c0[3] + (c1[3] - c0[3]) * f,
                        ]);
                    }
                }
                Some(stops[stops.len() - 1].1)
            }
            _ => None,
        }
    }

    fn eval_surface(&self, node_idx: usize, depth: usize) -> Material {
        if depth > 16 {
            return Material::default();
        }
        let Some(kind) = self.nodes.get(node_idx) else {
            return Material::default();
        };
        match kind {
            ShaderNodeKind::MaterialOutput => self
                .upstream_node(node_idx, 0)
                .map_or_else(Material::default, |src| self.eval_surface(src, depth + 1)),
            ShaderNodeKind::PrincipledBsdf {
                base_color,
                metallic,
                roughness,
                emissive,
                ior,
                subsurface,
                coat,
            } => {
                let col = self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*base_color);
                let met = self
                    .upstream_node(node_idx, 1)
                    .and_then(|src| self.eval_float(src, depth + 1))
                    .unwrap_or(*metallic)
                    .clamp(0.0, 1.0);
                let rough = self
                    .upstream_node(node_idx, 2)
                    .and_then(|src| self.eval_float(src, depth + 1))
                    .unwrap_or(*roughness)
                    .clamp(0.0, 1.0);
                let albedo_tex = self.upstream_node(node_idx, 0).and_then(|src| {
                    if let Some(ShaderNodeKind::ImageTexture { path }) = self.nodes.get(src) {
                        (!path.is_empty()).then(|| path.clone())
                    } else {
                        None
                    }
                });
                let normal_tex = self.upstream_node(node_idx, 3).and_then(|src| {
                    match self.nodes.get(src) {
                        Some(ShaderNodeKind::NormalMap { texture_path, .. }) => {
                            texture_path.clone().filter(|p| !p.is_empty())
                        }
                        Some(ShaderNodeKind::Bump { .. }) => self
                            .upstream_node(src, 0)
                            .and_then(|img| match self.nodes.get(img) {
                                Some(ShaderNodeKind::ImageTexture { path })
                                    if !path.is_empty() =>
                                {
                                    Some(path.clone())
                                }
                                _ => None,
                            }),
                        _ => None,
                    }
                });
                Material {
                    name: self.name.clone(),
                    base_color: col,
                    metallic: met,
                    roughness: rough,
                    emissive: *emissive,
                    ior: *ior,
                    subsurface: *subsurface,
                    clearcoat: *coat,
                    albedo_texture_path: albedo_tex,
                    normal_texture_path: normal_tex,
                    ..Default::default()
                }
            }
            ShaderNodeKind::GlassBsdf { color, roughness, ior } => Material {
                name: self.name.clone(),
                base_color: self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*color),
                roughness: roughness.clamp(0.0, 1.0),
                transmission: 1.0,
                ior: *ior,
                ..Default::default()
            },
            ShaderNodeKind::TransparentBsdf { color } => Material {
                name: self.name.clone(),
                base_color: {
                    let c = self
                        .upstream_node(node_idx, 0)
                        .and_then(|src| self.eval_color(src, depth + 1))
                        .unwrap_or(*color);
                    [c[0], c[1], c[2], 0.0]
                },
                transmission: 1.0,
                ior: 1.0,
                ..Default::default()
            },
            ShaderNodeKind::GlossyBsdf { color, roughness } => Material {
                name: self.name.clone(),
                base_color: self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*color),
                metallic: 1.0,
                roughness: roughness.clamp(0.0, 1.0),
                ..Default::default()
            },
            ShaderNodeKind::Emission { color, strength } => Material {
                name: self.name.clone(),
                base_color: self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*color),
                emissive: *strength,
                ..Default::default()
            },
            ShaderNodeKind::SubsurfaceScattering { color, scale, .. } => Material {
                name: self.name.clone(),
                base_color: self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*color),
                subsurface: scale.clamp(0.0, 1.0),
                roughness: (1.0 - scale.clamp(0.0, 1.0) * 0.5).clamp(0.0, 1.0),
                ..Default::default()
            },
            ShaderNodeKind::VolumeScatter { color, density, .. }
            | ShaderNodeKind::VolumeAbsorption { color, density } => {
                let c = self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_color(src, depth + 1))
                    .unwrap_or(*color);
                Material {
                    name: self.name.clone(),
                    base_color: [c[0], c[1], c[2], density.clamp(0.0, 1.0)],
                    roughness: 0.8,
                    ..Default::default()
                }
            }
            ShaderNodeKind::MixShader { factor } => {
                let f = self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_float(src, depth + 1))
                    .unwrap_or(*factor)
                    .clamp(0.0, 1.0);
                let a = self
                    .upstream_node(node_idx, 1)
                    .map_or_else(Material::default, |src| self.eval_surface(src, depth + 1));
                let b = self
                    .upstream_node(node_idx, 2)
                    .map_or_else(Material::default, |src| self.eval_surface(src, depth + 1));
                Material {
                    name: self.name.clone(),
                    base_color: [
                        a.base_color[0] + (b.base_color[0] - a.base_color[0]) * f,
                        a.base_color[1] + (b.base_color[1] - a.base_color[1]) * f,
                        a.base_color[2] + (b.base_color[2] - a.base_color[2]) * f,
                        a.base_color[3] + (b.base_color[3] - a.base_color[3]) * f,
                    ],
                    metallic: a.metallic + (b.metallic - a.metallic) * f,
                    roughness: a.roughness + (b.roughness - a.roughness) * f,
                    emissive: a.emissive + (b.emissive - a.emissive) * f,
                    ..Default::default()
                }
            }
            _ => Material::default(),
        }
    }

    /// Evaluates the shader node graph into a compiled `Material` PBR struct.
    #[must_use]
    pub fn evaluate_to_pbr(&self) -> Material {
        let Some(out_idx) = self.output_node else {
            return Material::default();
        };
        self.eval_surface(out_idx, 0)
    }

    /// Evaluates the first `WorldShader` node in the graph, if present.
    #[must_use]
    pub fn evaluate_world_shader(&self) -> Option<WorldShaderParams> {
        self.nodes.iter().find_map(|n| match n {
            ShaderNodeKind::WorldShader {
                sky_top,
                sky_horizon,
                ambient,
                sun_intensity,
            } => Some(WorldShaderParams {
                sky_top: *sky_top,
                sky_horizon: *sky_horizon,
                ambient: *ambient,
                sun_intensity: *sun_intensity,
            }),
            _ => None,
        })
    }

    /// Applies UV `Mapping` transforms if a `Mapping` node is present in the graph.
    #[must_use]
    pub fn apply_mapping_uv(&self, uv: [f32; 2]) -> [f32; 2] {
        for node in &self.nodes {
            if let ShaderNodeKind::Mapping { offset, scale } = node {
                return [uv[0] * scale[0] + offset[0], uv[1] * scale[1] + offset[1]];
            }
        }
        uv
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shader_node_graph_when_mix_shader_used_should_blend_pbr_properties() {
        let mut graph = ShaderNodeGraph::new_principled("Blended");
        let a = graph.add_node(ShaderNodeKind::PrincipledBsdf {
            base_color: [1.0, 0.0, 0.0, 1.0],
            metallic: 0.0,
            roughness: 0.2,
            emissive: 0.0,
            ior: 1.45,
            subsurface: 0.0,
            coat: 0.0,
        });
        let b = graph.add_node(ShaderNodeKind::PrincipledBsdf {
            base_color: [0.0, 0.0, 1.0, 1.0],
            metallic: 1.0,
            roughness: 0.8,
            emissive: 0.0,
            ior: 1.45,
            subsurface: 0.0,
            coat: 0.0,
        });
        let mix = graph.add_node(ShaderNodeKind::MixShader { factor: 0.5 });
        let out = graph.output_node.expect("output exists");
        graph.link(a, 0, mix, 1);
        graph.link(b, 0, mix, 2);
        graph.link(mix, 0, out, 0);

        let mat = graph.evaluate_to_pbr();
        assert!((mat.base_color[0] - 0.5).abs() < 1e-5);
        assert!((mat.base_color[2] - 0.5).abs() < 1e-5);
        assert!((mat.metallic - 0.5).abs() < 1e-5);
        assert!((mat.roughness - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_shader_node_graph_when_world_and_normal_nodes_present_should_compile() {
        let mut graph = ShaderNodeGraph::new_principled("Metal");
        let fresnel = graph.add_node(ShaderNodeKind::Fresnel { ior: 1.5 });
        let ramp = graph.add_node(ShaderNodeKind::ColorRamp {
            stops: vec![(0.0, [0.1, 0.2, 0.3, 1.0]), (1.0, [0.9, 0.8, 0.7, 1.0])],
        });
        let norm = graph.add_node(ShaderNodeKind::NormalMap {
            strength: 1.0,
            texture_path: Some("tex_norm.png".to_string()),
        });
        let _world = graph.add_node(ShaderNodeKind::WorldShader {
            sky_top: [0.2, 0.4, 0.8],
            sky_horizon: [0.5, 0.6, 0.7],
            ambient: [0.1, 0.1, 0.1],
            sun_intensity: 2.0,
        });
        graph.link(fresnel, 0, ramp, 0);
        graph.link(ramp, 0, 0, 0);
        graph.link(norm, 0, 0, 3);

        let mat = graph.evaluate_to_pbr();
        assert_eq!(mat.normal_texture_path.as_deref(), Some("tex_norm.png"));
        assert!(mat.base_color[0] > 0.1 && mat.base_color[0] < 0.9);
        let world = graph.evaluate_world_shader().expect("world shader");
        assert!((world.sun_intensity - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_glass_bsdf_when_evaluated_should_set_full_transmission() {
        let mut g = ShaderNodeGraph::default();
        g.name = "Glass".into();
        let glass = g.add_node(ShaderNodeKind::GlassBsdf {
            color: [0.9, 0.95, 1.0, 1.0],
            roughness: 0.05,
            ior: 1.52,
        });
        let out = g.add_node(ShaderNodeKind::MaterialOutput);
        g.output_node = Some(out);
        g.link(glass, 0, out, 0);
        let mat = g.evaluate_to_pbr();
        assert!((mat.transmission - 1.0).abs() < 1e-5);
        assert!((mat.ior - 1.52).abs() < 1e-4);
    }

    #[test]
    fn test_emission_node_when_evaluated_should_set_emissive_strength() {
        let mut g = ShaderNodeGraph::default();
        g.name = "Light".into();
        let em = g.add_node(ShaderNodeKind::Emission {
            color: [1.0, 0.8, 0.5, 1.0],
            strength: 5.0,
        });
        let out = g.add_node(ShaderNodeKind::MaterialOutput);
        g.output_node = Some(out);
        g.link(em, 0, out, 0);
        let mat = g.evaluate_to_pbr();
        assert!((mat.emissive - 5.0).abs() < 1e-5);
    }
}
