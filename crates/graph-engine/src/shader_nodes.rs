//! Visual Shader Node Graph Foundation (`ShaderNodeGraph`).
//!
//! Pure-Rust Cycles/EEVEE-style material node graph that compiles down to
//! `graph_engine::Material` PBR parameters for real-time viewport & path tracer evaluation.

use crate::material::Material;
use serde::{Deserialize, Serialize};

/// Node types supported in a material `ShaderNodeGraph`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShaderNodeKind {
    PrincipledBsdf {
        base_color: [f32; 4],
        metallic: f32,
        roughness: f32,
        emissive: f32,
        ior: f32,
        subsurface: f32,
        coat: f32,
    },
    MixShader {
        factor: f32,
    },
    ColorRamp {
        stops: Vec<(f32, [f32; 4])>,
    },
    Mapping {
        offset: [f32; 3],
        scale: [f32; 3],
    },
    TextureCoordinate,
    Fresnel {
        ior: f32,
    },
    Value(f32),
    Rgb([f32; 4]),
    MaterialOutput,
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

    pub fn link(&mut self, from_node: usize, from_socket: usize, to_node: usize, to_socket: usize) {
        self.links.retain(|l| !(l.to_node == to_node && l.to_socket == to_socket));
        self.links.push(ShaderLink {
            from_node,
            from_socket,
            to_node,
            to_socket,
        });
    }

    fn upstream_node(&self, to_node: usize, to_socket: usize) -> Option<usize> {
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
            ShaderNodeKind::Fresnel { ior } => Some(((*ior - 1.0) / (*ior + 1.0)).powi(2)),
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
                let fac = self
                    .upstream_node(node_idx, 0)
                    .and_then(|src| self.eval_float(src, depth + 1))
                    .unwrap_or(0.5)
                    .clamp(0.0, 1.0);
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
                ..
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
                Material {
                    name: self.name.clone(),
                    base_color: col,
                    metallic: met,
                    roughness: rough,
                    emissive: *emissive,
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
}
