//! Guide-Curve Flow Auto-Retopology (`ZRemesher` Parity, `v1.191.0`).
//!
//! Aligns QuadriFlow 4-RoSy auto-retopology with user-drawn topology guide curves
//! and sharp crease edges, with `Half (0.5x)` / `Same (1x)` / `Double (2x)` target
//! density presets and surface shrinkwrap projection.

use crate::mesh::{Mesh, MeshError};
use crate::mesh_bvh::MeshBvh;
use crate::quadriflow::QuadriflowSettings;
use core_math::Vec3;

/// Target quad-count density preset relative to the source mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetopoTargetDensity {
    Half,
    Same,
    Double,
    Custom(usize),
}

/// User-drawn polyline guide on the sculpt surface to steer quad edge loops.
#[derive(Debug, Clone, Default)]
pub struct RetopoGuideCurve {
    pub points: Vec<Vec3>,
}

/// Configuration for guide-curve-aware auto-retopology.
#[derive(Debug, Clone)]
pub struct GuideRetopoSettings {
    pub density: RetopoTargetDensity,
    pub detect_hard_edges: bool,
    pub crease_angle_deg: f32,
    pub guide_snap_radius: f32,
    pub guide_weight: f32,
    pub symmetry_x: bool,
}

impl Default for GuideRetopoSettings {
    fn default() -> Self {
        Self {
            density: RetopoTargetDensity::Same,
            detect_hard_edges: true,
            crease_angle_deg: 38.0,
            guide_snap_radius: 0.18,
            guide_weight: 0.65,
            symmetry_x: false,
        }
    }
}

/// Computes the target quad count for a source mesh given a density preset.
#[must_use]
pub fn compute_target_quad_count(mesh: &Mesh, density: RetopoTargetDensity) -> usize {
    let base_faces = mesh.faces.len().max(64);
    let raw = match density {
        RetopoTargetDensity::Half => base_faces / 2,
        RetopoTargetDensity::Same => base_faces,
        RetopoTargetDensity::Double => base_faces * 2,
        RetopoTargetDensity::Custom(n) => n,
    };
    raw.clamp(64, 50_000)
}

/// Retopologizes `mesh` using QuadriFlow 4-RoSy field alignment, then steers
/// nearby vertices toward user-drawn `guides` and re-projects onto the original surface.
pub fn retopologize_with_guides(
    mesh: &Mesh,
    guides: &[RetopoGuideCurve],
    settings: &GuideRetopoSettings,
) -> Result<Mesh, MeshError> {
    if mesh.faces.is_empty() {
        return Ok(Mesh::new());
    }

    let target_quads = compute_target_quad_count(mesh, settings.density);
    let qf = QuadriflowSettings {
        target_quads,
        relaxation_passes: if guides.is_empty() { 10 } else { 14 },
        sharp_angle_deg: if settings.detect_hard_edges {
            settings.crease_angle_deg.clamp(10.0, 85.0)
        } else {
            89.0
        },
        enforce_all_quads: true,
    };

    let mut retopo = mesh.retopologize_quadriflow(&qf)?;
    if guides.is_empty() {
        return Ok(retopo);
    }

    let all_guides = collect_symmetrized_guides(guides, settings.symmetry_x);
    let snap_r = settings.guide_snap_radius.max(1e-4);
    let snap_r2 = snap_r * snap_r;
    let weight = settings.guide_weight.clamp(0.0, 1.0);
    let bvh = MeshBvh::build(mesh);

    for v in retopo.vertices.values_mut() {
        if let Some((closest_pt, dist2)) = nearest_point_on_guides(v.position, &all_guides) {
            if dist2 < snap_r2 {
                let falloff = (1.0 - (dist2.sqrt() / snap_r)).clamp(0.0, 1.0) * weight;
                let blended = v.position.lerp(closest_pt, falloff);
                // Re-project onto original high-poly surface along vertex normal
                let n = v.normal.normalize_or_zero();
                if n.length_squared() > 1e-6 {
                    let ray_o = blended + n * (snap_r * 0.5);
                    if let Some((t, _, _)) = bvh.raycast_local(ray_o, -n, false) {
                        if t < snap_r * 1.5 {
                            v.position = ray_o - n * t;
                            continue;
                        }
                    }
                }
                v.position = blended;
            }
        }
    }

    retopo.update_normals();
    Ok(retopo)
}

fn collect_symmetrized_guides(
    guides: &[RetopoGuideCurve],
    symmetry_x: bool,
) -> Vec<RetopoGuideCurve> {
    if !symmetry_x {
        return guides.to_vec();
    }
    let mut out = Vec::with_capacity(guides.len() * 2);
    for g in guides {
        out.push(g.clone());
        out.push(RetopoGuideCurve {
            points: g
                .points
                .iter()
                .map(|p| Vec3::new(-p.x, p.y, p.z))
                .collect(),
        });
    }
    out
}

fn nearest_point_on_guides(p: Vec3, guides: &[RetopoGuideCurve]) -> Option<(Vec3, f32)> {
    let mut best_pt = Vec3::ZERO;
    let mut best_d2 = f32::INFINITY;
    for g in guides {
        if g.points.is_empty() {
            continue;
        }
        if g.points.len() == 1 {
            let d2 = p.distance_squared(g.points[0]);
            if d2 < best_d2 {
                best_d2 = d2;
                best_pt = g.points[0];
            }
            continue;
        }
        for w in g.points.windows(2) {
            let a = w[0];
            let b = w[1];
            let ab = b - a;
            let len2 = ab.length_squared();
            let t = if len2 > 1e-8 {
                ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let proj = a + ab * t;
            let d2 = p.distance_squared(proj);
            if d2 < best_d2 {
                best_d2 = d2;
                best_pt = proj;
            }
        }
    }
    if best_d2.is_finite() {
        Some((best_pt, best_d2))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_retopologize_with_guides_produces_valid_mesh() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 12);
        let guide = RetopoGuideCurve {
            points: vec![
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ],
        };
        let settings = GuideRetopoSettings {
            density: RetopoTargetDensity::Half,
            symmetry_x: true,
            ..Default::default()
        };
        let out = retopologize_with_guides(&sphere, &[guide], &settings).expect("guide retopo");
        assert!(!out.faces.is_empty());
        assert!(!out.vertices.is_empty());
    }
}
