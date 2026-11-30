//! Injection Mold Tooling Design, Draft Diagnostics & Core/Cavity Mold Splitter
//!
//! Provides comprehensive plastic injection mold and die tooling capabilities:
//! - Draft Angle Analysis with false-color heatmaps (Positive Draft, Zero Warning, Undercut).
//! - Silhouette Parting Line extraction and closed loop chaining.
//! - Core & Cavity Mold Block Plate generator with thermal shrinkage scaling.

pub mod config;
pub mod draft_analysis;
pub mod mold_split;
pub mod parting_line;

pub use config::{DraftClassification, MoldToolingConfig, PlasticShrinkageMaterial};
pub use draft_analysis::{analyze_draft_angles, DraftAnalysisReport, FaceDraftInfo};
pub use mold_split::{generate_mold_plates, MoldSplitResult};
pub use parting_line::{extract_parting_lines, PartingLineReport, PartingLoop};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::create_cube;
    use core_math::Vec3;

    #[test]
    fn test_draft_angle_analysis_cube() {
        let cube = create_cube(1.0);
        let config = MoldToolingConfig {
            pull_direction: Vec3::Z,
            min_draft_angle_deg: 1.5,
            zero_draft_tolerance_deg: 0.1,
            ..Default::default()
        };

        let report = analyze_draft_angles(&cube, &config);
        assert_eq!(report.total_faces, 6);

        // Top face (+Z) has normal (0, 0, 1) -> dot = 1.0 -> draft = +90° (Positive)
        // Bottom face (-Z) has normal (0, 0, -1) -> dot = -1.0 -> draft = -90° (Undercut)
        // 4 side faces have normal in XY -> dot = 0.0 -> draft = 0° (ZeroDraftWarning)
        let pos_count = report
            .face_results
            .iter()
            .filter(|f| f.classification == DraftClassification::PositiveDraft)
            .count();
        let zero_count = report
            .face_results
            .iter()
            .filter(|f| f.classification == DraftClassification::ZeroDraftWarning)
            .count();
        let under_count = report
            .face_results
            .iter()
            .filter(|f| f.classification == DraftClassification::UndercutNegativeDraft)
            .count();

        assert_eq!(pos_count, 1);
        assert_eq!(under_count, 1);
        assert_eq!(zero_count, 4);
        assert!(!report.is_direct_demoldable);
    }

    #[test]
    fn test_parting_line_extraction_cube() {
        let cube = create_cube(1.0);
        let config = MoldToolingConfig {
            pull_direction: Vec3::Z,
            ..Default::default()
        };

        let report = extract_parting_lines(&cube, &config);
        // The silhouette edges occur where vertical side faces meet top/bottom faces or equator
        assert!(report.total_silhouette_edges > 0);
        assert!(report.total_perimeter_length > 0.0);
    }

    #[test]
    fn test_mold_plates_generation_shrinkage() {
        let cube = create_cube(0.1); // 100mm cube
        let config = MoldToolingConfig {
            material: PlasticShrinkageMaterial::Abs, // 0.6% shrinkage
            mold_base_margin_mm: 25.0,
            parting_stroke_offset_mm: 40.0,
            ..Default::default()
        };

        let split = generate_mold_plates(&cube, &config).expect("Mold plates should generate");
        assert!((split.shrinkage_scale - 1.006).abs() < 1e-4);
        assert_eq!(split.core_plate.vertices.len(), 8);
        assert_eq!(split.cavity_plate.vertices.len(), 8);
        assert!(split.mold_base_dimensions_mm.x > 100.0);
    }
}
