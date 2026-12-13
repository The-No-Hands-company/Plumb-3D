//! Save/load reusable Smart Material manifests (`.pmat` JSON) for consistent PlumbWorld props.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::layer_stack::{LayerStack, PainterBlendMode, PainterLayer};
use crate::mesh_maps::BakedMeshMaps;
use crate::procedural_fills::ProceduralFillPreset;
use crate::smart_masks::{generate_smart_mask, SmartMaskGenerator};

/// Serializable recipe for one layer inside a Smart Material preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmartLayerRecipe {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: String,
    pub fill_preset: Option<String>,
    pub smart_mask: Option<String>,
    pub mask_strength: f32,
    pub mask_contrast: f32,
    pub fallback_rgba: [u8; 4],
}

/// Reusable multi-layer Smart Material definition saved as `.pmat` JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmartMaterialManifest {
    pub format_version: u32,
    pub name: String,
    pub layers: Vec<SmartLayerRecipe>,
}

/// Captures a [`LayerStack`] into a serializable [`SmartMaterialManifest`].
#[must_use]
pub fn capture_smart_material(name: impl Into<String>, stack: &LayerStack) -> SmartMaterialManifest {
    let layers = stack
        .layers
        .iter()
        .map(|layer| SmartLayerRecipe {
            name: layer.name.clone(),
            visible: layer.visible,
            opacity: layer.opacity,
            blend_mode: layer.blend_mode.label().to_string(),
            fill_preset: guess_fill_label(&layer.name).map(str::to_string),
            smart_mask: if layer.mask.is_some() {
                Some("Edge Wear (Curvature)".to_string())
            } else {
                None
            },
            mask_strength: 1.25,
            mask_contrast: 1.4,
            fallback_rgba: average_rgba(&layer.albedo.data),
        })
        .collect();
    SmartMaterialManifest {
        format_version: 1,
        name: name.into(),
        layers,
    }
}

/// Writes a [`SmartMaterialManifest`] to disk as pretty JSON.
pub fn save_smart_material(manifest: &SmartMaterialManifest, path: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|err| format!("Failed to serialize smart material: {err}"))?;
    std::fs::write(path, json)
        .map_err(|err| format!("Failed to write {}: {err}", path.display()))
}

/// Loads a [`SmartMaterialManifest`] from disk.
pub fn load_smart_material(path: &Path) -> Result<SmartMaterialManifest, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| format!("Failed to read {}: {err}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|err| format!("Invalid smart material {}: {err}", path.display()))
}

/// Reconstructs a [`LayerStack`] from a [`SmartMaterialManifest`].
#[must_use]
pub fn instantiate_smart_material(
    manifest: &SmartMaterialManifest,
    width: usize,
    height: usize,
    baked: Option<&BakedMeshMaps>,
) -> LayerStack {
    let mut layers = Vec::with_capacity(manifest.layers.len().max(1));
    for recipe in &manifest.layers {
        let mut layer = PainterLayer::new(recipe.name.clone(), width, height, recipe.fallback_rgba);
        layer.visible = recipe.visible;
        layer.opacity = recipe.opacity.clamp(0.0, 1.0);
        layer.blend_mode = parse_blend_mode(&recipe.blend_mode);
        if let Some(ref fill_lbl) = recipe.fill_preset {
            if let Some(preset) = parse_fill_preset(fill_lbl) {
                layer.apply_procedural_fill(preset);
            }
        }
        if let (Some(ref mask_lbl), Some(maps)) = (&recipe.smart_mask, baked) {
            if let Some(gen) = parse_smart_mask(mask_lbl) {
                layer.mask = Some(generate_smart_mask(
                    maps,
                    gen,
                    width,
                    height,
                    recipe.mask_strength,
                    recipe.mask_contrast,
                ));
                layer.mask_enabled = true;
            }
        }
        layers.push(layer);
    }
    if layers.is_empty() {
        layers.push(PainterLayer::new("Base", width, height, [160, 140, 120, 255]));
    }
    LayerStack {
        width,
        height,
        active_index: layers.len().saturating_sub(1),
        layers,
        revision: 1,
    }
}

fn average_rgba(data: &[[u8; 4]]) -> [u8; 4] {
    if data.is_empty() {
        return [160, 140, 120, 255];
    }
    let step = (data.len() / 512).max(1);
    let mut acc = [0u64; 4];
    let mut count = 0u64;
    for px in data.iter().step_by(step) {
        acc[0] += px[0] as u64;
        acc[1] += px[1] as u64;
        acc[2] += px[2] as u64;
        acc[3] += px[3] as u64;
        count += 1;
    }
    if count == 0 {
        return [160, 140, 120, 255];
    }
    [
        (acc[0] / count) as u8,
        (acc[1] / count) as u8,
        (acc[2] / count) as u8,
        (acc[3] / count) as u8,
    ]
}

fn parse_blend_mode(label: &str) -> PainterBlendMode {
    PainterBlendMode::ALL
        .into_iter()
        .find(|m| m.label().eq_ignore_ascii_case(label))
        .unwrap_or(PainterBlendMode::Normal)
}

fn parse_fill_preset(label: &str) -> Option<ProceduralFillPreset> {
    ProceduralFillPreset::ALL
        .into_iter()
        .find(|p| p.label().eq_ignore_ascii_case(label))
}

fn parse_smart_mask(label: &str) -> Option<SmartMaskGenerator> {
    SmartMaskGenerator::ALL
        .into_iter()
        .find(|g| g.label().eq_ignore_ascii_case(label))
}

fn guess_fill_label(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    if lower.contains("wood") || lower.contains("oak") {
        Some("Oak Wood Grain")
    } else if lower.contains("bark") {
        Some("Dark Bark")
    } else if lower.contains("iron") {
        Some("Aged Iron")
    } else if lower.contains("wear") {
        Some("Edge Wear")
    } else if lower.contains("dirt") {
        Some("Crevice Dirt")
    } else if lower.contains("moss") || lower.contains("rust") {
        Some("Moss & Rust")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smart_material_when_roundtripped_should_preserve_layers() {
        let mut stack = LayerStack::new(64, 64);
        stack.add_layer("Edge Wear");
        let manifest = capture_smart_material("TestBarrel", &stack);
        let dir = std::env::temp_dir().join("plumb_painter_smat_test.pmat");
        save_smart_material(&manifest, &dir).expect("save should succeed");
        let loaded = load_smart_material(&dir).expect("load should succeed");
        assert_eq!(loaded.name, "TestBarrel");
        assert_eq!(loaded.layers.len(), 2);
        let rebuilt = instantiate_smart_material(&loaded, 64, 64, None);
        assert_eq!(rebuilt.layers.len(), 2);
        let _ = std::fs::remove_file(&dir);
    }
}
