//! Power Transmission & Mechanical Assemblies: Gears, Pulleys, Bearings, O-Rings & Knobs.

use super::fasteners::regular_polygon_ring;
use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Parameters for generating a parametric spur gear solid with central bore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpurGearParams {
    pub num_teeth: usize,
    pub module_size: f32,
    pub thickness: f32,
    pub bore_radius: f32,
}

impl Default for SpurGearParams {
    fn default() -> Self {
        Self {
            num_teeth: 20,
            module_size: 0.05,
            thickness: 0.16,
            bore_radius: 0.14,
        }
    }
}

/// Generates a watertight spur gear solid with involute-approximated trapezoidal teeth and a central bore.
pub fn generate_spur_gear_solid(params: &SpurGearParams) -> Mesh {
    let z = params.num_teeth.clamp(6, 96);
    let m = params.module_size.clamp(0.005, 1.0);
    let pitch_r = 0.5 * m * z as f32;
    let r_out = pitch_r + m;
    let r_root = (pitch_r - 1.25 * m).max(0.01);
    let r_bore = params.bore_radius.clamp(0.004, r_root * 0.85);
    let half_t = (params.thickness * 0.5).max(0.005);

    let total_pts = z * 4;
    let mut outer = Vec::with_capacity(total_pts);
    let mut inner = Vec::with_capacity(total_pts);

    for i in 0..z {
        let base_a = std::f32::consts::TAU * i as f32 / z as f32;
        let tooth_step = std::f32::consts::TAU / z as f32;
        let angles_radii = [
            (base_a + tooth_step * 0.00, r_root),
            (base_a + tooth_step * 0.22, r_root),
            (base_a + tooth_step * 0.34, r_out),
            (base_a + tooth_step * 0.66, r_out),
        ];
        for (a, r) in angles_radii {
            outer.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            inner.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    build_hollow_tube_rings(&outer, &inner, half_t)
}

/// Parameters for generating a flanged timing/belt pulley solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PulleyParams {
    pub pitch_radius: f32,
    pub bore_radius: f32,
    pub belt_width: f32,
    pub flange_thickness: f32,
    pub flange_overhang: f32,
    pub tooth_count: usize,
}

impl Default for PulleyParams {
    fn default() -> Self {
        Self {
            pitch_radius: 0.45,
            bore_radius: 0.10,
            belt_width: 0.24,
            flange_thickness: 0.04,
            flange_overhang: 0.07,
            tooth_count: 24,
        }
    }
}

/// Generates a watertight flanged timing pulley solid with twin retaining flanges and central bore.
pub fn generate_pulley_solid(params: &PulleyParams) -> Mesh {
    let r_pitch = params.pitch_radius.max(0.08);
    let r_bore = params.bore_radius.clamp(0.01, r_pitch * 0.7);
    let bw = params.belt_width.max(0.04);
    let ft = params.flange_thickness.max(0.01);
    let r_flange = r_pitch + params.flange_overhang.max(0.01);
    let z = params.tooth_count.clamp(8, 64);

    let pts = z * 2;
    let r_valley = (r_pitch - 0.025).max(r_bore + 0.02);
    let mut hub_outer = Vec::with_capacity(pts);
    let mut hub_inner = Vec::with_capacity(pts);
    for i in 0..pts {
        let a = std::f32::consts::TAU * i as f32 / pts as f32;
        let r = if i % 2 == 0 { r_pitch } else { r_valley };
        hub_outer.push((a.cos() * r, a.sin() * r));
        hub_inner.push((a.cos() * r_bore, a.sin() * r_bore));
    }
    let hub = build_hollow_tube_rings(&hub_outer, &hub_inner, bw * 0.5);

    let fl_outer = regular_polygon_ring(r_flange, 32);
    let fl_inner = regular_polygon_ring(r_bore, 32);
    let mut fl_top = build_hollow_tube_rings(&fl_outer, &fl_inner, ft * 0.5);
    let mut fl_bot = fl_top.clone();
    let y_shift = bw * 0.5 + ft * 0.5;
    for v in fl_top.vertices.values_mut() {
        v.position.y += y_shift;
    }
    for v in fl_bot.vertices.values_mut() {
        v.position.y -= y_shift;
    }

    let mut out = merge_meshes(&[hub, fl_top, fl_bot]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating an ISO deep-groove ball bearing assembly solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BearingParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub width: f32,
    pub ball_count: usize,
}

impl Default for BearingParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.55,
            bore_radius: 0.20,
            width: 0.22,
            ball_count: 8,
        }
    }
}

/// Generates a watertight ball bearing solid with inner race, outer race, and rolling balls.
pub fn generate_bearing_solid(params: &BearingParams) -> Mesh {
    let r_out = params.outer_radius.max(0.1);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.6);
    let w = params.width.max(0.04);
    let span = r_out - r_bore;
    let r_race_mid = (r_out + r_bore) * 0.5;
    let r_inner_out = r_bore + span * 0.28;
    let r_outer_in = r_out - span * 0.28;
    let segs = 32usize;

    let inner_race = build_hollow_tube_rings(
        &regular_polygon_ring(r_inner_out, segs),
        &regular_polygon_ring(r_bore, segs),
        w * 0.5,
    );
    let outer_race = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_outer_in, segs),
        w * 0.5,
    );

    let mut parts = vec![inner_race, outer_race];
    let n_balls = params.ball_count.clamp(4, 24);
    let ball_r = ((r_outer_in - r_inner_out) * 0.52).min(w * 0.42).max(0.01);
    let ball_template = crate::primitives::Primitives::create_uv_sphere(ball_r, 12, 10);
    for i in 0..n_balls {
        let a = std::f32::consts::TAU * i as f32 / n_balls as f32;
        let offset = Vec3::new(a.cos() * r_race_mid, 0.0, a.sin() * r_race_mid);
        let mut b = ball_template.clone();
        for v in b.vertices.values_mut() {
            v.position += offset;
        }
        parts.push(b);
    }

    let mut out = merge_meshes(&parts);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a toroidal O-ring / circular gasket seal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ORingParams {
    pub major_radius: f32,
    pub cord_radius: f32,
    pub major_segments: usize,
    pub minor_segments: usize,
}

impl Default for ORingParams {
    fn default() -> Self {
        Self {
            major_radius: 0.50,
            cord_radius: 0.06,
            major_segments: 36,
            minor_segments: 16,
        }
    }
}

/// Generates a watertight toroidal O-ring seal solid.
pub fn generate_oring_solid(params: &ORingParams) -> Mesh {
    let r_maj = params.major_radius.max(0.04);
    let r_min = params.cord_radius.clamp(0.005, r_maj * 0.45);
    let maj_s = params.major_segments.clamp(12, 72);
    let min_s = params.minor_segments.clamp(8, 32);

    let mut mesh = Mesh::new();
    let mut rings = Vec::with_capacity(maj_s);
    for i in 0..maj_s {
        let theta = std::f32::consts::TAU * i as f32 / maj_s as f32;
        let dir = Vec3::new(theta.cos(), 0.0, theta.sin());
        let center = dir * r_maj;
        let mut ring = Vec::with_capacity(min_s);
        for j in 0..min_s {
            let phi = std::f32::consts::TAU * j as f32 / min_s as f32;
            let pos = center + dir * (phi.cos() * r_min) + Vec3::Y * (phi.sin() * r_min);
            ring.push(mesh.add_vertex(pos));
        }
        rings.push(ring);
    }
    for i in 0..maj_s {
        let inx = (i + 1) % maj_s;
        for j in 0..min_s {
            let jnx = (j + 1) % min_s;
            let _ = mesh.add_face(&[rings[i][j], rings[inx][j], rings[inx][jnx], rings[i][jnx]]);
        }
    }
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a knurled control knob with central shaft bore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnurledKnobParams {
    pub outer_radius: f32,
    pub height: f32,
    pub knurl_count: usize,
    pub knurl_depth: f32,
    pub bore_radius: f32,
}

impl Default for KnurledKnobParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.45,
            height: 0.35,
            knurl_count: 24,
            knurl_depth: 0.035,
            bore_radius: 0.10,
        }
    }
}

/// Generates a watertight straight-knurled cylindrical knob with a central shaft bore.
pub fn generate_knurled_knob_solid(params: &KnurledKnobParams) -> Mesh {
    let r_out = params.outer_radius.max(0.05);
    let depth = params.knurl_depth.clamp(0.002, r_out * 0.25);
    let r_in_knurl = r_out - depth;
    let r_bore = params.bore_radius.clamp(0.005, r_in_knurl * 0.8);
    let half_h = (params.height * 0.5).max(0.02);
    let k_count = params.knurl_count.clamp(8, 64);
    let total_pts = k_count * 2;

    let mut outer = Vec::with_capacity(total_pts);
    let mut inner = Vec::with_capacity(total_pts);
    for i in 0..total_pts {
        let a = std::f32::consts::TAU * i as f32 / total_pts as f32;
        let r = if i % 2 == 0 { r_out } else { r_in_knurl };
        outer.push((a.cos() * r, a.sin() * r));
        inner.push((a.cos() * r_bore, a.sin() * r_bore));
    }

    build_hollow_tube_rings(&outer, &inner, half_h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_transmission_solids() {
        assert!(generate_spur_gear_solid(&SpurGearParams::default()).face_count() > 80);
        assert!(generate_pulley_solid(&PulleyParams::default()).face_count() > 200);
        assert!(generate_bearing_solid(&BearingParams::default()).face_count() > 200);
        assert_eq!(generate_oring_solid(&ORingParams::default()).face_count(), 36 * 16);
        assert!(generate_knurled_knob_solid(&KnurledKnobParams::default()).face_count() > 100);
    }
}
