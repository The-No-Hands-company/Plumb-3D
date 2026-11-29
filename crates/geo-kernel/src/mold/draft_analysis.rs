//! Draft Angle Diagnostics & Surface Heatmap Engine
//!
//! Evaluates the draft angle of each surface polygon relative to the mold draw vector:
//! theta = asin(dot(n, d_pull)). Classifies faces into Positive Draft, Zero Draft, and Undercuts.

use std::f32::consts::PI;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

use crate::mesh::{FaceKey, Mesh};
use super::config::{DraftClassification, MoldToolingConfig};

/// Individual face draft angle evaluation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceDraftInfo {
    pub face_key: FaceKey,
    /// Draft angle in degrees relative to vertical draw wall (-90.0° to +90.0°)
    pub draft_angle_deg: f32,
    /// Surface normal vector
    pub normal: Vec3,
    /// Surface area in m^2
    pub area_m2: f32,
    /// Classification (Positive, Zero Warning, Undercut)
    pub classification: DraftClassification,
    /// Heatmap RGB tint [r, g, b]
    pub color_rgb: [f32; 3],
}

/// Comprehensive Draft Angle Analysis Report for an injection mold part
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftAnalysisReport {
    /// Normalized pull direction vector
    pub pull_direction: Vec3,
    /// Minimum required draft angle in degrees
    pub min_draft_deg: f32,
    /// Total evaluated faces
    pub total_faces: usize,
    /// Total part surface area in m^2
    pub total_surface_area_m2: f32,
    /// Total surface area with positive draft (ejectable)
    pub positive_draft_area_m2: f32,
    /// Percentage of surface area with positive draft (0.0% - 100.0%)
    pub positive_draft_pct: f32,
    /// Total surface area with zero or near-zero draft
    pub zero_draft_area_m2: f32,
    /// Percentage of surface area with zero draft (0.0% - 100.0%)
    pub zero_draft_pct: f32,
    /// Total undercut surface area requiring side actions or lifters
    pub undercut_area_m2: f32,
    /// Percentage of surface area in undercut (0.0% - 100.0%)
    pub undercut_pct: f32,
    /// Detailed results per face
    pub face_results: Vec<FaceDraftInfo>,
    /// Whether the part can be completely molded in a simple 2-plate tool without side actions
    pub is_direct_demoldable: bool,
}

/// Analyze draft angles across all faces of a mesh
pub fn analyze_draft_angles(mesh: &Mesh, config: &MoldToolingConfig) -> DraftAnalysisReport {
    let pull_dir = if config.pull_direction.length_squared() > 1e-6 {
        config.pull_direction.normalize()
    } else {
        Vec3::Z
    };

    let min_draft = config.min_draft_angle_deg;
    let zero_tol = config.zero_draft_tolerance_deg;

    let mut face_results = Vec::with_capacity(mesh.faces.len());
    let mut total_area = 0.0f32;
    let mut pos_area = 0.0f32;
    let mut zero_area = 0.0f32;
    let mut under_area = 0.0f32;

    for (f_key, face) in &mesh.faces {
        let pts = get_face_pts(mesh, face.half_edge);
        if pts.len() < 3 {
            continue;
        }

        let area = calculate_polygon_area(&pts);
        let normal = calculate_polygon_normal(&pts);

        // dot(n, d) is the sine of the angle relative to the parting wall
        // dot = 0 -> vertical wall (draft = 0 deg)
        // dot = 1 -> horizontal roof facing pull dir (draft = +90 deg)
        // dot = -1 -> horizontal floor opposing pull dir (draft = -90 deg)
        let dot = normal.dot(pull_dir).clamp(-1.0, 1.0);
        let draft_rad = dot.asin();
        let draft_deg = draft_rad * 180.0 / PI;

        let classification = if draft_deg >= min_draft {
            DraftClassification::PositiveDraft
        } else if draft_deg.abs() <= zero_tol {
            DraftClassification::ZeroDraftWarning
        } else {
            DraftClassification::UndercutNegativeDraft
        };

        let color_rgb = classification.color_rgb();

        total_area += area;
        match classification {
            DraftClassification::PositiveDraft => pos_area += area,
            DraftClassification::ZeroDraftWarning => zero_area += area,
            DraftClassification::UndercutNegativeDraft => under_area += area,
        }

        face_results.push(FaceDraftInfo {
            face_key: f_key,
            draft_angle_deg: draft_deg,
            normal,
            area_m2: area,
            classification,
            color_rgb,
        });
    }

    let safe_total = total_area.max(1e-9);
    let pos_pct = (pos_area / safe_total) * 100.0;
    let zero_pct = (zero_area / safe_total) * 100.0;
    let under_pct = (under_area / safe_total) * 100.0;

    let is_direct_demoldable = under_pct < 0.1 && zero_pct < 1.0;

    DraftAnalysisReport {
        pull_direction: pull_dir,
        min_draft_deg: min_draft,
        total_faces: face_results.len(),
        total_surface_area_m2: total_area,
        positive_draft_area_m2: pos_area,
        positive_draft_pct: pos_pct,
        zero_draft_area_m2: zero_area,
        zero_draft_pct: zero_pct,
        undercut_area_m2: under_area,
        undercut_pct: under_pct,
        face_results,
        is_direct_demoldable,
    }
}

fn get_face_pts(mesh: &Mesh, start_he: crate::mesh::HalfEdgeKey) -> Vec<Vec3> {
    let mut pts = Vec::new();
    let mut curr = start_he;
    let mut count = 0;
    while let Some(he) = mesh.half_edges.get(curr) {
        if let Some(v) = mesh.vertices.get(he.origin) {
            pts.push(v.position);
        }
        curr = he.next;
        count += 1;
        if curr == start_he || count > mesh.half_edges.len() {
            break;
        }
    }
    pts
}

fn calculate_polygon_area(pts: &[Vec3]) -> f32 {
    if pts.len() < 3 {
        return 0.0;
    }
    let p0 = pts[0];
    let mut area = 0.0f32;
    for i in 1..pts.len() - 1 {
        let e1 = pts[i] - p0;
        let e2 = pts[i + 1] - p0;
        area += 0.5 * e1.cross(e2).length();
    }
    area
}

fn calculate_polygon_normal(pts: &[Vec3]) -> Vec3 {
    if pts.len() < 3 {
        return Vec3::Z;
    }
    let p0 = pts[0];
    let mut norm_accum = Vec3::ZERO;
    for i in 1..pts.len() - 1 {
        let e1 = pts[i] - p0;
        let e2 = pts[i + 1] - p0;
        norm_accum += e1.cross(e2);
    }
    if norm_accum.length_squared() > 1e-8 {
        norm_accum.normalize()
    } else {
        Vec3::Z
    }
}
