//! ISO 15552 Pneumatic Cylinder, Multi-Ridge Hose Barb Fitting, V-Block Fixture,
//! Knurled Thumb-Screw, and Pneumatic Cylinder Force/Air Calculator (v1.23.0).

use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

fn add_box_to_mesh(mesh: &mut Mesh, center: Vec3, half: Vec3) {
    let corners = [
        center + Vec3::new(-half.x, -half.y, -half.z),
        center + Vec3::new(half.x, -half.y, -half.z),
        center + Vec3::new(half.x, half.y, -half.z),
        center + Vec3::new(-half.x, half.y, -half.z),
        center + Vec3::new(-half.x, -half.y, half.z),
        center + Vec3::new(half.x, -half.y, half.z),
        center + Vec3::new(half.x, half.y, half.z),
        center + Vec3::new(-half.x, half.y, half.z),
    ];
    let v: Vec<VertexKey> = corners.iter().map(|&p| mesh.add_vertex(p)).collect();
    let _ = mesh.add_face(&[v[0], v[3], v[2], v[1]]);
    let _ = mesh.add_face(&[v[4], v[5], v[6], v[7]]);
    let _ = mesh.add_face(&[v[0], v[1], v[5], v[4]]);
    let _ = mesh.add_face(&[v[2], v[3], v[7], v[6]]);
    let _ = mesh.add_face(&[v[0], v[4], v[7], v[3]]);
    let _ = mesh.add_face(&[v[1], v[2], v[6], v[5]]);
}

fn add_cylinder_y(mesh: &mut Mesh, center: Vec3, radius: f32, height: f32, segs: usize) {
    let segs = segs.clamp(6, 64);
    let half_h = height * 0.5;
    let mut bot = Vec::with_capacity(segs);
    let mut top = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (x, z) = (radius * a.cos(), radius * a.sin());
        bot.push(mesh.add_vertex(center + Vec3::new(x, -half_h, z)));
        top.push(mesh.add_vertex(center + Vec3::new(x, half_h, z)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[bot[i], bot[next], top[next], top[i]]);
    }
    let bot_cap: Vec<VertexKey> = bot.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top);
}

fn add_frustum_y(
    mesh: &mut Mesh,
    y_bot: f32,
    y_top: f32,
    r_bot: f32,
    r_top: f32,
    segs: usize,
) {
    let segs = segs.clamp(6, 64);
    let mut bot = Vec::with_capacity(segs);
    let mut top = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        bot.push(mesh.add_vertex(Vec3::new(r_bot * ca, y_bot, r_bot * sa)));
        top.push(mesh.add_vertex(Vec3::new(r_top * ca, y_top, r_top * sa)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[bot[i], bot[next], top[next], top[i]]);
    }
    let bot_cap: Vec<VertexKey> = bot.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top);
}

// ─── ISO 15552 Pneumatic Cylinder ─────────────────────────────────────────────

/// Parameters for an ISO 15552 tie-rod pneumatic cylinder with extendable piston rod.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PneumaticCylinderParams {
    pub bore_diameter: f32,
    pub stroke_length: f32,
    pub rod_diameter: f32,
    pub rod_extension: f32,
}

impl Default for PneumaticCylinderParams {
    fn default() -> Self {
        Self {
            bore_diameter: 0.36,
            stroke_length: 0.70,
            rod_diameter: 0.11,
            rod_extension: 0.35,
        }
    }
}

/// Generates an ISO 15552 tie-rod pneumatic cylinder assembly along Y.
#[must_use]
pub fn generate_pneumatic_cylinder(params: &PneumaticCylinderParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_bore = (params.bore_diameter * 0.5).max(0.04);
    let barrel_len = params.stroke_length.max(0.12);
    let r_rod = (params.rod_diameter * 0.5).clamp(0.012, r_bore * 0.55);
    let ext = params.rod_extension.clamp(0.02, barrel_len);

    let cap_h = (r_bore * 0.45).max(0.03);
    let half_cap_w = r_bore * 1.25;
    let y_bot_cap = -barrel_len * 0.5 - cap_h * 0.5;
    let y_top_cap = barrel_len * 0.5 + cap_h * 0.5;

    // 1. Barrel, front/rear square end caps, and 4 tie rods
    add_cylinder_y(&mut mesh, Vec3::ZERO, r_bore * 1.08, barrel_len, 28);
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, y_bot_cap, 0.0),
        Vec3::new(half_cap_w, cap_h * 0.5, half_cap_w),
    );
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, y_top_cap, 0.0),
        Vec3::new(half_cap_w, cap_h * 0.5, half_cap_w),
    );

    let tie_off = half_cap_w * 0.78;
    let tie_r = (r_bore * 0.08).max(0.008);
    let tie_len = barrel_len + cap_h * 2.1;
    for sx in [-1.0_f32, 1.0_f32] {
        for sz in [-1.0_f32, 1.0_f32] {
            add_cylinder_y(&mut mesh, Vec3::new(sx * tie_off, 0.0, sz * tie_off), tie_r, tie_len, 10);
        }
    }

    // 2. Rod gland collar + extended piston rod
    let gland_y = barrel_len * 0.5 + cap_h + cap_h * 0.25;
    add_cylinder_y(&mut mesh, Vec3::new(0.0, gland_y, 0.0), r_rod * 1.55, cap_h * 0.5, 20);
    let rod_base_y = barrel_len * 0.5 + cap_h * 1.5;
    add_cylinder_y(&mut mesh, Vec3::new(0.0, rod_base_y + ext * 0.5, 0.0), r_rod, ext, 20);

    mesh.update_normals();
    mesh
}

// ─── Multi-Ridge Pneumatic Hose Barb Fitting ──────────────────────────────────

/// Parameters for a hex-body multi-ridge barbed pneumatic hose fitting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoseBarbParams {
    pub barb_outer_diameter: f32,
    pub hex_width: f32,
    pub barb_count: usize,
    pub barb_length: f32,
    pub thread_diameter: f32,
}

impl Default for HoseBarbParams {
    fn default() -> Self {
        Self {
            barb_outer_diameter: 0.16,
            hex_width: 0.28,
            barb_count: 3,
            barb_length: 0.34,
            thread_diameter: 0.18,
        }
    }
}

/// Generates a hex-wrench barbed pneumatic fitting along Y.
#[must_use]
pub fn generate_hose_barb(params: &HoseBarbParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_barb = (params.barb_outer_diameter * 0.5).max(0.015);
    let r_hex = (params.hex_width * 0.5).max(r_barb + 0.02);
    let barbs = params.barb_count.clamp(1, 6);
    let b_len = params.barb_length.max(0.06);
    let r_thread = (params.thread_diameter * 0.5).max(0.015);

    // Hex nut wrench collar (6 segments) + lower threaded stem
    let hex_h = (r_hex * 0.55).max(0.03);
    add_cylinder_y(&mut mesh, Vec3::ZERO, r_hex, hex_h, 6);
    let thread_h = (b_len * 0.45).max(0.04);
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, -hex_h * 0.5 - thread_h * 0.5, 0.0),
        r_thread,
        thread_h,
        18,
    );

    // Stepped conical hose barbs
    let seg_h = b_len / barbs as f32;
    let y0 = hex_h * 0.5;
    for i in 0..barbs {
        let yb = y0 + i as f32 * seg_h;
        let yt = yb + seg_h;
        add_frustum_y(&mut mesh, yb, yt, r_barb, r_barb * 0.72, 20);
    }

    mesh.update_normals();
    mesh
}

// ─── Precision Machinist V-Block Fixture ──────────────────────────────────────

/// Parameters for a 90° V-groove machinist inspection & clamping block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VBlockParams {
    pub width: f32,
    pub height: f32,
    pub length: f32,
    pub v_depth: f32,
}

impl Default for VBlockParams {
    fn default() -> Self {
        Self {
            width: 0.50,
            height: 0.42,
            length: 0.65,
            v_depth: 0.18,
        }
    }
}

/// Generates a precision 90° V-groove machinist block with side clamping slots.
#[must_use]
pub fn generate_v_block(params: &VBlockParams) -> Mesh {
    let mut mesh = Mesh::new();
    let hw = (params.width * 0.5).max(0.06);
    let h = params.height.max(0.06);
    let hl = (params.length * 0.5).max(0.06);
    let vd = params.v_depth.clamp(0.02, h * 0.65);

    let slot_in = hw * 0.78;
    let slot_y0 = h * 0.28;
    let slot_y1 = h * 0.55;
    let v_half_w = (vd).min(hw * 0.72);
    let relief_hw = hw * 0.25;
    let relief_h = h * 0.08;

    let profile = [
        (-hw, 0.0),
        (-relief_hw, 0.0),
        (-relief_hw, relief_h),
        (relief_hw, relief_h),
        (relief_hw, 0.0),
        (hw, 0.0),
        (hw, slot_y0),
        (slot_in, slot_y0),
        (slot_in, slot_y1),
        (hw, slot_y1),
        (hw, h),
        (v_half_w, h),
        (0.0, h - vd),
        (-v_half_w, h),
        (-hw, h),
        (-hw, slot_y1),
        (-slot_in, slot_y1),
        (-slot_in, slot_y0),
        (-hw, slot_y0),
    ];

    let n = profile.len();
    let mut front = Vec::with_capacity(n);
    let mut back = Vec::with_capacity(n);
    for &(x, y) in &profile {
        front.push(mesh.add_vertex(Vec3::new(x, y, hl)));
        back.push(mesh.add_vertex(Vec3::new(x, y, -hl)));
    }
    for i in 0..n {
        let next = (i + 1) % n;
        let _ = mesh.add_face(&[back[i], back[next], front[next], front[i]]);
    }
    let back_cap: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_cap);
    let _ = mesh.add_face(&front);

    mesh.update_normals();
    mesh
}

// ─── Knurled Thumb-Screw / Indexing Plunger Knob ──────────────────────────────

/// Parameters for a fluted/knurled grip thumb-screw with shoulder collar and shaft.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThumbScrewParams {
    pub head_diameter: f32,
    pub head_height: f32,
    pub flute_count: usize,
    pub shaft_diameter: f32,
    pub shaft_length: f32,
}

impl Default for ThumbScrewParams {
    fn default() -> Self {
        Self {
            head_diameter: 0.34,
            head_height: 0.14,
            flute_count: 14,
            shaft_diameter: 0.12,
            shaft_length: 0.42,
        }
    }
}

/// Generates a fluted/knurled thumb-screw along Y.
#[must_use]
pub fn generate_thumb_screw(params: &ThumbScrewParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_head = (params.head_diameter * 0.5).max(0.03);
    let hh = params.head_height.max(0.02);
    let flutes = params.flute_count.clamp(6, 32);
    let r_shaft = (params.shaft_diameter * 0.5).clamp(0.01, r_head * 0.7);
    let sl = params.shaft_length.max(0.04);

    let pts = flutes * 2;
    let mut bot = Vec::with_capacity(pts);
    let mut top = Vec::with_capacity(pts);
    for i in 0..pts {
        let a = (i as f32 / pts as f32) * TAU;
        let r = if i % 2 == 0 { r_head } else { r_head * 0.88 };
        let (x, z) = (r * a.cos(), r * a.sin());
        bot.push(mesh.add_vertex(Vec3::new(x, 0.0, z)));
        top.push(mesh.add_vertex(Vec3::new(x, hh, z)));
    }
    for i in 0..pts {
        let next = (i + 1) % pts;
        let _ = mesh.add_face(&[bot[i], bot[next], top[next], top[i]]);
    }
    let bot_cap: Vec<VertexKey> = bot.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top);

    add_cylinder_y(&mut mesh, Vec3::new(0.0, -sl * 0.5, 0.0), r_shaft, sl, 20);

    mesh.update_normals();
    mesh
}

// ─── Pneumatic Cylinder Force & Air Consumption Calculator ────────────────────

/// Engineering input for double-acting pneumatic cylinder sizing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PneumaticCalcInput {
    pub bore_diameter_mm: f32,
    pub rod_diameter_mm: f32,
    pub stroke_mm: f32,
    pub pressure_bar: f32,
    pub cycles_per_min: f32,
    pub efficiency: f32,
}

impl Default for PneumaticCalcInput {
    fn default() -> Self {
        Self {
            bore_diameter_mm: 50.0,
            rod_diameter_mm: 20.0,
            stroke_mm: 150.0,
            pressure_bar: 6.0,
            cycles_per_min: 20.0,
            efficiency: 0.85,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PneumaticCalcResult {
    pub push_force_n: f32,
    pub pull_force_n: f32,
    pub air_consumption_nl_min: f32,
}

/// Computes push force, retract force, and free-air consumption (NL/min).
#[must_use]
pub fn compute_pneumatic_cylinder(input: &PneumaticCalcInput) -> PneumaticCalcResult {
    let d_m = (input.bore_diameter_mm * 0.001).max(0.005);
    let d_rod_m = (input.rod_diameter_mm * 0.001).clamp(0.002, d_m * 0.8);
    let stroke_m = (input.stroke_mm * 0.001).max(0.005);
    let p_pa = input.pressure_bar.max(0.1) * 100_000.0;
    let eta = input.efficiency.clamp(0.3, 0.99);
    let cpm = input.cycles_per_min.max(0.0);

    let area_push = std::f32::consts::FRAC_PI_4 * d_m * d_m;
    let area_pull = area_push - (std::f32::consts::FRAC_PI_4 * d_rod_m * d_rod_m);
    let f_push = p_pa * area_push * eta;
    let f_pull = p_pa * area_pull * eta;

    // Free air per full cycle (push + pull) in normal liters: V_liters * (P_bar + 1.013) / 1.013
    let cycle_vol_l = (area_push + area_pull) * stroke_m * 1000.0;
    let compression_ratio = (input.pressure_bar.max(0.0) + 1.013) / 1.013;
    let air_nl_min = cycle_vol_l * compression_ratio * cpm;

    PneumaticCalcResult {
        push_force_n: f_push,
        pull_force_n: f_pull,
        air_consumption_nl_min: air_nl_min,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_pneumatic_cylinder_when_default_should_be_finite() {
        let mesh = generate_pneumatic_cylinder(&PneumaticCylinderParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_hose_barb_when_default_should_be_non_empty() {
        let mesh = generate_hose_barb(&HoseBarbParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_v_block_when_default_should_be_finite() {
        let mesh = generate_v_block(&VBlockParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_thumb_screw_when_default_should_be_finite() {
        let mesh = generate_thumb_screw(&ThumbScrewParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_compute_pneumatic_cylinder_when_50mm_6bar_should_match_physics() {
        let res = compute_pneumatic_cylinder(&PneumaticCalcInput::default());
        // Push = 6e5 * pi * 0.025^2 * 0.85 ≈ 1001.4 N
        assert!((res.push_force_n - 1001.4).abs() < 5.0);
        assert!(res.pull_force_n < res.push_force_n && res.pull_force_n > 750.0);
        assert!(res.air_consumption_nl_min > 50.0);
    }
}
