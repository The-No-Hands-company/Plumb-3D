//! Belleville Disc Springs, Rotary Cam Lobes, Ventilated Grille Plates & Beam Deflection Calculator.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use super::piping_structural::build_hollow_tube_rings;
use crate::boolean::BooleanOp;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Parameters for generating a conical Belleville disc spring washer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellevilleWasherParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub cone_height: f32,
    pub thickness: f32,
    pub segments: usize,
}

impl Default for BellevilleWasherParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.45,
            bore_radius: 0.16,
            cone_height: 0.09,
            thickness: 0.04,
            segments: 32,
        }
    }
}

/// Generates a watertight conical Belleville disc spring washer solid.
pub fn generate_belleville_washer(params: &BellevilleWasherParams) -> Mesh {
    let r_out = params.outer_radius.max(0.08);
    let r_in = params.bore_radius.clamp(0.02, r_out * 0.8);
    let h = params.cone_height.max(0.0);
    let t = params.thickness.max(0.008);
    let segs = params.segments.clamp(12, 64);

    let mut mesh = Mesh::new();
    let mut ob = Vec::with_capacity(segs);
    let mut ot = Vec::with_capacity(segs);
    let mut ib = Vec::with_capacity(segs);
    let mut it = Vec::with_capacity(segs);

    for i in 0..segs {
        let a = std::f32::consts::TAU * i as f32 / segs as f32;
        let (ca, sa) = (a.cos(), a.sin());
        ob.push(mesh.add_vertex(Vec3::new(ca * r_out, 0.0, sa * r_out)));
        ot.push(mesh.add_vertex(Vec3::new(ca * r_out, t, sa * r_out)));
        ib.push(mesh.add_vertex(Vec3::new(ca * r_in, h, sa * r_in)));
        it.push(mesh.add_vertex(Vec3::new(ca * r_in, h + t, sa * r_in)));
    }

    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = mesh.add_face(&[ob[i], ob[j], ot[j], ot[i]]);
        let _ = mesh.add_face(&[ib[i], it[i], it[j], ib[j]]);
        let _ = mesh.add_face(&[ot[i], ot[j], it[j], it[i]]);
        let _ = mesh.add_face(&[ob[i], ib[i], ib[j], ob[j]]);
    }
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a rotary eccentric cam lobe.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CamLobeParams {
    pub base_radius: f32,
    pub lift: f32,
    pub thickness: f32,
    pub bore_radius: f32,
    pub segments: usize,
}

impl Default for CamLobeParams {
    fn default() -> Self {
        Self {
            base_radius: 0.35,
            lift: 0.28,
            thickness: 0.18,
            bore_radius: 0.10,
            segments: 36,
        }
    }
}

/// Generates a watertight rotary cam lobe with smooth harmonic lift profile and central shaft bore.
pub fn generate_cam_lobe(params: &CamLobeParams) -> Mesh {
    let r_base = params.base_radius.max(0.08);
    let lift = params.lift.max(0.0);
    let r_bore = params.bore_radius.clamp(0.01, r_base * 0.78);
    let half_t = (params.thickness * 0.5).max(0.01);
    let segs = params.segments.clamp(16, 72);

    let mut outer = Vec::with_capacity(segs);
    let mut inner = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = std::f32::consts::TAU * i as f32 / segs as f32;
        // Smooth harmonic lobe over +/-90 deg around angle 0
        let lobe = if a.cos() > 0.0 {
            let u = a.cos();
            lift * u * u
        } else {
            0.0
        };
        let r = r_base + lobe;
        outer.push((a.cos() * r, a.sin() * r));
        inner.push((a.cos() * r_bore, a.sin() * r_bore));
    }

    build_hollow_tube_rings(&outer, &inner, half_t)
}

/// Parameters for generating a perforated ventilation grille plate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VentGrilleParams {
    pub width: f32,
    pub depth: f32,
    pub thickness: f32,
    pub rows: usize,
    pub cols: usize,
    pub hole_radius: f32,
}

impl Default for VentGrilleParams {
    fn default() -> Self {
        Self {
            width: 1.6,
            depth: 1.2,
            thickness: 0.08,
            rows: 3,
            cols: 4,
            hole_radius: 0.08,
        }
    }
}

/// Generates a watertight rectangular ventilation grille plate with a grid of circular airflow holes.
pub fn generate_vent_grille_plate(params: &VentGrilleParams) -> Mesh {
    let hw = params.width.max(0.2) * 0.5;
    let hd = params.depth.max(0.2) * 0.5;
    let half_t = (params.thickness * 0.5).max(0.01);
    let mut plate = build_solid_prism(&[(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)], -half_t, half_t);

    let rows = params.rows.clamp(1, 8);
    let cols = params.cols.clamp(1, 8);
    let r_hole = params.hole_radius.clamp(0.01, (hw.min(hd) / (rows.max(cols) as f32)) * 0.75);
    let cutter_base = build_solid_prism(&regular_polygon_ring(r_hole, 12), -half_t * 2.0, half_t * 2.0);

    let span_x = (hw * 1.4).max(0.05);
    let span_z = (hd * 1.4).max(0.05);
    let mut cutters = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        let pz = if rows == 1 {
            0.0
        } else {
            -span_z * 0.5 + span_z * (r as f32 / (rows - 1) as f32)
        };
        for c in 0..cols {
            let px = if cols == 1 {
                0.0
            } else {
                -span_x * 0.5 + span_x * (c as f32 / (cols - 1) as f32)
            };
            let mut hole = cutter_base.clone();
            for v in hole.vertices.values_mut() {
                v.position += Vec3::new(px, 0.0, pz);
            }
            cutters.push(hole);
        }
    }

    let merged_cutters = merge_meshes(&cutters);
    if let Ok(cut) = plate.boolean(&merged_cutters, BooleanOp::Difference) {
        plate = cut;
    }
    plate.update_face_weighted_normals(true);
    plate
}

/// Rectangular cantilever beam bending analysis result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamDeflectionResult {
    pub moment_of_inertia_mm4: f32,
    pub max_deflection_mm: f32,
    pub max_bending_stress_mpa: f32,
}

/// Computes tip deflection and max root bending stress for an end-loaded rectangular cantilever beam.
pub fn compute_cantilever_beam_deflection(
    length_mm: f32,
    load_n: f32,
    elastic_modulus_gpa: f32,
    width_mm: f32,
    height_mm: f32,
) -> BeamDeflectionResult {
    let l = length_mm.max(1.0);
    let f = load_n.max(0.0);
    let e_mpa = elastic_modulus_gpa.max(0.1) * 1000.0;
    let b = width_mm.max(0.5);
    let h = height_mm.max(0.5);

    let inertia_mm4 = (b * h * h * h) / 12.0;
    let max_deflection_mm = (f * l * l * l) / (3.0 * e_mpa * inertia_mm4);
    let max_bending_stress_mpa = (f * l * (h * 0.5)) / inertia_mm4;

    BeamDeflectionResult {
        moment_of_inertia_mm4: inertia_mm4,
        max_deflection_mm,
        max_bending_stress_mpa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_belleville_cam_and_grille_should_produce_valid_solids() {
        assert!(generate_belleville_washer(&BellevilleWasherParams::default()).face_count() > 100);
        assert!(generate_cam_lobe(&CamLobeParams::default()).face_count() > 100);
        assert!(generate_vent_grille_plate(&VentGrilleParams::default()).face_count() > 50);
    }

    #[test]
    fn test_compute_cantilever_beam_deflection_when_steel_bar_should_match_euler_bernoulli() {
        let res = compute_cantilever_beam_deflection(200.0, 100.0, 200.0, 20.0, 10.0);
        assert!((res.moment_of_inertia_mm4 - 1666.667).abs() < 1.0);
        assert!(res.max_deflection_mm > 0.7 && res.max_deflection_mm < 0.9);
        assert!((res.max_bending_stress_mpa - 60.0).abs() < 0.5);
    }
}
