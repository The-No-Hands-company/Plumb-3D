//! Shaft Collars, Geneva Indexing Wheels, Tapered Funnels & Gear Train Calculator.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use super::piping_structural::build_hollow_tube_rings;
use crate::boolean::BooleanOp;
use crate::mesh::Mesh;
use core_math::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Parameters for generating a shaft collar with radial set-screw bore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShaftCollarParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub width: f32,
    pub set_screw_radius: f32,
}

impl Default for ShaftCollarParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.42,
            bore_radius: 0.18,
            width: 0.24,
            set_screw_radius: 0.05,
        }
    }
}

/// Generates a watertight shaft collar with a radial set-screw hole.
pub fn generate_shaft_collar(params: &ShaftCollarParams) -> Mesh {
    let r_out = params.outer_radius.max(0.08);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.78);
    let w = params.width.max(0.05);
    let segs = 32usize;

    let mut collar = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_bore, segs),
        w * 0.5,
    );

    let r_screw = params.set_screw_radius.clamp(0.01, w * 0.38);
    let mut screw_cut = build_solid_prism(&regular_polygon_ring(r_screw, 16), 0.0, r_out * 1.4);
    let rot = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2);
    for v in screw_cut.vertices.values_mut() {
        v.position = rot * v.position;
    }
    if let Ok(cut) = collar.boolean(&screw_cut, BooleanOp::Difference) {
        collar = cut;
    }
    collar.update_face_weighted_normals(true);
    collar
}

/// Parameters for generating an intermittent-motion Geneva indexing wheel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenevaWheelParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub thickness: f32,
    pub slot_count: usize,
    pub slot_width: f32,
    pub slot_depth: f32,
}

impl Default for GenevaWheelParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.85,
            bore_radius: 0.14,
            thickness: 0.16,
            slot_count: 6,
            slot_width: 0.10,
            slot_depth: 0.36,
        }
    }
}

/// Generates a watertight Geneva indexing wheel with `slot_count` radial drive slots.
pub fn generate_geneva_wheel(params: &GenevaWheelParams) -> Mesh {
    let r_out = params.outer_radius.max(0.2);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.45);
    let half_t = (params.thickness * 0.5).max(0.01);
    let slots = params.slot_count.clamp(3, 12);
    let sw = (params.slot_width * 0.5).clamp(0.01, r_out * 0.25);
    let sd = params.slot_depth.clamp(0.05, (r_out - r_bore) * 0.78);

    let r_slot_bot = (r_out - sd).max(r_bore + 0.03);
    let slot_half_ang = (sw / r_out).asin().clamp(0.02, 0.35);
    let sector = std::f32::consts::TAU / slots as f32;
    let arc_steps = 4usize;

    let mut outer = Vec::with_capacity(slots * (arc_steps + 3));
    for i in 0..slots {
        let center_a = sector * i as f32;
        // Slot bottom corners
        let a_in_r = (sw / r_slot_bot).asin().min(slot_half_ang);
        let a1 = center_a - a_in_r;
        let a2 = center_a + a_in_r;
        outer.push((a1.cos() * r_slot_bot, a1.sin() * r_slot_bot));
        outer.push((a2.cos() * r_slot_bot, a2.sin() * r_slot_bot));

        // Outer rim arc to next slot
        let arc_start = center_a + slot_half_ang;
        let arc_end = center_a + sector - slot_half_ang;
        for s in 0..=arc_steps {
            let a = arc_start + (arc_end - arc_start) * (s as f32 / arc_steps as f32);
            outer.push((a.cos() * r_out, a.sin() * r_out));
        }
    }

    let inner = regular_polygon_ring(r_bore, outer.len());
    build_hollow_tube_rings(&outer, &inner, half_t)
}

/// Parameters for generating a hollow tapered conical funnel or reducer transition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaperedFunnelParams {
    pub top_radius: f32,
    pub bottom_radius: f32,
    pub height: f32,
    pub wall_thickness: f32,
    pub segments: usize,
}

impl Default for TaperedFunnelParams {
    fn default() -> Self {
        Self {
            top_radius: 0.90,
            bottom_radius: 0.25,
            height: 1.00,
            wall_thickness: 0.06,
            segments: 32,
        }
    }
}

/// Generates a watertight hollow tapered conical funnel or reducer solid.
pub fn generate_tapered_funnel(params: &TaperedFunnelParams) -> Mesh {
    let r_top = params.top_radius.max(0.08);
    let r_bot = params.bottom_radius.max(0.05);
    let h = params.height.max(0.08);
    let t = params.wall_thickness.clamp(0.01, r_top.min(r_bot) * 0.65);
    let segs = params.segments.clamp(12, 64);

    let r_top_in = (r_top - t).max(0.01);
    let r_bot_in = (r_bot - t).max(0.01);

    let mut mesh = Mesh::new();
    let mut ob = Vec::with_capacity(segs);
    let mut ot = Vec::with_capacity(segs);
    let mut ib = Vec::with_capacity(segs);
    let mut it = Vec::with_capacity(segs);

    for i in 0..segs {
        let a = std::f32::consts::TAU * i as f32 / segs as f32;
        let (ca, sa) = (a.cos(), a.sin());
        ob.push(mesh.add_vertex(Vec3::new(ca * r_bot, 0.0, sa * r_bot)));
        ot.push(mesh.add_vertex(Vec3::new(ca * r_top, h, sa * r_top)));
        ib.push(mesh.add_vertex(Vec3::new(ca * r_bot_in, 0.0, sa * r_bot_in)));
        it.push(mesh.add_vertex(Vec3::new(ca * r_top_in, h, sa * r_top_in)));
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

/// Computed open belt drive kinematics & belt length.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeltDriveResult {
    pub ratio: f32,
    pub belt_length_mm: f32,
    pub small_wrap_deg: f32,
    pub driven_rpm: f32,
}

/// Computes open-belt length, small-pulley wrap angle, ratio, and driven RPM.
pub fn compute_belt_drive(
    d1_mm: f32,
    d2_mm: f32,
    center_distance_mm: f32,
    driver_rpm: f32,
) -> BeltDriveResult {
    let d1 = d1_mm.max(5.0);
    let d2 = d2_mm.max(5.0);
    let c = center_distance_mm.max((d1 + d2) * 0.55);
    let ratio = d2 / d1;
    let diff = d2 - d1;
    let belt_length_mm = 2.0 * c
        + std::f32::consts::FRAC_PI_2 * (d1 + d2)
        + (diff * diff) / (4.0 * c);
    let small_wrap_deg = 180.0 - 57.295_78 * (diff.abs() / c);
    let driven_rpm = driver_rpm.max(0.0) / ratio;

    BeltDriveResult {
        ratio,
        belt_length_mm,
        small_wrap_deg,
        driven_rpm,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_collar_geneva_and_funnel_should_produce_valid_solids() {
        assert!(generate_shaft_collar(&ShaftCollarParams::default()).face_count() > 50);
        assert!(generate_geneva_wheel(&GenevaWheelParams::default()).face_count() > 50);
        assert_eq!(generate_tapered_funnel(&TaperedFunnelParams::default()).face_count(), 32 * 4);
    }

    #[test]
    fn test_compute_belt_drive_when_2_to_1_should_halve_rpm() {
        let res = compute_belt_drive(40.0, 80.0, 150.0, 1200.0);
        assert!((res.ratio - 2.0).abs() < 1e-4);
        assert!(res.belt_length_mm > 480.0 && res.belt_length_mm < 510.0);
        assert!((res.driven_rpm - 600.0).abs() < 1e-2);
    }
}
