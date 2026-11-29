//! CAD Audit Configuration, Material Densities, and Certification Grades
//!
//! Provides configuration thresholds and classifications for 100% CAD certification.

use serde::{Deserialize, Serialize};

/// Common engineering material density presets in kg/m^3
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MaterialDensity {
    /// Structural Steel (7,850 kg/m^3)
    StructuralSteel,
    /// Aluminum 6061-T6 (2,700 kg/m^3)
    Aluminum6061,
    /// Titanium Ti-6Al-4V (4,430 kg/m^3)
    TitaniumGrade5,
    /// Brass / Bronze alloy (8,500 kg/m^3)
    Brass,
    /// Cast Iron (7,200 kg/m^3)
    CastIron,
    /// ABS Engineering Thermoplastic (1,040 kg/m^3)
    AbsPlastic,
    /// PLA 3D Printing Filament (1,240 kg/m^3)
    PlaPlastic,
    /// Carbon Fiber Reinforced Polymer (1,600 kg/m^3)
    CarbonFiber,
    /// Custom density value in kg/m^3
    Custom(f32),
}

impl MaterialDensity {
    /// Density in kg/m^3
    pub fn density_kg_m3(&self) -> f32 {
        match *self {
            Self::StructuralSteel => 7850.0,
            Self::Aluminum6061 => 2700.0,
            Self::TitaniumGrade5 => 4430.0,
            Self::Brass => 8500.0,
            Self::CastIron => 7200.0,
            Self::AbsPlastic => 1040.0,
            Self::PlaPlastic => 1240.0,
            Self::CarbonFiber => 1600.0,
            Self::Custom(d) => d.max(0.001),
        }
    }

    /// Display name of the material
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::StructuralSteel => "Structural Steel (7850 kg/m³)",
            Self::Aluminum6061 => "Aluminum 6061-T6 (2700 kg/m³)",
            Self::TitaniumGrade5 => "Titanium Ti-6Al-4V (4430 kg/m³)",
            Self::Brass => "Brass / Bronze (8500 kg/m³)",
            Self::CastIron => "Cast Iron (7200 kg/m³)",
            Self::AbsPlastic => "ABS Plastic (1040 kg/m³)",
            Self::PlaPlastic => "PLA Filament (1240 kg/m³)",
            Self::CarbonFiber => "Carbon Fiber CFRP (1600 kg/m³)",
            Self::Custom(_) => "Custom Material Density",
        }
    }
}

/// CAD Solid Certification Quality Classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CadCertificationGrade {
    /// Grade A: 100% Watertight 2-Manifold Solid.
    /// Zero naked edges, zero non-manifold defects, positive volume, verified orientation.
    /// Certified for 5-axis CNC machining, additive manufacturing, injection molding.
    GradeACertifiedWatertightSolid,

    /// Grade B: Valid Open Sheet Surface.
    /// 2-Manifold with continuous orientable normals and cleanly bounded naked boundary loops.
    /// Suitable for sheet metal fabrication, aerodynamic skinning, lofting.
    GradeBValidOpenSheet,

    /// Grade F: Defective / Non-Manifold.
    /// Contains non-manifold edges, bowtie vertices, self-intersections, or inverted normals.
    /// Requires topological repair or remeshing before manufacturing export.
    GradeFDefectiveNonManifold,
}

impl CadCertificationGrade {
    pub fn is_certified(&self) -> bool {
        matches!(self, Self::GradeACertifiedWatertightSolid)
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::GradeACertifiedWatertightSolid => "Grade A: Certified Watertight Solid",
            Self::GradeBValidOpenSheet => "Grade B: Valid Open Surface Sheet",
            Self::GradeFDefectiveNonManifold => "Grade F: Defective / Non-Manifold Geometry",
        }
    }
}

/// Tolerances and parameters for CAD model health audits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadAuditConfig {
    /// Distance tolerance for coincident vertices and near-zero length edges (in meters, e.g. 1e-5)
    pub tolerance: f32,
    /// Minimum allowed face area before being flagged as degenerate/collapsed (in m^2)
    pub min_face_area: f32,
    /// Aspect ratio threshold (max_edge / min_altitude) above which a face is flagged as a sliver
    pub sliver_aspect_ratio_threshold: f32,
    /// Selected engineering material for mass and inertia calculation
    pub material: MaterialDensity,
}

impl Default for CadAuditConfig {
    fn default() -> Self {
        Self {
            tolerance: 1e-5,
            min_face_area: 1e-8,
            sliver_aspect_ratio_threshold: 500.0,
            material: MaterialDensity::Aluminum6061,
        }
    }
}
