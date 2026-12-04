//! Core & Cavity Mold Block Splitter
//!
//! Generates mold base tooling plates (A-Side Cavity & B-Side Core) with
//! volumetric thermal shrinkage scale compensation and parting stroke ejection spacing.

use core_math::Vec3;

use super::config::MoldToolingConfig;
use crate::mesh::Mesh;
use crate::primitives::create_cube;

/// Result of separating a part into Core and Cavity mold plates
#[derive(Debug, Clone)]
pub struct MoldSplitResult {
    /// B-Side Core Plate mesh (lower mold block containing core ribs/bosses)
    pub core_plate: Mesh,
    /// A-Side Cavity Plate mesh (upper mold block defining exterior cosmetic surface)
    pub cavity_plate: Mesh,
    /// Applied isotropic thermal shrinkage compensation factor (e.g. 1.006 for +0.6%)
    pub shrinkage_scale: f32,
    /// Mold base dimensions [width, depth, height] in mm
    pub mold_base_dimensions_mm: Vec3,
    /// Parting plane Z elevation
    pub parting_plane_z: f32,
    /// Exploded mold opening offset along pull direction in mm
    pub stroke_offset_mm: f32,
}

/// Generate Cavity and Core mold block plates from a molded part mesh
#[must_use = "handle or propagate the result"]
pub fn generate_mold_plates(
    mesh: &Mesh,
    config: &MoldToolingConfig,
) -> Result<MoldSplitResult, String> {
    if mesh.vertices.is_empty() || mesh.faces.is_empty() {
        return Err("Cannot generate mold tooling from empty mesh".into());
    }

    // 1. Calculate part bounding box
    let mut aabb_min = Vec3::splat(f32::INFINITY);
    let mut aabb_max = Vec3::splat(f32::NEG_INFINITY);

    for v in mesh.vertices.values() {
        aabb_min = aabb_min.min(v.position);
        aabb_max = aabb_max.max(v.position);
    }

    let size = aabb_max - aabb_min;
    let center = (aabb_min + aabb_max) * 0.5;

    // 2. Thermal Shrinkage Compensation Scale
    // Tooling cavity must be slightly larger to compensate for cooling plastic contraction
    let shrinkage_fraction = config.material.shrinkage_fraction();
    let shrinkage_scale = 1.0 + shrinkage_fraction;

    let margin = (config.mold_base_margin_mm * 1e-3).max(0.01);
    let block_w = (size.x * shrinkage_scale) + 2.0 * margin;
    let block_d = (size.y * shrinkage_scale) + 2.0 * margin;
    let block_h = ((size.z * shrinkage_scale) + 2.0 * margin) * 0.5;

    let parting_z = center.z;
    let stroke = config.parting_stroke_offset_mm * 1e-3;

    // 3. Create Upper Cavity Plate Block (A-Side)
    let mut cavity_mesh = create_cube(1.0);
    scale_and_translate_mesh(
        &mut cavity_mesh,
        Vec3::new(block_w, block_d, block_h),
        Vec3::new(center.x, center.y, parting_z + block_h * 0.5 + stroke),
    );

    // 4. Create Lower Core Plate Block (B-Side)
    let mut core_mesh = create_cube(1.0);
    scale_and_translate_mesh(
        &mut core_mesh,
        Vec3::new(block_w, block_d, block_h),
        Vec3::new(center.x, center.y, parting_z - block_h * 0.5 - stroke),
    );

    let dims_mm = Vec3::new(block_w * 1000.0, block_d * 1000.0, block_h * 2.0 * 1000.0);

    Ok(MoldSplitResult {
        core_plate: core_mesh,
        cavity_plate: cavity_mesh,
        shrinkage_scale,
        mold_base_dimensions_mm: dims_mm,
        parting_plane_z: parting_z,
        stroke_offset_mm: config.parting_stroke_offset_mm,
    })
}

fn scale_and_translate_mesh(mesh: &mut Mesh, scale: Vec3, translation: Vec3) {
    for v in mesh.vertices.values_mut() {
        v.position = v.position * scale + translation;
    }
}
