//! Injection Mold Tooling Configuration & Material Shrinkage
//!
//! Provides configuration parameters for draft angle analysis, pull directions,
//! plastic material volumetric shrinkage rates, and mold base dimensions.

use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Classification of a surface region relative to the mold draw direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DraftClassification {
    /// Surface angle >= required minimum draft: cleanly releases from mold cavity.
    PositiveDraft,
    /// Near-zero draft: vertical or nearly vertical wall risking scuffing / drag marks during ejection.
    ZeroDraftWarning,
    /// Negative draft / undercut: surface prevents mold opening, requiring side sliders, lifters, or collapsible cores.
    UndercutNegativeDraft,
}

impl DraftClassification {
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::PositiveDraft => "Positive Draft (Clean Release)",
            Self::ZeroDraftWarning => "Zero Draft Warning (Vertical Wall)",
            Self::UndercutNegativeDraft => "Undercut Negative Draft (Trapped)",
        }
    }

    /// Associated false-color heatmap RGB tuple [r, g, b]
    pub fn color_rgb(&self) -> [f32; 3] {
        match self {
            Self::PositiveDraft => [0.15, 0.85, 0.25],       // Bright Green
            Self::ZeroDraftWarning => [0.95, 0.85, 0.15],    // Warning Yellow
            Self::UndercutNegativeDraft => [0.90, 0.15, 0.15], // Alert Red
        }
    }
}

/// Common thermoplastic material volumetric shrinkage rate presets (DIN 16901 / ISO 294-4)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PlasticShrinkageMaterial {
    /// ABS (Acrylonitrile Butadiene Styrene): 0.5% - 0.7% (avg 0.6%)
    Abs,
    /// Polypropylene (PP): 1.5% - 2.0% (avg 1.8%)
    Polypropylene,
    /// Polycarbonate (PC): 0.6% - 0.8% (avg 0.7%)
    Polycarbonate,
    /// Polyamide (Nylon 66, unreinforced): 1.2% - 1.8% (avg 1.5%)
    Nylon66,
    /// Polyethylene (HDPE): 1.8% - 2.5% (avg 2.0%)
    Hdpe,
    /// Polyoxymethylene (POM / Acetal): 1.8% - 2.2% (avg 2.0%)
    PomAcetal,
    /// Custom volumetric shrinkage factor in percent (e.g. 0.8%)
    Custom(f32),
}

impl PlasticShrinkageMaterial {
    /// Linear isotropic shrinkage percentage (e.g. 0.006 for 0.6%)
    pub fn shrinkage_fraction(&self) -> f32 {
        match *self {
            Self::Abs => 0.006,
            Self::Polypropylene => 0.018,
            Self::Polycarbonate => 0.007,
            Self::Nylon66 => 0.015,
            Self::Hdpe => 0.020,
            Self::PomAcetal => 0.020,
            Self::Custom(pct) => (pct.max(0.0) * 0.01).clamp(0.0, 0.05),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Abs => "ABS (0.6% shrinkage)",
            Self::Polypropylene => "Polypropylene PP (1.8% shrinkage)",
            Self::Polycarbonate => "Polycarbonate PC (0.7% shrinkage)",
            Self::Nylon66 => "Nylon 66 PA66 (1.5% shrinkage)",
            Self::Hdpe => "High-Density Polyethylene HDPE (2.0% shrinkage)",
            Self::PomAcetal => "Acetal POM (2.0% shrinkage)",
            Self::Custom(_) => "Custom Thermoplastic Shrinkage",
        }
    }
}

/// Configuration settings for mold tooling design and draft angle diagnostics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoldToolingConfig {
    /// Primary mold pull / draw direction vector (must be unit vector, default +Z)
    pub pull_direction: Vec3,
    /// Minimum required draft angle in degrees (typically 1.0° to 3.0°)
    pub min_draft_angle_deg: f32,
    /// Zero-draft angular tolerance in degrees (default 0.2°)
    pub zero_draft_tolerance_deg: f32,
    /// Selected plastic material for tooling cavity scale compensation
    pub material: PlasticShrinkageMaterial,
    /// Mold stock block margin around part bounding box (in mm)
    pub mold_base_margin_mm: f32,
    /// Ejection parting stroke offset distance (in mm)
    pub parting_stroke_offset_mm: f32,
}

impl Default for MoldToolingConfig {
    fn default() -> Self {
        Self {
            pull_direction: Vec3::Z,
            min_draft_angle_deg: 1.5,
            zero_draft_tolerance_deg: 0.2,
            material: PlasticShrinkageMaterial::Abs,
            mold_base_margin_mm: 40.0,
            parting_stroke_offset_mm: 50.0,
        }
    }
}
