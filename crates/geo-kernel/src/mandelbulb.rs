//! 3D Mandelbulb Fractal Distance Estimator, Orbit-Trap Look-Dev Masking,
//! Sparse VDB Level-Set Sampling, Surface-Nets Mesh Extraction, and SoA Displacer (v1.82.0).


use core_math::Vec3;
use serde::{Deserialize, Serialize};

use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use crate::openvdb::{VdbGrid, VdbGridType};

/// Parameters controlling 3D Mandelbulb fractal evaluation and bounded extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandelbulbParams {
    /// Fractal exponent power `n` (classic Mandelbulb = 8.0).
    pub power: f32,
    /// Maximum spherical-coordinate iterations.
    pub iterations: u32,
    /// Escape radius threshold (typically 2.0).
    pub bailout: f32,
    /// World-space radius/scale of the fractal.
    pub scale: f32,
    /// Voxel sampling resolution per axis for VDB / Mesh baking.
    pub resolution: usize,
}

impl Default for MandelbulbParams {
    fn default() -> Self {
        Self {
            power: 8.0,
            iterations: 8,
            bailout: 2.0,
            scale: 1.5,
            resolution: 48,
        }
    }
}

/// Evaluation sample returning signed distance, orbit-trap mask, and escape ratio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MandelbulbSample {
    pub distance: f32,
    pub orbit_trap: f32,
    pub escape_ratio: f32,
}

/// Evaluates the 3D Mandelbulb distance estimator and orbit-trap mask at `world_pos`.
#[must_use]
pub fn evaluate_mandelbulb(world_pos: Vec3, params: &MandelbulbParams) -> MandelbulbSample {
    let scale = params.scale.max(0.05);
    let p = world_pos / scale;
    let power = params.power.clamp(2.0, 24.0);
    let max_iter = params.iterations.clamp(1, 32);
    let bailout = params.bailout.clamp(1.2, 8.0);

    let mut z = p;
    let mut dr = 1.0_f32;
    let mut r = 0.0_f32;
    let mut min_trap = f32::MAX;
    let mut iters_done = 0_u32;

    for i in 0..max_iter {
        r = z.length();
        min_trap = min_trap.min(r);
        if r > bailout {
            break;
        }
        iters_done = i + 1;

        let safe_r = r.max(1e-6);
        let theta = (z.z / safe_r).clamp(-1.0, 1.0).acos();
        let phi = z.y.atan2(z.x);
        dr = safe_r.powf(power - 1.0) * power * dr + 1.0;

        let zr = safe_r.powf(power);
        let nt = theta * power;
        let np = phi * power;
        let (st, ct) = nt.sin_cos();
        let (sp, cp) = np.sin_cos();
        z = Vec3::new(st * cp, st * sp, ct) * zr + p;
    }

    let safe_r = r.max(1e-6);
    let dist = 0.5 * safe_r.ln() * safe_r / dr.max(1e-6);
    MandelbulbSample {
        distance: dist * scale,
        orbit_trap: min_trap.clamp(0.0, 1.0),
        escape_ratio: (iters_done as f32 / max_iter as f32).clamp(0.0, 1.0),
    }
}

/// Samples the Mandelbulb SDF into a sparse `VdbGrid` (`LevelSetSdf`) within `[-1.25*scale, 1.25*scale]^3`.
#[must_use]
pub fn generate_mandelbulb_vdb(params: &MandelbulbParams) -> VdbGrid {
    let res = params.resolution.clamp(16, 128);
    let half_bound = params.scale.max(0.05) * 1.25;
    let voxel_size = (2.0 * half_bound) / res as f32;
    let half_i = (res / 2) as i32;

    let mut grid = VdbGrid::new("Mandelbulb_SDF", voxel_size);
    grid.grid_type = VdbGridType::LevelSetSdf;
    grid.background_value = voxel_size * 4.0;

    let band = voxel_size * 3.0;
    for iz in -half_i..=half_i {
        for iy in -half_i..=half_i {
            for ix in -half_i..=half_i {
                let p = Vec3::new(ix as f32, iy as f32, iz as f32) * voxel_size;
                let sample = evaluate_mandelbulb(p, params);
                if sample.distance.abs() <= band {
                    grid.set_grid_voxel(ix, iy, iz, sample.distance);
                }
            }
        }
    }
    grid
}

/// Extracts a watertight Surface-Nets polygon `Mesh` with orbit-trap vertex colors from a Mandelbulb.
#[must_use]
pub fn generate_mandelbulb_mesh(params: &MandelbulbParams) -> Mesh {
    let grid = generate_mandelbulb_vdb(params);
    let mut mesh = grid.extract_isosurface(0.0);
    for v in mesh.vertices.values_mut() {
        let s = evaluate_mandelbulb(v.position, params);
        let t = s.orbit_trap;
        let e = s.escape_ratio;
        v.color = [
            (0.2 + 0.75 * t).clamp(0.0, 1.0),
            (0.35 + 0.55 * e).clamp(0.0, 1.0),
            (0.85 - 0.55 * t).clamp(0.0, 1.0),
            1.0,
        ];
    }
    mesh.update_normals();
    mesh
}

/// Non-destructive modifier that displaces mesh vertices using Mandelbulb distance & orbit-trap fields.
#[derive(Debug, Clone)]
pub struct MandelbulbDisplaceModifier {
    pub name: String,
    pub params: MandelbulbParams,
    pub strength: f32,
    pub enabled: bool,
}

impl MandelbulbDisplaceModifier {
    #[must_use]
    pub fn new(power: f32, iterations: u32, scale: f32, strength: f32) -> Self {
        Self {
            name: "Mandelbulb Displace".to_string(),
            params: MandelbulbParams {
                power,
                iterations,
                scale,
                ..Default::default()
            },
            strength,
            enabled: true,
        }
    }
}

impl Default for MandelbulbDisplaceModifier {
    fn default() -> Self {
        Self::new(8.0, 6, 1.2, 0.08)
    }
}

impl Modifier for MandelbulbDisplaceModifier {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        for v in out.vertices.values_mut() {
            let s = evaluate_mandelbulb(v.position, &self.params);
            let disp = (s.orbit_trap * 2.0 - 1.0) * self.strength;
            v.position += v.normal * disp;
        }
        out.update_normals();
        Ok(out)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if let Some(soa) = input.as_soa() {
            let new_pos: Vec<Vec3> = if soa.positions.len() >= 2048 {
                use rayon::prelude::*;
                soa.positions
                    .par_iter()
                    .enumerate()
                    .map(|(i, &p)| {
                        let s = evaluate_mandelbulb(p, &self.params);
                        let norm = soa.normals.get(i).copied().unwrap_or(Vec3::Y);
                        p + norm * ((s.orbit_trap * 2.0 - 1.0) * self.strength)
                    })
                    .collect()
            } else {
                soa.positions
                    .iter()
                    .enumerate()
                    .map(|(i, &p)| {
                        let s = evaluate_mandelbulb(p, &self.params);
                        let norm = soa.normals.get(i).copied().unwrap_or(Vec3::Y);
                        p + norm * ((s.orbit_trap * 2.0 - 1.0) * self.strength)
                    })
                    .collect()
            };
            return Ok(GeometryPayload::from_soa(
                soa.with_deformed_positions(new_pos),
            ));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry_payload::SoaMesh;
    use crate::primitives::Primitives;
    use std::sync::Arc;

    #[test]
    fn test_evaluate_mandelbulb_origin_is_inside_and_far_is_positive() {
        let params = MandelbulbParams::default();
        let origin = evaluate_mandelbulb(Vec3::ZERO, &params);
        let far = evaluate_mandelbulb(Vec3::new(10.0, 0.0, 0.0), &params);
        assert!(origin.distance <= 0.0);
        assert!(far.distance > 5.0);
    }

    #[test]
    fn test_generate_mandelbulb_mesh_extracts_nonempty_surface() {
        let params = MandelbulbParams {
            resolution: 24,
            ..Default::default()
        };
        let mesh = generate_mandelbulb_mesh(&params);
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_mandelbulb_displace_modifier_preserves_soa_index_sharing() {
        let sphere = Primitives::create_uv_sphere(1.0, 12, 10);
        let base_soa = Arc::new(SoaMesh::from_half_edge(&sphere));
        let base = GeometryPayload::Soa(Arc::clone(&base_soa));

        let m = MandelbulbDisplaceModifier::default();
        let out = m.evaluate_payload(&base).expect("mandelbulb displace");
        let out_soa = out.as_soa().expect("remains SoA");
        assert!(Arc::ptr_eq(&base_soa.indices, &out_soa.indices));
        assert!(!Arc::ptr_eq(&base_soa.positions, &out_soa.positions));
    }
}
