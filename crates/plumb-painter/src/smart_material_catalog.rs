//! Built-in 120-item multi-layer Smart Material catalog (`Metals`, `Wood`, `Stone`, `Leather`, `Fantasy`, `SciFi`).

use crate::material_preview::render_material_sphere_thumbnail;
use crate::smart_material::{SmartLayerRecipe, SmartMaterialManifest};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SmartMatCategory {
    Metals,
    Wood,
    Stone,
    Leather,
    Fantasy,
    SciFi,
}

impl SmartMatCategory {
    pub const ALL: [Self; 6] = [
        Self::Metals,
        Self::Wood,
        Self::Stone,
        Self::Leather,
        Self::Fantasy,
        Self::SciFi,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Metals => "Metals",
            Self::Wood => "Wood",
            Self::Stone => "Stone",
            Self::Leather => "Leather",
            Self::Fantasy => "Fantasy",
            Self::SciFi => "Sci-Fi",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CatalogSmartMaterial {
    pub id: usize,
    pub name: String,
    pub category: SmartMatCategory,
    pub base_rgba: [u8; 4],
    pub base_roughness: f32,
    pub base_metallic: f32,
    pub wear_rgba: [u8; 4],
    pub dirt_rgba: [u8; 4],
    pub fill_preset: Option<&'static str>,
}

/// Builds a deterministic 120-item multi-layer Smart Material catalog (20 per category).
#[must_use]
pub fn build_smart_material_catalog() -> Vec<CatalogSmartMaterial> {
    let defs: [(SmartMatCategory, [&str; 5], [u8; 4], f32, f32, [u8; 4], [u8; 4], Option<&str>); 6] = [
        (
            SmartMatCategory::Metals,
            ["Forged Iron", "Weathered Bronze", "Brushed Steel", "Tarnished Brass", "Hammered Copper"],
            [118, 122, 130, 255],
            0.34,
            0.92,
            [205, 212, 222, 255],
            [58, 42, 30, 255],
            Some("Aged Iron"),
        ),
        (
            SmartMatCategory::Wood,
            ["Tavern Oak", "Weathered Pine", "Charred Cedar", "Mossy Timber", "Barn Plank"],
            [128, 86, 52, 255],
            0.72,
            0.0,
            [178, 142, 102, 255],
            [48, 38, 28, 255],
            Some("Oak Wood Grain"),
        ),
        (
            SmartMatCategory::Stone,
            ["Dungeon Granite", "Mossy Cobble", "Ruined Limestone", "Basalt Slab", "Sandstone Block"],
            [122, 120, 115, 255],
            0.84,
            0.0,
            [172, 168, 160, 255],
            [54, 68, 42, 255],
            None,
        ),
        (
            SmartMatCategory::Leather,
            ["Saddle Leather", "Worn Hide", "Dyed Brigandine", "Cracked Suede", "Oiled Belt"],
            [108, 62, 36, 255],
            0.62,
            0.0,
            [158, 108, 70, 255],
            [38, 26, 18, 255],
            None,
        ),
        (
            SmartMatCategory::Fantasy,
            ["Runic Mithril", "Dragonscale", "Eldritch Obsidian", "Dwarven Gold", "Fey Bark"],
            [92, 125, 165, 255],
            0.30,
            0.82,
            [195, 228, 255, 255],
            [42, 28, 62, 255],
            Some("Moss & Rust"),
        ),
        (
            SmartMatCategory::SciFi,
            ["Painted Hull", "Mech Armor", "Hazard Plating", "Carbon Weave", "Titanium Frame"],
            [74, 92, 114, 255],
            0.40,
            0.68,
            [198, 204, 212, 255],
            [34, 34, 38, 255],
            None,
        ),
    ];
    let finishes = ["Clean", "Worn", "Grimy", "Battle-Scarred"];

    let mut out = Vec::with_capacity(120);
    let mut id = 0usize;
    for (cat, names, base, rough, metal, wear, dirt, fill) in defs {
        for (ni, base_name) in names.iter().enumerate() {
            for (fi, fin) in finishes.iter().enumerate() {
                let shift = (ni as i16 * 9) - 18 + (fi as i16 * 5);
                let tinted = [
                    (base[0] as i16 + shift).clamp(24, 240) as u8,
                    (base[1] as i16 + shift / 2).clamp(24, 240) as u8,
                    (base[2] as i16 - shift / 2).clamp(24, 240) as u8,
                    255,
                ];
                out.push(CatalogSmartMaterial {
                    id,
                    name: format!("{base_name} ({fin})"),
                    category: cat,
                    base_rgba: tinted,
                    base_roughness: (rough + fi as f32 * 0.06).clamp(0.1, 0.95),
                    base_metallic: metal,
                    wear_rgba: wear,
                    dirt_rgba: dirt,
                    fill_preset: fill,
                });
                id += 1;
            }
        }
    }
    out
}

/// Converts a catalog smart material into a 3-layer non-destructive [`SmartMaterialManifest`].
#[must_use]
pub fn to_manifest(item: &CatalogSmartMaterial) -> SmartMaterialManifest {
    SmartMaterialManifest {
        format_version: 1,
        name: item.name.clone(),
        layers: vec![
            SmartLayerRecipe {
                name: format!("{} Base", item.name),
                visible: true,
                opacity: 1.0,
                blend_mode: "Normal".to_string(),
                fill_preset: item.fill_preset.map(str::to_string),
                smart_mask: None,
                mask_strength: 1.0,
                mask_contrast: 1.0,
                fallback_rgba: item.base_rgba,
            },
            SmartLayerRecipe {
                name: "Edge Wear".to_string(),
                visible: true,
                opacity: 0.72,
                blend_mode: "Screen".to_string(),
                fill_preset: Some("Edge Wear".to_string()),
                smart_mask: Some("Edge Wear (Curvature)".to_string()),
                mask_strength: 1.35,
                mask_contrast: 1.5,
                fallback_rgba: item.wear_rgba,
            },
            SmartLayerRecipe {
                name: "Crevice Dirt".to_string(),
                visible: true,
                opacity: 0.65,
                blend_mode: "Multiply".to_string(),
                fill_preset: Some("Crevice Dirt".to_string()),
                smart_mask: Some("Crevice Dirt (AO)".to_string()),
                mask_strength: 1.25,
                mask_contrast: 1.4,
                fallback_rgba: item.dirt_rgba,
            },
        ],
    }
}

/// Renders an RGBA8 sphere thumbnail for `item` with edge/crevice contrast.
#[must_use]
pub fn render_smart_material_thumbnail(item: &CatalogSmartMaterial, size: usize) -> Vec<u8> {
    render_material_sphere_thumbnail(
        item.base_rgba,
        (item.base_roughness.clamp(0.04, 1.0) * 255.0) as u8,
        (item.base_metallic.clamp(0.0, 1.0) * 255.0) as u8,
        size,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smart_material::instantiate_smart_material;

    #[test]
    fn test_smart_material_catalog_should_contain_120_presets_with_3_layers() {
        let cat = build_smart_material_catalog();
        assert_eq!(cat.len(), 120);
        let manifest = to_manifest(&cat[0]);
        assert_eq!(manifest.layers.len(), 3);
        let stack = instantiate_smart_material(&manifest, 32, 32, None);
        assert_eq!(stack.layers.len(), 3);
    }
}
