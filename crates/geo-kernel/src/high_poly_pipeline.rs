//! High-Poly Blockout-to-Final Pipeline (v1.80.0).
//!
//! Provides composable multi-step pipelines for turning bundled primitives into
//! watertight high-poly surfaces, clean quad retopology, and shrinkwrap-projected
//! multi-resolution meshes.

use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::deform::ShrinkwrapModifier;
use crate::modifiers::generate::SubdivideModifier;
use crate::modifiers::stack::Modifier;
use crate::quadriflow::QuadriflowSettings;
use serde::{Deserialize, Serialize};

/// Configuration for fusing bundled primitives via Voxel Remesh and HC-Laplacian polish.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FuseRemeshConfig {
    pub voxel_size: f32,
    pub polish_iterations: u32,
    pub polish_alpha: f32,
    pub polish_beta: f32,
    pub weighted_normals: bool,
}

impl Default for FuseRemeshConfig {
    fn default() -> Self {
        Self {
            voxel_size: 0.08,
            polish_iterations: 3,
            polish_alpha: 0.25,
            polish_beta: 0.5,
            weighted_normals: true,
        }
    }
}

/// Configuration for QuadriFlow auto-retopology followed by SubD + Shrinkwrap projection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetopoProjectConfig {
    pub target_quads: usize,
    pub relaxation_passes: usize,
    pub subdiv_iterations: u32,
    pub weighted_normals: bool,
}

impl Default for RetopoProjectConfig {
    fn default() -> Self {
        Self {
            target_quads: 1200,
            relaxation_passes: 4,
            subdiv_iterations: 1,
            weighted_normals: true,
        }
    }
}

/// Merges bundled primitives, runs Voxel Remesh to fuse intersections into a single
/// watertight manifold, polishes seams with HC-Laplacian smoothing, and updates normals.
pub fn fuse_primitives_remesh_polish(
    parts: &[Mesh],
    config: &FuseRemeshConfig,
) -> Result<Mesh, MeshError> {
    if parts.is_empty() {
        return Err(MeshError::InvariantFailed(
            "No input primitives provided to fuse".to_string(),
        ));
    }

    let merged = if parts.len() == 1 {
        parts[0].clone()
    } else {
        merge_meshes(parts)
    };

    let mut fused = merged.voxel_remesh(config.voxel_size.clamp(0.01, 2.0))?;
    if config.polish_iterations > 0 {
        fused.hc_laplacian_smooth(
            config.polish_iterations.min(20),
            config.polish_alpha.clamp(0.0, 1.0),
            config.polish_beta.clamp(0.0, 1.0),
        );
    }
    fused.update_normals();
    if config.weighted_normals {
        fused.apply_weighted_normals();
    }
    Ok(fused)
}

/// Retopologizes a dense fused mesh into clean quads, subdivides it, and shrinkwrap-projects
/// vertices back onto the original high-poly surface to preserve crisp silhouette detail.
pub fn retopo_and_project(
    high_poly: &Mesh,
    config: &RetopoProjectConfig,
) -> Result<Mesh, MeshError> {
    if high_poly.faces.is_empty() || high_poly.vertices.is_empty() {
        return Err(MeshError::InvariantFailed(
            "High-poly source mesh is empty".to_string(),
        ));
    }

    let settings = QuadriflowSettings {
        target_quads: config.target_quads.clamp(64, 50_000),
        relaxation_passes: config.relaxation_passes.clamp(1, 16),
        sharp_angle_deg: 45.0,
        enforce_all_quads: true,
    };
    let mut base_quads = high_poly.retopologize_quadriflow(&settings)?;
    if config.subdiv_iterations > 0 {
        let sub = SubdivideModifier::new(config.subdiv_iterations.min(3));
        base_quads = sub.apply(&base_quads)?;
    }

    let shrink = ShrinkwrapModifier::new().with_target(high_poly.clone());
    let mut projected = shrink.apply(&base_quads)?;
    projected.update_normals();
    if config.weighted_normals {
        projected.apply_weighted_normals();
    }
    Ok(projected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use core_math::Vec3;

    #[test]
    fn test_fuse_primitives_remesh_polish_merges_two_cubes() {
        let a = Primitives::create_cube(1.5);
        let mut b = Primitives::create_cube(1.2);
        for v in b.vertices.values_mut() {
            v.position += Vec3::new(0.8, 0.3, 0.0);
        }
        let res = fuse_primitives_remesh_polish(
            &[a, b],
            &FuseRemeshConfig {
                voxel_size: 0.25,
                polish_iterations: 2,
                ..Default::default()
            },
        );
        assert!(res.is_ok());
        let mesh = res.expect("fused mesh");
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_retopo_and_project_preserves_nonempty_quads() {
        let sphere = Primitives::create_uv_sphere(1.2, 16, 12);
        let res = retopo_and_project(
            &sphere,
            &RetopoProjectConfig {
                target_quads: 120,
                relaxation_passes: 2,
                subdiv_iterations: 1,
                weighted_normals: true,
            },
        );
        assert!(res.is_ok());
        let mesh = res.expect("projected retopo mesh");
        assert!(!mesh.faces.is_empty());
    }
}
