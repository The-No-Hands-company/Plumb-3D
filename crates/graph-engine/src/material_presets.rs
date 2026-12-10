//! Built-in material preset library for the Shader Node Editor.
//!
//! Each `BuiltInPreset` maps to a named `ShaderNodeGraph` that can be loaded via
//! `MaterialPreset::build_graph()`.

use crate::shader_nodes::{ShaderNodeGraph, ShaderNodeKind};

/// A saved material preset (name + serialisable graph).
#[derive(Debug, Clone)]
pub struct MaterialPreset {
    pub name: String,
    pub graph: ShaderNodeGraph,
}

/// Named built-in presets shipped with Plumb Modeler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInPreset {
    Chrome,
    Gold,
    RoughPlastic,
    MatteClay,
    Rubber,
    Glass,
    EmissionLight,
    SkinSss,
    Marble,
    Velvet,
}

impl BuiltInPreset {
    pub const ALL: &'static [Self] = &[
        Self::Chrome,
        Self::Gold,
        Self::RoughPlastic,
        Self::MatteClay,
        Self::Rubber,
        Self::Glass,
        Self::EmissionLight,
        Self::SkinSss,
        Self::Marble,
        Self::Velvet,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Chrome => "Chrome",
            Self::Gold => "Gold",
            Self::RoughPlastic => "Rough Plastic",
            Self::MatteClay => "Matte Clay",
            Self::Rubber => "Rubber",
            Self::Glass => "Glass",
            Self::EmissionLight => "Emission Light",
            Self::SkinSss => "Skin (SSS)",
            Self::Marble => "Marble",
            Self::Velvet => "Velvet",
        }
    }

    /// Builds the full `ShaderNodeGraph` for this preset.
    #[must_use]
    pub fn build_graph(self) -> ShaderNodeGraph {
        match self {
            Self::Chrome => preset_chrome(),
            Self::Gold => preset_gold(),
            Self::RoughPlastic => preset_rough_plastic(),
            Self::MatteClay => preset_matte_clay(),
            Self::Rubber => preset_rubber(),
            Self::Glass => preset_glass(),
            Self::EmissionLight => preset_emission_light(),
            Self::SkinSss => preset_skin_sss(),
            Self::Marble => preset_marble(),
            Self::Velvet => preset_velvet(),
        }
    }
}

impl MaterialPreset {
    #[must_use]
    pub fn from_builtin(preset: BuiltInPreset) -> Self {
        Self {
            name: preset.label().to_string(),
            graph: preset.build_graph(),
        }
    }
}

// ─── Preset builders ─────────────────────────────────────────────────────────

fn principled_out(name: &str) -> (ShaderNodeGraph, usize, usize) {
    let mut g = ShaderNodeGraph::default();
    g.name = name.into();
    let bsdf = g.add_node(ShaderNodeKind::PrincipledBsdf {
        base_color: [0.8, 0.8, 0.8, 1.0],
        metallic: 0.0,
        roughness: 0.5,
        emissive: 0.0,
        ior: 1.45,
        subsurface: 0.0,
        coat: 0.0,
    });
    let out = g.add_node(ShaderNodeKind::MaterialOutput);
    g.output_node = Some(out);
    g.link(bsdf, 0, out, 0);
    (g, bsdf, out)
}

fn set_principled(g: &mut ShaderNodeGraph, bsdf: usize, patch: fn(&mut ShaderNodeKind)) {
    if let Some(node) = g.nodes.get_mut(bsdf) {
        patch(node);
    }
}

fn preset_chrome() -> ShaderNodeGraph {
    let (mut g, bsdf, _) = principled_out("Chrome");
    set_principled(&mut g, bsdf, |n| {
        if let ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } = n
        {
            *base_color = [0.95, 0.95, 0.95, 1.0];
            *metallic = 1.0;
            *roughness = 0.05;
        }
    });
    g
}

fn preset_gold() -> ShaderNodeGraph {
    let (mut g, bsdf, _) = principled_out("Gold");
    set_principled(&mut g, bsdf, |n| {
        if let ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } = n
        {
            *base_color = [1.0, 0.766, 0.336, 1.0];
            *metallic = 1.0;
            *roughness = 0.25;
        }
    });
    g
}

fn preset_rough_plastic() -> ShaderNodeGraph {
    let (mut g, bsdf, _) = principled_out("Rough Plastic");
    set_principled(&mut g, bsdf, |n| {
        if let ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } = n
        {
            *base_color = [0.2, 0.55, 0.85, 1.0];
            *metallic = 0.0;
            *roughness = 0.65;
        }
    });
    g
}

fn preset_matte_clay() -> ShaderNodeGraph {
    let (mut g, bsdf, _) = principled_out("Matte Clay");
    set_principled(&mut g, bsdf, |n| {
        if let ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } = n
        {
            *base_color = [0.73, 0.45, 0.35, 1.0];
            *metallic = 0.0;
            *roughness = 0.90;
        }
    });
    g
}

fn preset_rubber() -> ShaderNodeGraph {
    let (mut g, bsdf, _) = principled_out("Rubber");
    set_principled(&mut g, bsdf, |n| {
        if let ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } = n
        {
            *base_color = [0.08, 0.08, 0.08, 1.0];
            *metallic = 0.0;
            *roughness = 0.95;
        }
    });
    g
}

fn preset_glass() -> ShaderNodeGraph {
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
    g
}

fn preset_emission_light() -> ShaderNodeGraph {
    let mut g = ShaderNodeGraph::default();
    g.name = "Emission Light".into();
    let em = g.add_node(ShaderNodeKind::Emission {
        color: [1.0, 0.95, 0.8, 1.0],
        strength: 5.0,
    });
    let out = g.add_node(ShaderNodeKind::MaterialOutput);
    g.output_node = Some(out);
    g.link(em, 0, out, 0);
    g
}

fn preset_skin_sss() -> ShaderNodeGraph {
    let mut g = ShaderNodeGraph::default();
    g.name = "Skin (SSS)".into();
    let sss = g.add_node(ShaderNodeKind::SubsurfaceScattering {
        color: [0.9, 0.65, 0.5, 1.0],
        scale: 0.6,
        sharpness: 0.0,
    });
    let out = g.add_node(ShaderNodeKind::MaterialOutput);
    g.output_node = Some(out);
    g.link(sss, 0, out, 0);
    g
}

fn preset_marble() -> ShaderNodeGraph {
    let mut g = ShaderNodeGraph::default();
    g.name = "Marble".into();
    let noise = g.add_node(ShaderNodeKind::NoiseTexture {
        scale: 4.0,
        detail: 8.0,
        roughness: 0.5,
        distortion: 0.5,
    });
    let ramp = g.add_node(ShaderNodeKind::ColorRamp {
        stops: vec![
            (0.0, [0.05, 0.05, 0.05, 1.0]),
            (0.3, [0.7, 0.7, 0.72, 1.0]),
            (0.6, [0.95, 0.95, 0.96, 1.0]),
            (1.0, [1.0, 1.0, 1.0, 1.0]),
        ],
    });
    let bsdf = g.add_node(ShaderNodeKind::PrincipledBsdf {
        base_color: [0.95, 0.95, 0.95, 1.0],
        metallic: 0.0,
        roughness: 0.1,
        emissive: 0.0,
        ior: 1.65,
        subsurface: 0.0,
        coat: 0.5,
    });
    let out = g.add_node(ShaderNodeKind::MaterialOutput);
    g.output_node = Some(out);
    g.link(noise, 0, ramp, 0);
    g.link(ramp, 0, bsdf, 0);
    g.link(bsdf, 0, out, 0);
    g
}

fn preset_velvet() -> ShaderNodeGraph {
    let mut g = ShaderNodeGraph::default();
    g.name = "Velvet".into();
    let fresnel = g.add_node(ShaderNodeKind::Fresnel { ior: 1.35 });
    let glossy = g.add_node(ShaderNodeKind::GlossyBsdf {
        color: [0.42, 0.18, 0.55, 1.0],
        roughness: 0.95,
    });
    let diffuse = g.add_node(ShaderNodeKind::PrincipledBsdf {
        base_color: [0.42, 0.18, 0.55, 1.0],
        metallic: 0.0,
        roughness: 1.0,
        emissive: 0.0,
        ior: 1.45,
        subsurface: 0.0,
        coat: 0.0,
    });
    let mix = g.add_node(ShaderNodeKind::MixShader { factor: 0.3 });
    let out = g.add_node(ShaderNodeKind::MaterialOutput);
    g.output_node = Some(out);
    g.link(fresnel, 0, mix, 0);
    g.link(diffuse, 0, mix, 1);
    g.link(glossy, 0, mix, 2);
    g.link(mix, 0, out, 0);
    g
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_builtin_presets_should_compile_to_pbr_without_panic() {
        for &p in BuiltInPreset::ALL {
            let mat = p.build_graph().evaluate_to_pbr();
            assert!(
                mat.base_color.iter().all(|c| c.is_finite()),
                "{} produced non-finite base_color",
                p.label()
            );
        }
    }

    #[test]
    fn test_glass_preset_should_have_full_transmission() {
        let mat = BuiltInPreset::Glass.build_graph().evaluate_to_pbr();
        assert!((mat.transmission - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_marble_preset_should_be_flagged_as_procedural() {
        let g = BuiltInPreset::Marble.build_graph();
        assert!(g.is_procedural());
    }
}
