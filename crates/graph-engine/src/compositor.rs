use serde::{Deserialize, Serialize};

// ── Node kinds ────────────────────────────────────────────────────────────────

/// All compositor node types (Blender Compositor parity set).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CompositorNodeKind {
    // ── Inputs ──────────────────────────────────────────────────
    RenderLayers { scene_name: String },
    Image { path: String },
    Value { value: f32 },
    Rgb { color: [f32; 4] },
    // ── Outputs ─────────────────────────────────────────────────
    Composite,
    Viewer,
    // ── Color ───────────────────────────────────────────────────
    AlphaOver { factor: f32, convert_premul: bool },
    Mix { blend_mode: CompBlendMode, factor: f32, clamp: bool },
    ColorBalance { lift: [f32; 3], gamma: [f32; 3], gain: [f32; 3] },
    HueSatValue { hue: f32, saturation: f32, value: f32 },
    BrightContrast { bright: f32, contrast: f32 },
    GammaCorrect { gamma: f32 },
    Exposure { exposure: f32 },
    Invert { channels: CompChannel },
    ColorCurves,
    // ── Filter ──────────────────────────────────────────────────
    Blur { size_x: f32, size_y: f32, filter_type: BlurFilter },
    Glare { glare_type: GlareType, threshold: f32, mix: f32, size: u32 },
    Despeckle { threshold: f32, neighbor: f32 },
    Sharpen { strength: f32 },
    // ── Distort ─────────────────────────────────────────────────
    LensDist { distort: f32, dispersion: f32 },
    Crop { left: u32, right: u32, top: u32, bottom: u32 },
    Flip { axis: FlipAxis },
    // ── Converter ───────────────────────────────────────────────
    SetAlpha { mode: SetAlphaMode },
    SeparateRgba,
    CombineRgba,
    SeparateHsva,
    CombineHsva,
    Vignette { amount: f32, midpoint: f32 },
    FilmGrain { strength: f32, size: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompBlendMode {
    Mix, Add, Subtract, Multiply, Screen, Overlay, Dodge, Burn,
    HardLight, SoftLight, Difference, Darken, Lighten, Hue, Saturation,
    Color, Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompChannel { All, R, G, B, A }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlurFilter { Box, Gaussian, Tent, Quadratic, Cubic }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlareType { GhostStreaks, Streaks, Fog, SimpleStars }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlipAxis { X, Y, XY }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetAlphaMode { ApplyMask, ReplaceAlpha }

// ── Graph ─────────────────────────────────────────────────────────────────────

/// A node in the compositor graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositorNode {
    pub id: u32,
    pub kind: CompositorNodeKind,
    /// Canvas position for the UI [x, y].
    pub pos: [f32; 2],
    pub is_muted: bool,
}

/// A connection from one node's output port to another's input port.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CompositorLink {
    pub from_node: u32,
    pub from_port: u8,
    pub to_node: u32,
    pub to_port: u8,
}

/// The compositor node graph attached to a scene or render result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositorGraph {
    pub nodes: Vec<CompositorNode>,
    pub links: Vec<CompositorLink>,
    next_id: u32,
    pub is_active: bool,
    pub use_render_size: bool,
}

impl Default for CompositorGraph {
    fn default() -> Self {
        let mut g = Self {
            nodes: Vec::new(),
            links: Vec::new(),
            next_id: 1,
            is_active: false,
            use_render_size: true,
        };
        // Default graph: RenderLayers → Composite
        let rl = g.add_node(
            CompositorNodeKind::RenderLayers { scene_name: "Scene".into() },
            [80.0, 200.0],
        );
        let comp = g.add_node(CompositorNodeKind::Composite, [400.0, 200.0]);
        g.links.push(CompositorLink { from_node: rl, from_port: 0, to_node: comp, to_port: 0 });
        g
    }
}

impl CompositorGraph {
    pub fn add_node(&mut self, kind: CompositorNodeKind, pos: [f32; 2]) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.nodes.push(CompositorNode { id, kind, pos, is_muted: false });
        id
    }

    pub fn remove_node(&mut self, id: u32) {
        self.nodes.retain(|n| n.id != id);
        self.links.retain(|l| l.from_node != id && l.to_node != id);
    }

    pub fn add_link(&mut self, link: CompositorLink) {
        // Remove existing link to the same input port before adding
        self.links.retain(|l| !(l.to_node == link.to_node && l.to_port == link.to_port));
        self.links.push(link);
    }

    /// Returns the display name for a node kind.
    #[must_use]
    pub fn node_display_name(kind: &CompositorNodeKind) -> &'static str {
        match kind {
            CompositorNodeKind::RenderLayers { .. } => "Render Layers",
            CompositorNodeKind::Image { .. } => "Image",
            CompositorNodeKind::Value { .. } => "Value",
            CompositorNodeKind::Rgb { .. } => "RGB",
            CompositorNodeKind::Composite => "Composite",
            CompositorNodeKind::Viewer => "Viewer",
            CompositorNodeKind::AlphaOver { .. } => "Alpha Over",
            CompositorNodeKind::Mix { .. } => "Mix",
            CompositorNodeKind::ColorBalance { .. } => "Color Balance",
            CompositorNodeKind::HueSatValue { .. } => "Hue/Sat/Value",
            CompositorNodeKind::BrightContrast { .. } => "Bright/Contrast",
            CompositorNodeKind::GammaCorrect { .. } => "Gamma",
            CompositorNodeKind::Exposure { .. } => "Exposure",
            CompositorNodeKind::Invert { .. } => "Invert",
            CompositorNodeKind::ColorCurves => "Color Curves",
            CompositorNodeKind::Blur { .. } => "Blur",
            CompositorNodeKind::Glare { .. } => "Glare",
            CompositorNodeKind::Despeckle { .. } => "Despeckle",
            CompositorNodeKind::Sharpen { .. } => "Sharpen",
            CompositorNodeKind::LensDist { .. } => "Lens Distortion",
            CompositorNodeKind::Crop { .. } => "Crop",
            CompositorNodeKind::Flip { .. } => "Flip",
            CompositorNodeKind::SetAlpha { .. } => "Set Alpha",
            CompositorNodeKind::SeparateRgba => "Separate RGBA",
            CompositorNodeKind::CombineRgba => "Combine RGBA",
            CompositorNodeKind::SeparateHsva => "Separate HSVA",
            CompositorNodeKind::CombineHsva => "Combine HSVA",
            CompositorNodeKind::Vignette { .. } => "Vignette",
            CompositorNodeKind::FilmGrain { .. } => "Film Grain",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compositor_default_graph_has_two_nodes() {
        let g = CompositorGraph::default();
        assert_eq!(g.nodes.len(), 2);
        assert_eq!(g.links.len(), 1);
    }

    #[test]
    fn test_compositor_add_remove_node() {
        let mut g = CompositorGraph::default();
        let blur_id = g.add_node(CompositorNodeKind::Blur { size_x: 2.0, size_y: 2.0, filter_type: BlurFilter::Gaussian }, [200.0, 200.0]);
        assert_eq!(g.nodes.len(), 3);
        g.remove_node(blur_id);
        assert_eq!(g.nodes.len(), 2);
    }
}
