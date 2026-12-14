//! Massive procedural PBR Material Library (`3,150+` calibrated materials across 7 categories).

use geo_kernel::PaintTexture;
use rayon::prelude::*;

use crate::layer_stack::PainterLayer;

/// Top-level material category for filtering the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialCategory {
    Wood,
    Metal,
    Stone,
    Fabric,
    Nature,
    Ceramic,
    Arcane,
}

impl MaterialCategory {
    pub const ALL: [Self; 7] = [
        Self::Wood,
        Self::Metal,
        Self::Stone,
        Self::Fabric,
        Self::Nature,
        Self::Ceramic,
        Self::Arcane,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wood => "Wood",
            Self::Metal => "Metal",
            Self::Stone => "Stone",
            Self::Fabric => "Fabric",
            Self::Nature => "Nature",
            Self::Ceramic => "Ceramic",
            Self::Arcane => "Arcane",
        }
    }
}

/// One calibrated PBR material entry in the library.
#[derive(Debug, Clone)]
pub struct CatalogMaterial {
    pub id: usize,
    pub name: String,
    pub category: MaterialCategory,
    pub base_rgba: [u8; 4],
    pub roughness: u8,
    pub metallic: u8,
    pub height: u8,
    pub emissive: Option<[u8; 3]>,
    pub grain_amp: f32,
}

struct BaseSpec {
    category: MaterialCategory,
    name: &'static str,
    rgb: [u8; 3],
    rough: u8,
    metal: u8,
    emissive: Option<[u8; 3]>,
    grain: f32,
}

const BASES: &[BaseSpec] = &[
    // Wood (15)
    BaseSpec { category: MaterialCategory::Wood, name: "Oak", rgb: [134, 88, 52], rough: 185, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Wood, name: "Pine", rgb: [188, 146, 94], rough: 175, metal: 0, emissive: None, grain: 0.25 },
    BaseSpec { category: MaterialCategory::Wood, name: "Walnut", rgb: [82, 54, 36], rough: 165, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Wood, name: "Birch", rgb: [214, 188, 144], rough: 170, metal: 0, emissive: None, grain: 0.20 },
    BaseSpec { category: MaterialCategory::Wood, name: "Ebony", rgb: [38, 32, 30], rough: 140, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Wood, name: "Mahogany", rgb: [118, 46, 34], rough: 150, metal: 0, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Wood, name: "Cedar", rgb: [152, 84, 54], rough: 190, metal: 0, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Wood, name: "Ash", rgb: [176, 156, 124], rough: 180, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Wood, name: "Driftwood", rgb: [148, 138, 126], rough: 220, metal: 0, emissive: None, grain: 0.34 },
    BaseSpec { category: MaterialCategory::Wood, name: "Teak", rgb: [142, 98, 52], rough: 160, metal: 0, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Wood, name: "Redwood", rgb: [128, 56, 38], rough: 182, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Wood, name: "Bamboo", rgb: [196, 174, 108], rough: 148, metal: 0, emissive: None, grain: 0.20 },
    BaseSpec { category: MaterialCategory::Wood, name: "Willow", rgb: [164, 148, 112], rough: 188, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Wood, name: "Charred Timber", rgb: [32, 28, 26], rough: 235, metal: 0, emissive: None, grain: 0.38 },
    BaseSpec { category: MaterialCategory::Wood, name: "Elven Heartwood", rgb: [162, 134, 104], rough: 138, metal: 0, emissive: None, grain: 0.22 },
    // Metal (15)
    BaseSpec { category: MaterialCategory::Metal, name: "Forged Iron", rgb: [98, 102, 110], rough: 112, metal: 242, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Metal, name: "Brushed Steel", rgb: [168, 174, 182], rough: 78, metal: 250, emissive: None, grain: 0.16 },
    BaseSpec { category: MaterialCategory::Metal, name: "Chrome", rgb: [224, 228, 234], rough: 26, metal: 255, emissive: None, grain: 0.08 },
    BaseSpec { category: MaterialCategory::Metal, name: "Gold", rgb: [226, 182, 74], rough: 52, metal: 255, emissive: None, grain: 0.12 },
    BaseSpec { category: MaterialCategory::Metal, name: "Rose Gold", rgb: [218, 152, 134], rough: 58, metal: 252, emissive: None, grain: 0.12 },
    BaseSpec { category: MaterialCategory::Metal, name: "Copper", rgb: [204, 118, 78], rough: 68, metal: 250, emissive: None, grain: 0.14 },
    BaseSpec { category: MaterialCategory::Metal, name: "Bronze", rgb: [154, 112, 64], rough: 88, metal: 244, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Metal, name: "Brass", rgb: [198, 168, 76], rough: 72, metal: 248, emissive: None, grain: 0.15 },
    BaseSpec { category: MaterialCategory::Metal, name: "Silver", rgb: [218, 220, 226], rough: 42, metal: 255, emissive: None, grain: 0.10 },
    BaseSpec { category: MaterialCategory::Metal, name: "Cast Iron", rgb: [62, 64, 68], rough: 156, metal: 225, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Metal, name: "Damascus Steel", rgb: [132, 138, 148], rough: 66, metal: 252, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Metal, name: "Tin", rgb: [174, 178, 180], rough: 96, metal: 235, emissive: None, grain: 0.16 },
    BaseSpec { category: MaterialCategory::Metal, name: "Titanium", rgb: [148, 152, 162], rough: 82, metal: 248, emissive: None, grain: 0.14 },
    BaseSpec { category: MaterialCategory::Metal, name: "Mithril", rgb: [198, 222, 242], rough: 38, metal: 255, emissive: None, grain: 0.12 },
    BaseSpec { category: MaterialCategory::Metal, name: "Orichalcum", rgb: [186, 138, 62], rough: 64, metal: 250, emissive: None, grain: 0.18 },
    // Stone (15)
    BaseSpec { category: MaterialCategory::Stone, name: "Granite", rgb: [134, 132, 128], rough: 205, metal: 0, emissive: None, grain: 0.32 },
    BaseSpec { category: MaterialCategory::Stone, name: "Basalt", rgb: [66, 68, 72], rough: 215, metal: 0, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Stone, name: "Limestone", rgb: [194, 188, 172], rough: 212, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Stone, name: "Sandstone", rgb: [186, 152, 108], rough: 222, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Stone, name: "Slate", rgb: [82, 88, 96], rough: 178, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Stone, name: "White Marble", rgb: [228, 226, 222], rough: 96, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Stone, name: "Black Marble", rgb: [38, 40, 44], rough: 84, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Stone, name: "Cobblestone", rgb: [118, 114, 108], rough: 218, metal: 0, emissive: None, grain: 0.34 },
    BaseSpec { category: MaterialCategory::Stone, name: "Obsidian", rgb: [24, 24, 32], rough: 38, metal: 0, emissive: None, grain: 0.12 },
    BaseSpec { category: MaterialCategory::Stone, name: "Travertine", rgb: [204, 188, 156], rough: 196, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Stone, name: "Quartzite", rgb: [212, 208, 214], rough: 124, metal: 0, emissive: None, grain: 0.20 },
    BaseSpec { category: MaterialCategory::Stone, name: "Shale", rgb: [96, 98, 92], rough: 208, metal: 0, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Stone, name: "Flint", rgb: [72, 76, 82], rough: 112, metal: 0, emissive: None, grain: 0.16 },
    BaseSpec { category: MaterialCategory::Stone, name: "Pumice", rgb: [164, 158, 148], rough: 242, metal: 0, emissive: None, grain: 0.40 },
    BaseSpec { category: MaterialCategory::Stone, name: "Dwarven Ashlar", rgb: [108, 112, 118], rough: 186, metal: 0, emissive: None, grain: 0.26 },
    // Fabric (15)
    BaseSpec { category: MaterialCategory::Fabric, name: "Linen", rgb: [206, 198, 178], rough: 224, metal: 0, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Wool", rgb: [168, 160, 148], rough: 238, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Silk", rgb: [214, 204, 218], rough: 112, metal: 0, emissive: None, grain: 0.10 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Velvet", rgb: [118, 28, 42], rough: 226, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Burlap", rgb: [148, 122, 86], rough: 244, metal: 0, emissive: None, grain: 0.34 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Canvas", rgb: [188, 176, 152], rough: 228, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Boiled Leather", rgb: [92, 56, 36], rough: 158, metal: 0, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Suede", rgb: [138, 98, 66], rough: 218, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Rawhide", rgb: [174, 148, 108], rough: 194, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Parchment", rgb: [222, 206, 168], rough: 202, metal: 0, emissive: None, grain: 0.20 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Denim", rgb: [56, 78, 114], rough: 226, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Felt", rgb: [112, 108, 104], rough: 246, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Satin", rgb: [198, 184, 206], rough: 88, metal: 0, emissive: None, grain: 0.08 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Tapestry", rgb: [132, 64, 52], rough: 220, metal: 0, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Fabric, name: "Dragonhide", rgb: [64, 48, 44], rough: 138, metal: 24, emissive: None, grain: 0.32 },
    // Nature (15)
    BaseSpec { category: MaterialCategory::Nature, name: "Forest Moss", rgb: [72, 104, 46], rough: 232, metal: 0, emissive: None, grain: 0.34 },
    BaseSpec { category: MaterialCategory::Nature, name: "Rich Loam", rgb: [78, 58, 42], rough: 238, metal: 0, emissive: None, grain: 0.36 },
    BaseSpec { category: MaterialCategory::Nature, name: "Wet Mud", rgb: [64, 48, 36], rough: 96, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Nature, name: "Desert Sand", rgb: [208, 182, 134], rough: 226, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Nature, name: "Fresh Snow", rgb: [236, 240, 246], rough: 212, metal: 0, emissive: None, grain: 0.16 },
    BaseSpec { category: MaterialCategory::Nature, name: "Glacier Ice", rgb: [174, 214, 236], rough: 46, metal: 0, emissive: None, grain: 0.14 },
    BaseSpec { category: MaterialCategory::Nature, name: "Tree Bark", rgb: [86, 66, 48], rough: 236, metal: 0, emissive: None, grain: 0.40 },
    BaseSpec { category: MaterialCategory::Nature, name: "Lichen", rgb: [134, 152, 98], rough: 234, metal: 0, emissive: None, grain: 0.34 },
    BaseSpec { category: MaterialCategory::Nature, name: "Volcanic Ash", rgb: [54, 54, 58], rough: 244, metal: 0, emissive: None, grain: 0.36 },
    BaseSpec { category: MaterialCategory::Nature, name: "Peat", rgb: [58, 44, 34], rough: 240, metal: 0, emissive: None, grain: 0.38 },
    BaseSpec { category: MaterialCategory::Nature, name: "Clay Soil", rgb: [148, 96, 68], rough: 216, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Nature, name: "Gravel", rgb: [128, 124, 118], rough: 228, metal: 0, emissive: None, grain: 0.42 },
    BaseSpec { category: MaterialCategory::Nature, name: "Bone", rgb: [216, 206, 182], rough: 154, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Nature, name: "Chitin", rgb: [74, 62, 54], rough: 118, metal: 12, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Nature, name: "Grass Turf", rgb: [86, 124, 54], rough: 224, metal: 0, emissive: None, grain: 0.34 },
    // Ceramic (15)
    BaseSpec { category: MaterialCategory::Ceramic, name: "Terracotta", rgb: [182, 94, 62], rough: 198, metal: 0, emissive: None, grain: 0.22 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Porcelain", rgb: [240, 238, 234], rough: 38, metal: 0, emissive: None, grain: 0.06 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Lime Plaster", rgb: [218, 212, 198], rough: 214, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Stucco", rgb: [204, 192, 172], rough: 226, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Fired Brick", rgb: [154, 68, 48], rough: 218, metal: 0, emissive: None, grain: 0.30 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Mudbrick", rgb: [164, 132, 98], rough: 234, metal: 0, emissive: None, grain: 0.32 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Glazed Jade", rgb: [74, 148, 112], rough: 48, metal: 0, emissive: None, grain: 0.10 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Cobalt Tile", rgb: [42, 78, 152], rough: 52, metal: 0, emissive: None, grain: 0.12 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Stoneware", rgb: [148, 142, 134], rough: 164, metal: 0, emissive: None, grain: 0.18 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Concrete", rgb: [144, 146, 144], rough: 218, metal: 0, emissive: None, grain: 0.28 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Mortar", rgb: [168, 164, 156], rough: 232, metal: 0, emissive: None, grain: 0.26 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Enamel", rgb: [222, 224, 228], rough: 42, metal: 0, emissive: None, grain: 0.08 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Earthenware", rgb: [138, 86, 58], rough: 204, metal: 0, emissive: None, grain: 0.24 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Alabaster", rgb: [232, 226, 214], rough: 108, metal: 0, emissive: None, grain: 0.14 },
    BaseSpec { category: MaterialCategory::Ceramic, name: "Adobe", rgb: [188, 142, 104], rough: 228, metal: 0, emissive: None, grain: 0.28 },
    // Arcane (15)
    BaseSpec { category: MaterialCategory::Arcane, name: "Magma Core", rgb: [238, 92, 24], rough: 130, metal: 0, emissive: Some([255, 110, 18]), grain: 0.32 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Mana Crystal", rgb: [64, 188, 248], rough: 32, metal: 0, emissive: Some([48, 180, 255]), grain: 0.16 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Fel Fire", rgb: [104, 232, 62], rough: 110, metal: 0, emissive: Some([92, 255, 48]), grain: 0.28 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Void Shard", rgb: [118, 48, 212], rough: 48, metal: 24, emissive: Some([140, 52, 255]), grain: 0.22 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Solar Rune", rgb: [248, 208, 72], rough: 62, metal: 120, emissive: Some([255, 212, 68]), grain: 0.18 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Frost Rune", rgb: [148, 224, 252], rough: 44, metal: 0, emissive: Some([120, 220, 255]), grain: 0.18 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Blood Ruby", rgb: [192, 24, 42], rough: 34, metal: 0, emissive: Some([210, 24, 44]), grain: 0.14 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Bio-Spore", rgb: [64, 214, 168], rough: 148, metal: 0, emissive: Some([48, 220, 172]), grain: 0.26 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Aether Gold", rgb: [232, 194, 96], rough: 42, metal: 235, emissive: Some([240, 188, 72]), grain: 0.14 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Astral Glass", rgb: [128, 152, 238], rough: 24, metal: 0, emissive: Some([96, 130, 245]), grain: 0.10 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Soul Ember", rgb: [92, 236, 228], rough: 118, metal: 0, emissive: Some([78, 242, 235]), grain: 0.28 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Starlight", rgb: [238, 242, 255], rough: 36, metal: 0, emissive: Some([220, 230, 255]), grain: 0.12 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Cursed Iron", rgb: [54, 48, 68], rough: 124, metal: 215, emissive: Some([128, 42, 198]), grain: 0.24 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Amber Resin", rgb: [212, 128, 32], rough: 46, metal: 0, emissive: Some([198, 108, 24]), grain: 0.16 },
    BaseSpec { category: MaterialCategory::Arcane, name: "Chronos Bronze", rgb: [168, 128, 68], rough: 64, metal: 230, emissive: Some([180, 148, 72]), grain: 0.18 },
];

struct FinishSpec {
    label: &'static str,
    rough_delta: i16,
    rgb_scale: f32,
}

const FINISHES: &[FinishSpec] = &[
    FinishSpec { label: "Raw", rough_delta: 20, rgb_scale: 0.96 },
    FinishSpec { label: "Satin", rough_delta: -25, rgb_scale: 1.02 },
    FinishSpec { label: "Polished", rough_delta: -60, rgb_scale: 1.06 },
    FinishSpec { label: "Matte", rough_delta: 35, rgb_scale: 0.94 },
    FinishSpec { label: "Oil-Rubbed", rough_delta: -18, rgb_scale: 0.88 },
    FinishSpec { label: "Brushed", rough_delta: -10, rgb_scale: 1.00 },
];

struct AgeSpec {
    label: &'static str,
    tint: [i16; 3],
    rough_delta: i16,
    metal_delta: i16,
}

const AGES: &[AgeSpec] = &[
    AgeSpec { label: "Pristine", tint: [0, 0, 0], rough_delta: 0, metal_delta: 0 },
    AgeSpec { label: "Aged", tint: [-14, -12, -16], rough_delta: 18, metal_delta: -12 },
    AgeSpec { label: "Weathered", tint: [-22, -18, -20], rough_delta: 32, metal_delta: -24 },
    AgeSpec { label: "Dusty", tint: [18, 16, 12], rough_delta: 42, metal_delta: -45 },
    AgeSpec { label: "Moss-Touched", tint: [-18, 14, -22], rough_delta: 36, metal_delta: -35 },
];

/// Builds the complete `3,150`-entry calibrated PBR Material Catalog (`105 bases × 6 finishes × 5 ages`).
#[must_use]
pub fn build_material_catalog() -> Vec<CatalogMaterial> {
    let mut out = Vec::with_capacity(BASES.len() * FINISHES.len() * AGES.len());
    let mut id = 0usize;
    for base in BASES {
        for fin in FINISHES {
            for age in AGES {
                let r = ((base.rgb[0] as f32 * fin.rgb_scale) as i16 + age.tint[0]).clamp(12, 250) as u8;
                let g = ((base.rgb[1] as f32 * fin.rgb_scale) as i16 + age.tint[1]).clamp(12, 250) as u8;
                let b = ((base.rgb[2] as f32 * fin.rgb_scale) as i16 + age.tint[2]).clamp(12, 250) as u8;
                let rough = (base.rough as i16 + fin.rough_delta + age.rough_delta).clamp(18, 250) as u8;
                let metal = (base.metal as i16 + age.metal_delta).clamp(0, 255) as u8;
                out.push(CatalogMaterial {
                    id,
                    name: format!("{} — {} ({})", base.name, fin.label, age.label),
                    category: base.category,
                    base_rgba: [r, g, b, 255],
                    roughness: rough,
                    metallic: metal,
                    height: 128,
                    emissive: base.emissive,
                    grain_amp: base.grain,
                });
                id += 1;
            }
        }
    }
    out
}

/// Fills `layer` with procedural PBR detail derived from `mat`.
pub fn fill_layer_with_catalog_material(
    layer: &mut PainterLayer,
    mat: &CatalogMaterial,
) -> Option<PaintTexture> {
    let w = layer.albedo.width;
    let h = layer.albedo.height;
    let base = mat.base_rgba;
    let rough_b = mat.roughness;
    let metal_b = mat.metallic;
    let amp = mat.grain_amp;
    let seed = (mat.id as f32) * 0.37;

    layer
        .albedo
        .data
        .par_iter_mut()
        .zip(layer.roughness.data.par_iter_mut())
        .zip(layer.metallic.data.par_iter_mut())
        .zip(layer.height.data.par_iter_mut())
        .enumerate()
        .for_each(|(idx, (((a_px, r_px), m_px), h_px))| {
            let u = (idx % w) as f32 / w as f32;
            let v = (idx / w) as f32 / h as f32;
            let n = ((u * 24.0 + seed).sin() * (v * 20.0 - seed).cos()) * 0.5 + 0.5;
            let m = 1.0 + (n - 0.5) * amp;
            *a_px = [
                (base[0] as f32 * m).clamp(0.0, 255.0) as u8,
                (base[1] as f32 * m).clamp(0.0, 255.0) as u8,
                (base[2] as f32 * m).clamp(0.0, 255.0) as u8,
                255,
            ];
            let rb = (rough_b as f32 + (n - 0.5) * 32.0).clamp(12.0, 250.0) as u8;
            *r_px = [rb, rb, rb, 255];
            *m_px = [metal_b, metal_b, metal_b, 255];
            let hb = (128.0 + (n - 0.5) * 90.0).clamp(0.0, 255.0) as u8;
            *h_px = [hb, hb, hb, 255];
        });

    mat.emissive.map(|e| PaintTexture::new(w, h, [e[0], e[1], e[2], 255]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_material_catalog_should_have_over_3000_materials() {
        let cat = build_material_catalog();
        assert_eq!(cat.len(), 3150);
        assert!(cat.iter().any(|m| m.category == MaterialCategory::Arcane && m.emissive.is_some()));
    }

    #[test]
    fn test_plumbworld_hero_prop_end_to_end_pipeline() {
        use geo_kernel::primitives::create_cube;
        use geo_kernel::PaintBlendMode;
        use crate::curve_stroke::stamp_curve_stroke_3d;
        use crate::export::{export_glb_with_painted_maps, export_pbr_maps, MapExportFormat};
        use crate::layer_stack::{LayerStack, PainterLayer};
        use crate::mask_stack::{MaskStack, MaskStackNode};
        use crate::mesh_maps::bake_mesh_maps;
        use crate::painter_state::PainterSession;
        use crate::plmb_persistence::{load_session_from_plmb, save_session_to_plmb};
        use crate::smart_masks::SmartMaskGenerator;
        use crate::weathering_brush::{stamp_weathering_dab, WeatheringBrushKind};
        use crate::world_brush::WorldPositionCache;

        let mut chest = create_cube(1.4);
        let edges: Vec<_> = chest.edges.keys().collect();
        let _ = chest.bevel_edges_miter(&edges, 0.05, 1);
        chest.smart_uv_project(66.0, 0.02);

        let baked = bake_mesh_maps(&chest, 64, 64);
        let cache = WorldPositionCache::build(&chest, 64, 64);
        let cat = build_material_catalog();
        let oak = &cat[0];
        let iron = cat.iter().find(|m| m.name.contains("Forged Iron")).unwrap_or(&cat[0]);

        let mut stack = LayerStack::new(64, 64);
        if let Some(base) = stack.active_layer_mut() {
            let _ = fill_layer_with_catalog_material(base, oak);
        }
        let mut trim = PainterLayer::new("Iron Trim", 64, 64, iron.base_rgba);
        let _ = fill_layer_with_catalog_material(&mut trim, iron);
        let m_stack = MaskStack {
            nodes: vec![
                MaskStackNode::Fill(255),
                MaskStackNode::Generator {
                    preset: SmartMaskGenerator::ALL[0],
                    strength: 1.2,
                    contrast: 1.4,
                },
            ],
        };
        trim.mask = Some(m_stack.evaluate(64, 64, Some(&baked), &std::collections::HashMap::new()));
        let pts: Vec<_> = cache.positions.iter().flatten().take(2).copied().collect();
        if pts.len() == 2 {
            stamp_curve_stroke_3d(&cache, &mut trim, &pts, 0.25, 0.35, 1.0, [220, 190, 90, 255], PaintBlendMode::Mix);
            stamp_weathering_dab(WeatheringBrushKind::UpwardSnowDust, &cache, &mut trim, pts[0], 0.5, 0.6);
        }
        stack.layers.push(trim);

        let out_dir = std::env::temp_dir().join("plumbworld_hero_prop_e2e");
        let _ = std::fs::remove_dir_all(&out_dir);
        let maps_res = export_pbr_maps(&stack, Some(&baked), &out_dir, "tavern_chest", MapExportFormat::Png, 2.0);
        assert!(maps_res.is_ok());
        let glb_path = out_dir.join("tavern_chest.glb");
        assert!(export_glb_with_painted_maps(&chest, &stack, "TavernChest", &glb_path, 2.0).is_ok());
        assert!(glb_path.exists());

        let mut session = PainterSession::default();
        session.stack = stack;
        session.baked_maps = Some(baked);
        let plmb_path = out_dir.join("tavern_chest.plmb");
        assert!(save_session_to_plmb(&chest, "TavernChest", &session, &plmb_path).is_ok());
        let loaded = load_session_from_plmb(&plmb_path);
        assert!(loaded.is_ok());
        let _ = std::fs::remove_dir_all(&out_dir);
    }
}
