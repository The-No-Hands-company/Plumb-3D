//! NEMA Stepper Mounts, Pipe Saddle Clamps, Hex Standoff Spacers & 3D-Print Filament Cost Estimator.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use super::piping_structural::build_hollow_tube_rings;
use crate::boolean::BooleanOp;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Standard NEMA stepper motor frame sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NemaFrameSize {
    Nema17,
    Nema23,
    Nema34,
}

impl NemaFrameSize {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Nema17 => "NEMA 17 (42.3 mm / 31 mm pitch)",
            Self::Nema23 => "NEMA 23 (57.2 mm / 47.14 mm pitch)",
            Self::Nema34 => "NEMA 34 (86.0 mm / 69.6 mm pitch)",
        }
    }

    /// Returns `(plate_size_mm, hole_pitch_mm, pilot_dia_mm, bolt_dia_mm)`.
    pub fn specs_mm(&self) -> (f32, f32, f32, f32) {
        match self {
            Self::Nema17 => (42.3, 31.0, 22.0, 3.2),
            Self::Nema23 => (57.2, 47.14, 38.1, 5.2),
            Self::Nema34 => (86.0, 69.6, 73.0, 6.6),
        }
    }
}

/// Parameters for generating a NEMA stepper motor mounting faceplate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NemaMountParams {
    pub frame: NemaFrameSize,
    pub thickness_mm: f32,
    pub scale_factor: f32,
}

impl Default for NemaMountParams {
    fn default() -> Self {
        Self {
            frame: NemaFrameSize::Nema17,
            thickness_mm: 5.0,
            scale_factor: 40.0,
        }
    }
}

/// Generates a watertight NEMA stepper motor mounting plate with central pilot bore and 4 corner holes.
pub fn generate_nema_mount_plate(params: &NemaMountParams) -> Mesh {
    let (plate_mm, pitch_mm, pilot_mm, bolt_mm) = params.frame.specs_mm();
    let s = 0.001 * params.scale_factor.max(1.0);
    let hw = plate_mm * 0.5 * s;
    let half_t = (params.thickness_mm.max(1.0) * 0.5 * s).max(0.01);

    let mut plate = build_solid_prism(&[(-hw, -hw), (hw, -hw), (hw, hw), (-hw, hw)], -half_t, half_t);

    let r_pilot = (pilot_mm * 0.5 * s).max(0.02);
    let pilot_cut = build_solid_prism(&regular_polygon_ring(r_pilot, 28), -half_t * 2.0, half_t * 2.0);
    let r_bolt = (bolt_mm * 0.5 * s).max(0.01);
    let bolt_base = build_solid_prism(&regular_polygon_ring(r_bolt, 16), -half_t * 2.0, half_t * 2.0);
    let hp = pitch_mm * 0.5 * s;

    let mut cutters = vec![pilot_cut];
    for (bx, bz) in [(-hp, -hp), (hp, -hp), (hp, hp), (-hp, hp)] {
        let mut b = bolt_base.clone();
        for v in b.vertices.values_mut() {
            v.position += Vec3::new(bx, 0.0, bz);
        }
        cutters.push(b);
    }

    let merged_cutters = merge_meshes(&cutters);
    if let Ok(cut) = plate.boolean(&merged_cutters, BooleanOp::Difference) {
        plate = cut;
    }
    plate.update_face_weighted_normals(true);
    plate
}

/// Parameters for generating a U-shaped pipe/conduit saddle mounting clamp.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaddleClampParams {
    pub pipe_radius: f32,
    pub strap_thickness: f32,
    pub strap_width: f32,
    pub ear_length: f32,
}

impl Default for SaddleClampParams {
    fn default() -> Self {
        Self {
            pipe_radius: 0.30,
            strap_thickness: 0.06,
            strap_width: 0.28,
            ear_length: 0.25,
        }
    }
}

/// Generates a watertight U-shaped pipe/conduit saddle clamp.
pub fn generate_pipe_saddle_clamp(params: &SaddleClampParams) -> Mesh {
    let r_in = params.pipe_radius.max(0.05);
    let t = params.strap_thickness.clamp(0.01, r_in * 0.5);
    let r_out = r_in + t;
    let hw = (params.strap_width * 0.5).max(0.03);
    let ear = params.ear_length.max(0.05);

    let arc_segs = 14usize;
    let mut poly = Vec::with_capacity((arc_segs + 1) * 2 + 4);
    poly.push((-r_out - ear, 0.0));
    poly.push((-r_out - ear, t));
    for i in 0..=arc_segs {
        let a = std::f32::consts::PI * (1.0 - i as f32 / arc_segs as f32);
        poly.push((a.cos() * r_out, a.sin() * r_out));
    }
    poly.push((r_out + ear, t));
    poly.push((r_out + ear, 0.0));
    for i in (0..=arc_segs).rev() {
        let a = std::f32::consts::PI * (1.0 - i as f32 / arc_segs as f32);
        poly.push((a.cos() * r_in, a.sin() * r_in));
    }

    let mut mesh = Mesh::new();
    let front: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, hw))).collect();
    let back: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -hw))).collect();
    let n = poly.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a hexagonal standoff spacer nut.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HexSpacerParams {
    pub across_flats_radius: f32,
    pub bore_radius: f32,
    pub length: f32,
}

impl Default for HexSpacerParams {
    fn default() -> Self {
        Self {
            across_flats_radius: 0.22,
            bore_radius: 0.08,
            length: 0.45,
        }
    }
}

/// Generates a watertight hexagonal standoff spacer with central bore.
pub fn generate_hex_spacer(params: &HexSpacerParams) -> Mesh {
    let r_out = params.across_flats_radius.max(0.05);
    let r_in = params.bore_radius.clamp(0.01, r_out * 0.72);
    let half_l = (params.length * 0.5).max(0.02);
    let outer = regular_polygon_ring(r_out, 6);
    let inner = regular_polygon_ring(r_in, 6);
    build_hollow_tube_rings(&outer, &inner, half_l)
}

/// 3D-print filament & cost estimation inputs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilamentCostParams {
    pub volume_cm3: f32,
    pub infill_pct: f32,
    pub density_g_cm3: f32,
    pub spool_price_per_kg: f32,
    pub flow_rate_cm3_hr: f32,
}

impl Default for FilamentCostParams {
    fn default() -> Self {
        Self {
            volume_cm3: 45.0,
            infill_pct: 25.0,
            density_g_cm3: 1.24,
            spool_price_per_kg: 22.0,
            flow_rate_cm3_hr: 18.0,
        }
    }
}

/// Estimated 3D-print filament mass, length, cost, and duration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilamentCostResult {
    pub effective_volume_cm3: f32,
    pub mass_g: f32,
    pub filament_length_m: f32,
    pub material_cost: f32,
    pub print_hours: f32,
}

/// Estimates filament consumption, 1.75 mm filament length, cost, and print time.
pub fn compute_filament_cost(params: &FilamentCostParams) -> FilamentCostResult {
    let vol = params.volume_cm3.max(0.0);
    let infill_frac = params.infill_pct.clamp(0.0, 100.0) / 100.0;
    // Approximate 35% shell + remaining volume scaled by infill percentage
    let effective_vol = vol * (0.35 + 0.65 * infill_frac);
    let density = params.density_g_cm3.max(0.5);
    let mass_g = effective_vol * density;
    // 1.75 mm filament cross-section area = pi * (0.0875 cm)^2 = 0.0240528 cm^2
    let filament_length_m = (effective_vol / 0.024_052_8) / 100.0;
    let material_cost = (mass_g / 1000.0) * params.spool_price_per_kg.max(0.0);
    let print_hours = effective_vol / params.flow_rate_cm3_hr.max(1.0);

    FilamentCostResult {
        effective_volume_cm3: effective_vol,
        mass_g,
        filament_length_m,
        material_cost,
        print_hours,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_nema_clamp_and_spacer_should_create_valid_solids() {
        assert!(generate_nema_mount_plate(&NemaMountParams::default()).face_count() > 50);
        assert!(generate_pipe_saddle_clamp(&SaddleClampParams::default()).face_count() > 20);
        assert_eq!(generate_hex_spacer(&HexSpacerParams::default()).face_count(), 24);
    }

    #[test]
    fn test_compute_filament_cost_when_pla_should_return_positive_mass_and_cost() {
        let res = compute_filament_cost(&FilamentCostParams::default());
        assert!(res.mass_g > 20.0);
        assert!(res.filament_length_m > 5.0);
        assert!(res.material_cost > 0.1);
        assert!(res.print_hours > 0.5);
    }
}
