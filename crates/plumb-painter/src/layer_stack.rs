//! Multi-channel PBR layer stack and procedural PlumbWorld material generators.

use geo_kernel::{PaintChannel, PaintTexture};
use rayon::prelude::*;

/// Blend mode used when compositing a painter layer over the stack below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PainterBlendMode {
    #[default]
    Normal,
    Multiply,
    Add,
    Screen,
    Overlay,
}

impl PainterBlendMode {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Multiply,
        Self::Add,
        Self::Screen,
        Self::Overlay,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiply",
            Self::Add => "Add",
            Self::Screen => "Screen",
            Self::Overlay => "Overlay",
        }
    }
}

use crate::filter_stack::{evaluate_filter_stack, LayerFilterNode};
pub use crate::procedural_fills::ProceduralFillPreset;

/// One non-destructive PBR painting layer holding four aligned channel canvases
/// plus an optional grayscale paintable mask.
#[derive(Debug, Clone)]
pub struct PainterLayer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: PainterBlendMode,
    pub mask_enabled: bool,
    pub mask: Option<PaintTexture>,
    pub anchor_name: String,
    pub filters: Vec<LayerFilterNode>,
    pub albedo: PaintTexture,
    pub roughness: PaintTexture,
    pub metallic: PaintTexture,
    pub height: PaintTexture,
}

impl PainterLayer {
    /// Creates a new solid-filled layer at the given canvas dimensions.
    #[must_use]
    pub fn new(name: impl Into<String>, width: usize, height: usize, base_rgba: [u8; 4]) -> Self {
        Self {
            name: name.into(),
            visible: true,
            opacity: 1.0,
            blend_mode: PainterBlendMode::Normal,
            mask_enabled: true,
            mask: None,
            anchor_name: String::new(),
            filters: Vec::new(),
            albedo: PaintTexture::new(width, height, base_rgba),
            roughness: PaintTexture::new(width, height, [178, 178, 178, 255]),
            metallic: PaintTexture::new(width, height, [0, 0, 0, 255]),
            height: PaintTexture::new(width, height, [128, 128, 128, 255]),
        }
    }

    /// Creates a transparent overlay layer ready for brush strokes or wear masks.
    #[must_use]
    pub fn new_transparent(name: impl Into<String>, width: usize, height: usize) -> Self {
        let zero = [0, 0, 0, 0];
        Self {
            name: name.into(),
            visible: true,
            opacity: 1.0,
            blend_mode: PainterBlendMode::Normal,
            mask_enabled: true,
            mask: None,
            anchor_name: String::new(),
            filters: Vec::new(),
            albedo: PaintTexture::new(width, height, zero),
            roughness: PaintTexture::new(width, height, zero),
            metallic: PaintTexture::new(width, height, zero),
            height: PaintTexture::new(width, height, zero),
        }
    }

    /// Adds or resets a grayscale mask (`255` = Reveal All, `0` = Hide All).
    pub fn enable_mask(&mut self, initial_value: u8) {
        self.mask = Some(PaintTexture::new(
            self.albedo.width,
            self.albedo.height,
            [initial_value, initial_value, initial_value, 255],
        ));
        self.mask_enabled = true;
    }

    /// Removes the mask from this layer so all pixels show unconditionally.
    pub fn remove_mask(&mut self) {
        self.mask = None;
        self.mask_enabled = true;
    }

    /// Inverts the active grayscale mask in place.
    pub fn invert_mask(&mut self) {
        let Some(mask) = self.mask.as_mut() else {
            return;
        };
        for px in &mut mask.data {
            let inv = 255 - px[0];
            *px = [inv, inv, inv, 255];
        }
    }

    /// Returns a shared reference to the requested PBR channel canvas.
    #[must_use]
    pub fn channel(&self, channel: PaintChannel) -> &PaintTexture {
        match channel {
            PaintChannel::Albedo => &self.albedo,
            PaintChannel::Roughness => &self.roughness,
            PaintChannel::Metallic => &self.metallic,
            PaintChannel::Height => &self.height,
        }
    }

    /// Returns a mutable reference to the requested PBR channel canvas.
    pub fn channel_mut(&mut self, channel: PaintChannel) -> &mut PaintTexture {
        match channel {
            PaintChannel::Albedo => &mut self.albedo,
            PaintChannel::Roughness => &mut self.roughness,
            PaintChannel::Metallic => &mut self.metallic,
            PaintChannel::Height => &mut self.height,
        }
    }

    /// Populates all four channels using a deterministic procedural prop preset.
    pub fn apply_procedural_fill(&mut self, preset: ProceduralFillPreset) {
        crate::procedural_fills::apply_procedural_fill(self, preset);
    }
}

/// Flattened PBR channel set produced by compositing a [`LayerStack`].
#[derive(Debug, Clone)]
pub struct CompositePbrMaps {
    pub albedo: PaintTexture,
    pub roughness: PaintTexture,
    pub metallic: PaintTexture,
    pub height: PaintTexture,
}

/// Ordered bottom-to-top stack of non-destructive PBR painting layers.
#[derive(Debug, Clone)]
pub struct LayerStack {
    pub width: usize,
    pub height: usize,
    pub active_index: usize,
    pub layers: Vec<PainterLayer>,
    pub revision: u64,
}

impl LayerStack {
    /// Creates a new layer stack initialized with a warm oak base layer.
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        let safe_w = width.max(64);
        let safe_h = height.max(64);
        let mut base = PainterLayer::new("Base Wood", safe_w, safe_h, [145, 102, 68, 255]);
        base.apply_procedural_fill(ProceduralFillPreset::OakWoodGrain);
        Self {
            width: safe_w,
            height: safe_h,
            active_index: 0,
            layers: vec![base],
            revision: 1,
        }
    }

    pub fn active_layer_mut(&mut self) -> Option<&mut PainterLayer> {
        self.layers.get_mut(self.active_index)
    }

    pub fn mark_dirty(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Returns all non-empty anchor point names currently published in the layer stack.
    #[must_use]
    pub fn anchor_names(&self) -> Vec<String> {
        self.layers
            .iter()
            .filter_map(|l| {
                let name = l.anchor_name.trim();
                if name.is_empty() {
                    None
                } else {
                    Some(name.to_string())
                }
            })
            .collect()
    }

    /// Copies the mask (or height channel if unmasked) from the named anchor layer into the active layer's mask.
    pub fn copy_anchor_to_active_mask(&mut self, anchor_name: &str) -> bool {
        let trimmed = anchor_name.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Some(src_tex) = self
            .layers
            .iter()
            .find(|l| l.anchor_name.trim() == trimmed)
            .map(|l| l.mask.clone().unwrap_or_else(|| l.height.clone()))
        else {
            return false;
        };
        let Some(active) = self.active_layer_mut() else {
            return false;
        };
        active.mask = Some(src_tex);
        active.mask_enabled = true;
        self.mark_dirty();
        true
    }

    pub fn add_layer(&mut self, name: impl Into<String>) {
        let layer = PainterLayer::new_transparent(name, self.width, self.height);
        self.layers.push(layer);
        self.active_index = self.layers.len().saturating_sub(1);
        self.mark_dirty();
    }

    pub fn duplicate_active_layer(&mut self) {
        let Some(orig) = self.layers.get(self.active_index).cloned() else {
            return;
        };
        let mut copy = orig;
        copy.name = format!("{} Copy", copy.name);
        let insert_at = (self.active_index + 1).min(self.layers.len());
        self.layers.insert(insert_at, copy);
        self.active_index = insert_at;
        self.mark_dirty();
    }

    pub fn remove_active_layer(&mut self) -> bool {
        if self.layers.len() <= 1 || self.active_index >= self.layers.len() {
            return false;
        }
        self.layers.remove(self.active_index);
        self.active_index = self.active_index.min(self.layers.len().saturating_sub(1));
        self.mark_dirty();
        true
    }

    pub fn move_active_up(&mut self) -> bool {
        if self.active_index + 1 >= self.layers.len() {
            return false;
        }
        self.layers.swap(self.active_index, self.active_index + 1);
        self.active_index += 1;
        self.mark_dirty();
        true
    }

    pub fn move_active_down(&mut self) -> bool {
        if self.active_index == 0 || self.layers.is_empty() {
            return false;
        }
        self.layers.swap(self.active_index, self.active_index - 1);
        self.active_index -= 1;
        self.mark_dirty();
        true
    }

    /// Flattens a single PBR channel across all visible layers from bottom to top.
    #[must_use]
    pub fn composite_channel(&self, channel: PaintChannel) -> PaintTexture {
        let base_fill = match channel {
            PaintChannel::Albedo => [200, 200, 200, 255],
            PaintChannel::Roughness => [178, 178, 178, 255],
            PaintChannel::Metallic => [0, 0, 0, 255],
            PaintChannel::Height => [128, 128, 128, 255],
        };
        let mut out = PaintTexture::new(self.width, self.height, base_fill);
        for layer in &self.layers {
            if !layer.visible || layer.opacity <= 0.001 {
                continue;
            }
            let raw_src = layer.channel(channel);
            let filtered_storage;
            let src = if layer.filters.iter().any(|f| f.enabled) {
                filtered_storage = evaluate_filter_stack(raw_src, &layer.filters);
                &filtered_storage
            } else {
                raw_src
            };
            let mask_ref = if layer.mask_enabled {
                layer.mask.as_ref()
            } else {
                None
            };
            let len = out.data.len().min(src.data.len());
            let opacity = layer.opacity;
            let mode = layer.blend_mode;
            out.data[..len]
                .par_iter_mut()
                .enumerate()
                .for_each(|(i, dst)| {
                    let mask_factor = mask_ref
                        .and_then(|m| m.data.get(i))
                        .map_or(1.0, |p| p[0] as f32 / 255.0);
                    *dst = blend_rgba(*dst, src.data[i], opacity * mask_factor, mode);
                });
        }
        out
    }

    /// Flattens all four PBR channels into a [`CompositePbrMaps`] bundle.
    #[must_use]
    pub fn composite_all(&self) -> CompositePbrMaps {
        CompositePbrMaps {
            albedo: self.composite_channel(PaintChannel::Albedo),
            roughness: self.composite_channel(PaintChannel::Roughness),
            metallic: self.composite_channel(PaintChannel::Metallic),
            height: self.composite_channel(PaintChannel::Height),
        }
    }
}

fn blend_rgba(dst: [u8; 4], src: [u8; 4], opacity: f32, mode: PainterBlendMode) -> [u8; 4] {
    let alpha = (opacity.clamp(0.0, 1.0) * (src[3] as f32 / 255.0)).clamp(0.0, 1.0);
    if alpha <= 0.001 {
        return dst;
    }
    let mut out = [0u8; 4];
    for c in 0..3 {
        let d = dst[c] as f32 / 255.0;
        let s = src[c] as f32 / 255.0;
        let blended = match mode {
            PainterBlendMode::Normal => s,
            PainterBlendMode::Multiply => d * s,
            PainterBlendMode::Add => (d + s).min(1.0),
            PainterBlendMode::Screen => 1.0 - (1.0 - d) * (1.0 - s),
            PainterBlendMode::Overlay => {
                if d < 0.5 {
                    2.0 * d * s
                } else {
                    1.0 - 2.0 * (1.0 - d) * (1.0 - s)
                }
            }
        };
        let mixed = d + (blended - d) * alpha;
        out[c] = (mixed.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out[3] = 255;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_stack_when_compositing_should_respect_visibility_and_opacity() {
        let mut stack = LayerStack::new(64, 64);
        stack.layers[0].albedo.clear([100, 100, 100, 255]);
        stack.add_layer("Top");
        if let Some(top) = stack.active_layer_mut() {
            top.albedo.clear([200, 200, 200, 255]);
            top.opacity = 0.5;
        }
        let mixed = stack.composite_channel(PaintChannel::Albedo);
        assert_eq!(mixed.get_pixel(0, 0)[0], 150);

        if let Some(top) = stack.active_layer_mut() {
            top.visible = false;
        }
        let hidden = stack.composite_channel(PaintChannel::Albedo);
        assert_eq!(hidden.get_pixel(0, 0)[0], 100);
    }

    #[test]
    fn test_procedural_fill_when_applied_should_populate_non_uniform_pixels() {
        let mut layer = PainterLayer::new_transparent("Wood", 64, 64);
        layer.apply_procedural_fill(ProceduralFillPreset::OakWoodGrain);
        let p0 = layer.albedo.get_pixel(0, 0);
        let p1 = layer.albedo.get_pixel(17, 31);
        assert_eq!(p0[3], 255);
        assert_ne!(p0, p1);
    }

    #[test]
    fn test_anchor_point_when_copied_should_populate_active_layer_mask() {
        let mut stack = LayerStack::new(32, 32);
        stack.layers[0].anchor_name = "scratches".to_string();
        stack.layers[0].enable_mask(180);
        stack.add_layer("Rust");
        assert!(stack.copy_anchor_to_active_mask("scratches"));
        let mask = stack.layers[1].mask.as_ref().expect("mask should exist");
        assert_eq!(mask.get_pixel(4, 4)[0], 180);
    }
}
