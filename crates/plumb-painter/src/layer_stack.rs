//! Multi-channel PBR layer stack and procedural PlumbWorld material generators.

use geo_kernel::{PaintChannel, PaintTexture};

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

/// Deterministic procedural fill presets tailored for fantasy RPG props.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProceduralFillPreset {
    OakWoodGrain,
    DarkBark,
    AgedIron,
    EdgeWear,
    CreviceDirt,
    MossAndRust,
}

impl ProceduralFillPreset {
    pub const ALL: [Self; 6] = [
        Self::OakWoodGrain,
        Self::DarkBark,
        Self::AgedIron,
        Self::EdgeWear,
        Self::CreviceDirt,
        Self::MossAndRust,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OakWoodGrain => "Oak Wood Grain",
            Self::DarkBark => "Dark Bark",
            Self::AgedIron => "Aged Iron",
            Self::EdgeWear => "Edge Wear",
            Self::CreviceDirt => "Crevice Dirt",
            Self::MossAndRust => "Moss & Rust",
        }
    }
}

/// One non-destructive PBR painting layer holding four aligned channel canvases.
#[derive(Debug, Clone)]
pub struct PainterLayer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: PainterBlendMode,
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
            albedo: PaintTexture::new(width, height, zero),
            roughness: PaintTexture::new(width, height, zero),
            metallic: PaintTexture::new(width, height, zero),
            height: PaintTexture::new(width, height, zero),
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
        let w = self.albedo.width;
        let h = self.albedo.height;
        if w == 0 || h == 0 {
            return;
        }
        let inv_w = 1.0 / w as f32;
        let inv_h = 1.0 / h as f32;
        for y in 0..h {
            let v = y as f32 * inv_h;
            for x in 0..w {
                let u = x as f32 * inv_w;
                let idx = y * w + x;
                let (a, r, m, ht) = sample_procedural_preset(preset, u, v);
                self.albedo.data[idx] = a;
                self.roughness.data[idx] = r;
                self.metallic.data[idx] = m;
                self.height.data[idx] = ht;
            }
        }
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
            let src = layer.channel(channel);
            let len = out.data.len().min(src.data.len());
            for i in 0..len {
                out.data[i] = blend_rgba(out.data[i], src.data[i], layer.opacity, layer.blend_mode);
            }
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

fn hash2(x: i32, y: i32) -> f32 {
    let n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    let n = n ^ (n >> 16);
    (n as u32) as f32 / (u32::MAX as f32)
}

fn value_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let n00 = hash2(ix, iy);
    let n10 = hash2(ix + 1, iy);
    let n01 = hash2(ix, iy + 1);
    let n11 = hash2(ix + 1, iy + 1);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

fn fbm(x: f32, y: f32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    for _ in 0..4 {
        sum += amp * value_noise(x * freq, y * freq);
        freq *= 2.03;
        amp *= 0.5;
    }
    sum
}

fn to_gray_rgba(v: f32, a: u8) -> [u8; 4] {
    let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [b, b, b, a]
}

fn lerp_rgb(c0: [f32; 3], c1: [f32; 3], t: f32, a: u8) -> [u8; 4] {
    let k = t.clamp(0.0, 1.0);
    [
        ((c0[0] + (c1[0] - c0[0]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((c0[1] + (c1[1] - c0[1]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((c0[2] + (c1[2] - c0[2]) * k).clamp(0.0, 1.0) * 255.0).round() as u8,
        a,
    ]
}

fn sample_procedural_preset(
    preset: ProceduralFillPreset,
    u: f32,
    v: f32,
) -> ([u8; 4], [u8; 4], [u8; 4], [u8; 4]) {
    match preset {
        ProceduralFillPreset::OakWoodGrain => {
            let warp = fbm(u * 4.0, v * 12.0);
            let rings = ((v * 22.0 + warp * 5.0).sin() * 0.5 + 0.5).powf(0.8);
            let fibers = value_noise(u * 90.0, v * 12.0);
            let t = (rings * 0.72 + fibers * 0.28).clamp(0.0, 1.0);
            (
                lerp_rgb([0.33, 0.21, 0.12], [0.64, 0.45, 0.28], t, 255),
                to_gray_rgba(0.55 + (1.0 - t) * 0.30, 255),
                to_gray_rgba(0.0, 255),
                to_gray_rgba(0.35 + t * 0.35, 255),
            )
        }
        ProceduralFillPreset::DarkBark => {
            let ridge = fbm(u * 24.0, v * 6.0);
            let cracks = (ridge - 0.35).clamp(0.0, 1.0) / 0.65;
            (
                lerp_rgb([0.14, 0.10, 0.08], [0.36, 0.27, 0.20], cracks, 255),
                to_gray_rgba(0.82 + (1.0 - cracks) * 0.14, 255),
                to_gray_rgba(0.0, 255),
                to_gray_rgba(cracks, 255),
            )
        }
        ProceduralFillPreset::AgedIron => {
            let n = fbm(u * 14.0, v * 14.0);
            let patina = (n - 0.52).max(0.0) * 1.6;
            (
                lerp_rgb([0.24, 0.25, 0.27], [0.46, 0.31, 0.22], patina, 255),
                to_gray_rgba(0.36 + patina * 0.48, 255),
                to_gray_rgba((0.92 - patina * 0.65).max(0.1), 255),
                to_gray_rgba(0.45 + n * 0.2, 255),
            )
        }
        ProceduralFillPreset::EdgeWear => {
            let edge_u = u.min(1.0 - u) * 2.0;
            let edge_v = v.min(1.0 - v) * 2.0;
            let edge = 1.0 - (edge_u.min(edge_v) / 0.18).clamp(0.0, 1.0);
            let chip = fbm(u * 32.0, v * 32.0);
            let mask = (edge * 1.25 - (1.0 - chip) * 0.55).clamp(0.0, 1.0);
            let alpha = (mask * 230.0).round() as u8;
            (
                [215, 204, 185, alpha],
                to_gray_rgba(0.38, alpha),
                to_gray_rgba(0.25, alpha),
                to_gray_rgba(0.62, alpha),
            )
        }
        ProceduralFillPreset::CreviceDirt => {
            let edge_u = u.min(1.0 - u) * 2.0;
            let edge_v = v.min(1.0 - v) * 2.0;
            let border = 1.0 - (edge_u.min(edge_v) / 0.28).clamp(0.0, 1.0);
            let grime = fbm(u * 18.0, v * 18.0);
            let mask = (border * 0.8 + grime * 0.45 - 0.30).clamp(0.0, 1.0);
            let alpha = (mask * 215.0).round() as u8;
            (
                [52, 42, 32, alpha],
                to_gray_rgba(0.92, alpha),
                to_gray_rgba(0.0, alpha),
                to_gray_rgba(0.42, alpha),
            )
        }
        ProceduralFillPreset::MossAndRust => {
            let blotch = fbm(u * 10.0, v * 10.0);
            let mask = ((blotch - 0.42) * 2.6).clamp(0.0, 1.0);
            let alpha = (mask * 225.0).round() as u8;
            let color = if v > 0.5 {
                lerp_rgb([0.22, 0.30, 0.14], [0.38, 0.48, 0.20], blotch, alpha)
            } else {
                lerp_rgb([0.38, 0.18, 0.09], [0.58, 0.28, 0.12], blotch, alpha)
            };
            (
                color,
                to_gray_rgba(0.88, alpha),
                to_gray_rgba(0.0, alpha),
                to_gray_rgba(0.55 + mask * 0.25, alpha),
            )
        }
    }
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
}
