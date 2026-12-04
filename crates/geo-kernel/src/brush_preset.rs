//! Brush Preset System (v2.14.0).
//!
//! Named, serialisable brush configurations:
//! - **BrushPreset**: falloff, strength, radius, and optional alpha shape.
//! - **BrushPresetCatalog**: a list of presets with lookup-by-name.
//! - **Built-in catalog**: 10 ready-to-use sculpting presets.

use crate::sculpt::BrushFalloff;

// ─── Preset ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct BrushPreset {
    pub name: String,
    /// Primary sculpt falloff curve.
    pub falloff: BrushFalloff,
    /// Brush strength ∈ [0, 1].
    pub strength: f32,
    /// Brush radius in world units.
    pub radius: f32,
    /// Invert the displacement direction (e.g. inflate → deflate).
    pub invert: bool,
    /// Lazy mouse lag for this preset ∈ (0, 1]. 1.0 = no lag.
    pub lazy_mouse_lag: f32,
    /// Optional spacing between dabs as a fraction of radius ∈ (0, 1].
    pub spacing: f32,
    /// Brief description shown in the HUD.
    pub description: &'static str,
}

impl BrushPreset {
    fn new(
        name: &'static str,
        falloff: BrushFalloff,
        strength: f32,
        radius: f32,
        lazy_mouse_lag: f32,
        description: &'static str,
    ) -> Self {
        Self {
            name: name.to_string(),
            falloff,
            strength,
            radius,
            invert: false,
            lazy_mouse_lag,
            spacing: 0.1,
            description,
        }
    }
}

// ─── Catalog ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct BrushPresetCatalog {
    pub presets: Vec<BrushPreset>,
    /// Index of the currently active preset.
    pub active: usize,
}

impl BrushPresetCatalog {
    /// Look up a preset by name (case-insensitive). Returns the index if found.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<usize> {
        let lower = name.to_lowercase();
        self.presets.iter().position(|p| p.name.to_lowercase() == lower)
    }

    /// Return the currently active preset.
    pub fn active_preset(&self) -> &BrushPreset {
        &self.presets[self.active.min(self.presets.len() - 1)]
    }

    /// Set the active preset by name. Returns `true` if found and set.
    pub fn set_active(&mut self, name: &str) -> bool {
        if let Some(idx) = self.find(name) {
            self.active = idx;
            true
        } else {
            false
        }
    }

    /// Add or replace a preset (by name match).
    pub fn upsert(&mut self, preset: BrushPreset) {
        if let Some(idx) = self.find(&preset.name.clone()) {
            self.presets[idx] = preset;
        } else {
            self.presets.push(preset);
        }
    }
}

impl Default for BrushPresetCatalog {
    fn default() -> Self {
        let presets = vec![
            BrushPreset::new(
                "Standard",
                BrushFalloff::Smooth,
                0.5, 1.0, 0.8,
                "General-purpose sculpt brush",
            ),
            BrushPreset::new(
                "Clay",
                BrushFalloff::Sharp,
                0.4, 0.8, 0.9,
                "Clay accumulate with sharp falloff",
            ),
            BrushPreset::new(
                "Smooth",
                BrushFalloff::Smooth,
                0.6, 1.2, 0.5,
                "Laplacian mesh smoothing",
            ),
            BrushPreset::new(
                "Inflate",
                BrushFalloff::Spherical,
                0.3, 1.0, 1.0,
                "Push vertices outward along normals",
            ),
            BrushPreset::new(
                "Flatten",
                BrushFalloff::Linear,
                0.5, 1.5, 0.7,
                "Project vertices onto best-fit plane",
            ),
            BrushPreset::new(
                "Pinch",
                BrushFalloff::Smooth,
                0.4, 0.6, 1.0,
                "Draw vertices toward brush centre",
            ),
            BrushPreset::new(
                "Scrape",
                BrushFalloff::Sharp,
                0.5, 1.2, 0.9,
                "Scrape above a plane",
            ),
            BrushPreset::new(
                "Grab",
                BrushFalloff::Smooth,
                1.0, 1.5, 1.0,
                "Drag geometry with the brush",
            ),
            BrushPreset::new(
                "Snake Hook",
                BrushFalloff::Smooth,
                0.8, 1.0, 1.0,
                "Pull topology in a snake-like trail",
            ),
            BrushPreset::new(
                "Crease",
                BrushFalloff::Sharp,
                0.6, 0.5, 0.8,
                "Pinch and push to create a crease line",
            ),
        ];
        Self { presets, active: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_catalog_has_presets() {
        let cat = BrushPresetCatalog::default();
        assert!(!cat.presets.is_empty());
    }

    #[test]
    fn test_find_by_name() {
        let cat = BrushPresetCatalog::default();
        assert!(cat.find("Standard").is_some());
        assert!(cat.find("standard").is_some()); // case-insensitive
        assert!(cat.find("NonExistent").is_none());
    }

    #[test]
    fn test_set_active_by_name() {
        let mut cat = BrushPresetCatalog::default();
        assert!(cat.set_active("Clay"));
        let idx = cat.find("Clay").unwrap();
        assert_eq!(cat.active, idx);
    }

    #[test]
    fn test_active_preset_valid() {
        let cat = BrushPresetCatalog::default();
        let p = cat.active_preset();
        assert!(p.strength > 0.0 && p.strength <= 1.0);
        assert!(p.radius > 0.0);
    }

    #[test]
    fn test_upsert_adds_new_preset() {
        let mut cat = BrushPresetCatalog::default();
        let before = cat.presets.len();
        cat.upsert(BrushPreset::new("CustomTest", BrushFalloff::Linear, 0.5, 1.0, 1.0, "test"));
        assert_eq!(cat.presets.len(), before + 1);
        assert!(cat.find("CustomTest").is_some());
    }

    #[test]
    fn test_upsert_replaces_existing() {
        let mut cat = BrushPresetCatalog::default();
        let before = cat.presets.len();
        cat.upsert(BrushPreset::new("Standard", BrushFalloff::Sharp, 0.9, 2.0, 1.0, "updated"));
        assert_eq!(cat.presets.len(), before); // no new entry
        let std_idx = cat.find("Standard").unwrap();
        assert!((cat.presets[std_idx].strength - 0.9).abs() < 1e-5);
    }
}
