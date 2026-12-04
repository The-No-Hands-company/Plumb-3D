//! DIN-35 Mounting Rails, Flanged Bushings, Parabolic Reflectors & ISO Bolt Torque Estimator.

use super::fasteners::regular_polygon_ring;
use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Parameters for generating an EN 50022 / IEC 60715 DIN-35 top-hat mounting rail.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DinRailParams {
    pub length: f32,
    pub rail_width: f32,
    pub rail_height: f32,
    pub wall_thickness: f32,
}

impl Default for DinRailParams {
    fn default() -> Self {
        Self {
            length: 3.0,
            rail_width: 0.70,
            rail_height: 0.16,
            wall_thickness: 0.03,
        }
    }
}

/// Generates a watertight DIN-35 top-hat mounting rail along the Z axis.
pub fn generate_din_rail(params: &DinRailParams) -> Mesh {
    let w = params.rail_width.max(0.2);
    let h = params.rail_height.max(0.06);
    let t = params.wall_thickness.clamp(0.01, h * 0.35);
    let half_l = (params.length * 0.5).max(0.1);
    let hw = w * 0.5;
    let inner_hw = (hw * 0.68).max(t * 2.0);

    let poly = [
        (-hw, h), (-inner_hw, h), (-inner_hw, t), (inner_hw, t), (inner_hw, h), (hw, h),
        (hw, h - t), (inner_hw + t, h - t), (inner_hw + t, 0.0),
        (-inner_hw - t, 0.0), (-inner_hw - t, h - t), (-hw, h - t),
    ];

    let mut mesh = Mesh::new();
    let front: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_l))).collect();
    let back: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_l))).collect();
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

/// Parameters for generating a flanged sleeve bearing / bushing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlangedBushingParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub flange_radius: f32,
    pub flange_thickness: f32,
    pub total_length: f32,
}

impl Default for FlangedBushingParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.24,
            bore_radius: 0.14,
            flange_radius: 0.36,
            flange_thickness: 0.06,
            total_length: 0.45,
        }
    }
}

/// Generates a watertight flanged sleeve bearing / bushing solid.
pub fn generate_flanged_bushing(params: &FlangedBushingParams) -> Mesh {
    let r_out = params.outer_radius.max(0.05);
    let r_bore = params.bore_radius.clamp(0.01, r_out * 0.85);
    let r_fl = params.flange_radius.max(r_out + 0.02);
    let t_fl = params.flange_thickness.clamp(0.01, params.total_length * 0.5);
    let len = params.total_length.max(t_fl + 0.02);
    let sleeve_len = (len - t_fl).max(0.01);
    let segs = 28usize;

    let mut flange = build_hollow_tube_rings(
        &regular_polygon_ring(r_fl, segs),
        &regular_polygon_ring(r_bore, segs),
        t_fl * 0.5,
    );
    for v in flange.vertices.values_mut() {
        v.position.y += t_fl * 0.5;
    }

    let mut sleeve = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_bore, segs),
        sleeve_len * 0.5,
    );
    for v in sleeve.vertices.values_mut() {
        v.position.y -= sleeve_len * 0.5;
    }

    let mut out = merge_meshes(&[flange, sleeve]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a thick-walled parabolic reflector dish.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParabolicDishParams {
    pub rim_radius: f32,
    pub focal_length: f32,
    pub wall_thickness: f32,
    pub radial_segments: usize,
    pub ring_segments: usize,
}

impl Default for ParabolicDishParams {
    fn default() -> Self {
        Self {
            rim_radius: 1.0,
            focal_length: 0.65,
            wall_thickness: 0.06,
            radial_segments: 28,
            ring_segments: 10,
        }
    }
}

/// Generates a watertight thick-walled parabolic dish reflector solid.
pub fn generate_parabolic_dish(params: &ParabolicDishParams) -> Mesh {
    let r_max = params.rim_radius.max(0.1);
    let f = params.focal_length.max(0.05);
    let t = params.wall_thickness.clamp(0.01, r_max * 0.3);
    let rad_s = params.radial_segments.clamp(12, 64);
    let ring_s = params.ring_segments.clamp(3, 24);

    let mut mesh = Mesh::new();
    let mut top_rings = Vec::with_capacity(ring_s + 1);
    let mut bot_rings = Vec::with_capacity(ring_s + 1);

    for ir in 0..=ring_s {
        let r = r_max * (ir as f32 / ring_s as f32).max(0.04);
        let y_top = (r * r) / (4.0 * f);
        let y_bot = y_top - t;
        let mut tr = Vec::with_capacity(rad_s);
        let mut br = Vec::with_capacity(rad_s);
        for ia in 0..rad_s {
            let a = std::f32::consts::TAU * ia as f32 / rad_s as f32;
            tr.push(mesh.add_vertex(Vec3::new(a.cos() * r, y_top, a.sin() * r)));
            br.push(mesh.add_vertex(Vec3::new(a.cos() * r, y_bot, a.sin() * r)));
        }
        top_rings.push(tr);
        bot_rings.push(br);
    }

    for ir in 0..ring_s {
        for ia in 0..rad_s {
            let ian = (ia + 1) % rad_s;
            let _ = mesh.add_face(&[top_rings[ir][ia], top_rings[ir + 1][ia], top_rings[ir + 1][ian], top_rings[ir][ian]]);
            let _ = mesh.add_face(&[bot_rings[ir][ia], bot_rings[ir][ian], bot_rings[ir + 1][ian], bot_rings[ir + 1][ia]]);
        }
    }
    for ia in 0..rad_s {
        let ian = (ia + 1) % rad_s;
        let _ = mesh.add_face(&[top_rings[ring_s][ia], bot_rings[ring_s][ia], bot_rings[ring_s][ian], top_rings[ring_s][ian]]);
    }
    let _ = mesh.add_face(&top_rings[0]);
    let mut center_bot = bot_rings[0].clone();
    center_bot.reverse();
    let _ = mesh.add_face(&center_bot);
    mesh.update_face_weighted_normals(true);
    mesh
}

/// ISO Metric bolt steel property classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoltPropertyClass {
    Class8_8,
    Class10_9,
    Class12_9,
}

impl BoltPropertyClass {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Class8_8 => "Class 8.8 (640 MPa yield)",
            Self::Class10_9 => "Class 10.9 (940 MPa yield)",
            Self::Class12_9 => "Class 12.9 (1100 MPa yield)",
        }
    }

    pub fn yield_mpa(&self) -> f32 {
        match self {
            Self::Class8_8 => 640.0,
            Self::Class10_9 => 940.0,
            Self::Class12_9 => 1100.0,
        }
    }
}

/// Computed ISO bolt tightening torque & preload values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoltTorqueResult {
    pub preload_kn: f32,
    pub torque_nm: f32,
    pub torque_ft_lbf: f32,
}

/// Computes recommended bolt tightening torque and clamp preload (`75%` of proof/yield on tensile stress area).
pub fn compute_bolt_torque(
    nominal_dia_mm: f32,
    pitch_mm: f32,
    class: BoltPropertyClass,
    nut_factor_k: f32,
) -> BoltTorqueResult {
    let d = nominal_dia_mm.clamp(2.0, 48.0);
    let p = pitch_mm.clamp(0.3, 5.0);
    let d_stress = (d - 0.9382 * p).max(1.0);
    let area_mm2 = std::f32::consts::FRAC_PI_4 * d_stress * d_stress;
    let preload_n = 0.75 * class.yield_mpa() * area_mm2;
    let torque_nm = nut_factor_k.clamp(0.08, 0.35) * (d * 0.001) * preload_n;

    BoltTorqueResult {
        preload_kn: preload_n * 0.001,
        torque_nm,
        torque_ft_lbf: torque_nm * 0.737_562,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_din_rail_bushing_and_dish_should_produce_valid_solids() {
        assert!(generate_din_rail(&DinRailParams::default()).face_count() >= 14);
        assert!(generate_flanged_bushing(&FlangedBushingParams::default()).face_count() > 100);
        assert!(generate_parabolic_dish(&ParabolicDishParams::default()).face_count() > 400);
    }

    #[test]
    fn test_compute_bolt_torque_when_m10_class_8_8_should_match_engineering_range() {
        let res = compute_bolt_torque(10.0, 1.5, BoltPropertyClass::Class8_8, 0.20);
        assert!(res.torque_nm > 40.0 && res.torque_nm < 70.0);
        assert!(res.preload_kn > 20.0);
    }
}
