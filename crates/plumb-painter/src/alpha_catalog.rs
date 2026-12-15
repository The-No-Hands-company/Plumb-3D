//! Procedural 120-item Brush Alpha library (`Organic`, `Grunge`, `Fabric`, `Geometric`, `Cracks`, `Ornate`).

use crate::brush_alphas::CustomAlphaImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlphaCategory {
    Organic,
    Grunge,
    Fabric,
    Geometric,
    Cracks,
    Ornate,
}

impl AlphaCategory {
    pub const ALL: [Self; 6] = [
        Self::Organic,
        Self::Grunge,
        Self::Fabric,
        Self::Geometric,
        Self::Cracks,
        Self::Ornate,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Organic => "Organic",
            Self::Grunge => "Grunge",
            Self::Fabric => "Fabric",
            Self::Geometric => "Geometric",
            Self::Cracks => "Cracks",
            Self::Ornate => "Ornate",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CatalogAlpha {
    pub id: usize,
    pub name: String,
    pub category: AlphaCategory,
    pub variant: usize,
    pub seed: u32,
}

/// Builds a deterministic 120-item procedural brush alpha catalog (20 per category).
#[must_use]
pub fn build_alpha_catalog() -> Vec<CatalogAlpha> {
    let prefixes = [
        (AlphaCategory::Organic, ["Pores", "Skin", "Bark", "Moss", "Scale"]),
        (AlphaCategory::Grunge, ["Splatter", "Sponged", "Dust", "Stain", "Soot"]),
        (AlphaCategory::Fabric, ["Linen", "Twill", "Canvas", "Knit", "Burlap"]),
        (AlphaCategory::Geometric, ["Hex", "Grid", "Diamond", "Chevron", "Dots"]),
        (AlphaCategory::Cracks, ["Fracture", "Scratch", "Fissure", "Chip", "Split"]),
        (AlphaCategory::Ornate, ["Filigree", "RuneRing", "Rosette", "Scroll", "Crest"]),
    ];
    let suffixes = ["Fine", "Medium", "Coarse", "Dense"];

    let mut out = Vec::with_capacity(120);
    let mut id = 0usize;
    for (cat, names) in prefixes {
        for (ni, base) in names.iter().enumerate() {
            for (si, suf) in suffixes.iter().enumerate() {
                let variant = ni * 4 + si;
                out.push(CatalogAlpha {
                    id,
                    name: format!("{base} {suf}"),
                    category: cat,
                    variant,
                    seed: (id as u32).wrapping_mul(747_796_405).wrapping_add(28913),
                });
                id += 1;
            }
        }
    }
    out
}

/// Generates a `size x size` [`CustomAlphaImage`] ready for 2D/3D brush stamping.
#[must_use]
pub fn generate_alpha_image(item: &CatalogAlpha, size: usize) -> CustomAlphaImage {
    let s = size.max(16);
    let mut data = Vec::with_capacity(s * s);
    let freq = 2.0 + (item.variant % 5) as f32 * 1.4;
    for y in 0..s {
        let ny = (y as f32 / (s - 1) as f32) * 2.0 - 1.0;
        for x in 0..s {
            let nx = (x as f32 / (s - 1) as f32) * 2.0 - 1.0;
            let val = eval_alpha_pixel(item.category, item.seed, freq, nx, ny);
            data.push(val.clamp(0.0, 1.0));
        }
    }
    CustomAlphaImage {
        label: item.name.clone(),
        width: s,
        height: s,
        data,
    }
}

/// Renders an RGBA8 thumbnail of `item` for the Asset Shelf.
#[must_use]
pub fn render_alpha_thumbnail(item: &CatalogAlpha, size: usize) -> Vec<u8> {
    let img = generate_alpha_image(item, size);
    let mut rgba = Vec::with_capacity(img.data.len() * 4);
    for a in img.data {
        let v = (a * 255.0).clamp(0.0, 255.0) as u8;
        rgba.extend_from_slice(&[v, v, v, 255]);
    }
    rgba
}

fn eval_alpha_pixel(cat: AlphaCategory, seed: u32, freq: f32, nx: f32, ny: f32) -> f32 {
    let r = (nx * nx + ny * ny).sqrt();
    if r >= 1.0 {
        return 0.0;
    }
    let falloff = (1.0 - r * r).powf(1.2);
    let n = hash_noise(nx * freq, ny * freq, seed);
    let pattern = match cat {
        AlphaCategory::Organic => {
            let ridge = (nx * freq * 2.0 + n * 3.0).sin().abs();
            (0.4 + 0.6 * n) * (0.5 + 0.5 * ridge)
        }
        AlphaCategory::Grunge => {
            let speck = hash_noise(nx * freq * 2.7, ny * freq * 2.7, seed ^ 0x9E37_79B9);
            if speck > 0.42 {
                ((speck - 0.42) * 1.72).min(1.0)
            } else {
                0.08 * n
            }
        }
        AlphaCategory::Fabric => {
            let wx = (nx * freq * 6.0).sin().abs();
            let wy = (ny * freq * 6.0).sin().abs();
            (wx.max(wy) * 0.85 + n * 0.15).clamp(0.0, 1.0)
        }
        AlphaCategory::Geometric => {
            let gx = ((nx * freq * 2.5).fract() - 0.5).abs();
            let gy = ((ny * freq * 2.5).fract() - 0.5).abs();
            let d = (gx + gy).min(1.0);
            if d < 0.42 { 1.0 } else { 0.1 }
        }
        AlphaCategory::Cracks => {
            let ang = ny.atan2(nx);
            let branch = (ang * (4.0 + (seed % 5) as f32) + n * 2.5).sin().abs();
            if branch < 0.16 { 1.0 } else { 0.0 }
        }
        AlphaCategory::Ornate => {
            let ang = ny.atan2(nx);
            let petals = (ang * (6.0 + (seed % 4) as f32)).cos().abs();
            let ring = ((r * 5.0).sin()).abs();
            (petals * 0.65 + ring * 0.35).clamp(0.0, 1.0)
        }
    };
    (pattern * falloff).clamp(0.0, 1.0)
}

fn hash_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let h = |px: i32, py: i32| -> f32 {
        let mut n = (px.wrapping_mul(374_761_393))
            .wrapping_add(py.wrapping_mul(668_265_263))
            .wrapping_add(seed as i32);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) as u32 as f32) / u32::MAX as f32
    };
    let a = h(ix, iy);
    let b = h(ix + 1, iy);
    let c = h(ix, iy + 1);
    let d = h(ix + 1, iy + 1);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alpha_catalog_should_contain_120_alphas_with_valid_pixels() {
        let cat = build_alpha_catalog();
        assert_eq!(cat.len(), 120);
        let img = generate_alpha_image(&cat[15], 32);
        assert_eq!(img.data.len(), 32 * 32);
        assert!(img.data.iter().any(|&v| v > 0.1));
    }
}
