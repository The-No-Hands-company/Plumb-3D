//! Ball Screw & Flanged Nut, Linear Guide Carriage Block, Idler Tensioner Bracket,
//! Cycloidal Pin-Wheel Ring, and Lead/Ball Screw Mechanics Calculator (v1.20.0).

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

fn add_annular_ring_y(
    mesh: &mut Mesh,
    center: Vec3,
    r_in: f32,
    r_out: f32,
    height: f32,
    segs: usize,
) {
    let segs = segs.clamp(8, 72);
    let half_h = height * 0.5;
    let mut b_in = Vec::with_capacity(segs);
    let mut b_out = Vec::with_capacity(segs);
    let mut t_in = Vec::with_capacity(segs);
    let mut t_out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        b_in.push(mesh.add_vertex(center + Vec3::new(r_in * ca, -half_h, r_in * sa)));
        b_out.push(mesh.add_vertex(center + Vec3::new(r_out * ca, -half_h, r_out * sa)));
        t_in.push(mesh.add_vertex(center + Vec3::new(r_in * ca, half_h, r_in * sa)));
        t_out.push(mesh.add_vertex(center + Vec3::new(r_out * ca, half_h, r_out * sa)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[t_in[i], t_out[i], t_out[next], t_in[next]]);
        let _ = mesh.add_face(&[b_in[i], b_in[next], b_out[next], b_out[i]]);
        let _ = mesh.add_face(&[b_in[i], t_in[i], t_in[next], b_in[next]]);
        let _ = mesh.add_face(&[b_out[i], b_out[next], t_out[next], t_out[i]]);
    }
}

// ─── Ball Screw & Flanged Nut Assembly ────────────────────────────────────────

/// Parameters for a ball screw shaft and flanged nut assembly.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallScrewParams {
    pub screw_diameter: f32,
    pub screw_length: f32,
    pub lead_pitch: f32,
    pub nut_outer_diameter: f32,
    pub nut_length: f32,
    pub flange_diameter: f32,
}

impl Default for BallScrewParams {
    fn default() -> Self {
        Self {
            screw_diameter: 0.16,
            screw_length: 1.20,
            lead_pitch: 0.05,
            nut_outer_diameter: 0.28,
            nut_length: 0.24,
            flange_diameter: 0.44,
        }
    }
}

/// Generates a grooved ball screw shaft with a flanged ball nut centered at the origin.
#[must_use]
pub fn generate_ball_screw(params: &BallScrewParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_screw = (params.screw_diameter * 0.5).max(0.015);
    let len = params.screw_length.max(0.15);
    let pitch = params.lead_pitch.clamp(0.01, 0.25);
    let r_nut = (params.nut_outer_diameter * 0.5).max(r_screw + 0.02);
    let nut_len = params.nut_length.clamp(0.04, len * 0.8);
    let r_flange = (params.flange_diameter * 0.5).max(r_nut + 0.02);

    // 1. Grooved screw shaft along Y
    let segs = 24usize;
    let rings_count = ((len / pitch) * 2.0).round().clamp(12.0, 96.0) as usize;
    let mut rings: Vec<Vec<VertexKey>> = Vec::with_capacity(rings_count + 1);
    for r_idx in 0..=rings_count {
        let u = r_idx as f32 / rings_count as f32;
        let y = (u - 0.5) * len;
        let groove = if r_idx % 2 == 0 { 1.0 } else { 0.86 };
        let r = r_screw * groove;
        let mut ring = Vec::with_capacity(segs);
        for s in 0..segs {
            let a = (s as f32 / segs as f32) * TAU;
            ring.push(mesh.add_vertex(Vec3::new(r * a.cos(), y, r * a.sin())));
        }
        rings.push(ring);
    }
    for r_idx in 0..rings_count {
        for s in 0..segs {
            let sn = (s + 1) % segs;
            let _ = mesh.add_face(&[
                rings[r_idx][s],
                rings[r_idx][sn],
                rings[r_idx + 1][sn],
                rings[r_idx + 1][s],
            ]);
        }
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        let bot_cap: Vec<VertexKey> = first.iter().copied().rev().collect();
        let _ = mesh.add_face(&bot_cap);
        let _ = mesh.add_face(last);
    }

    // 2. Flanged ball nut body + flange collar
    add_annular_ring_y(&mut mesh, Vec3::ZERO, r_screw * 1.04, r_nut, nut_len, 28);
    let flange_t = (nut_len * 0.22).max(0.02);
    add_annular_ring_y(
        &mut mesh,
        Vec3::new(0.0, nut_len * 0.5 - flange_t * 0.5, 0.0),
        r_nut * 0.98,
        r_flange,
        flange_t,
        28,
    );

    mesh.update_normals();
    mesh
}

// ─── Linear Guide Carriage Block ──────────────────────────────────────────────

/// Parameters for an MGN/HGH-style linear guide rail carriage block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearCarriageParams {
    pub length: f32,
    pub width: f32,
    pub height: f32,
    pub rail_slot_width: f32,
    pub rail_slot_depth: f32,
}

impl Default for LinearCarriageParams {
    fn default() -> Self {
        Self {
            length: 0.65,
            width: 0.48,
            height: 0.28,
            rail_slot_width: 0.20,
            rail_slot_depth: 0.12,
        }
    }
}

/// Generates a U-channel linear guide carriage block with top mounting pad and bolt bosses.
#[must_use]
pub fn generate_linear_carriage(params: &LinearCarriageParams) -> Mesh {
    let mut mesh = Mesh::new();
    let half_l = (params.length * 0.5).max(0.05);
    let hw = (params.width * 0.5).max(0.04);
    let h = params.height.max(0.04);
    let slot_hw = (params.rail_slot_width * 0.5).clamp(0.01, hw * 0.75);
    let slot_d = params.rail_slot_depth.clamp(0.01, h * 0.75);
    let shoulder = h * 0.85;

    let profile = [
        (-hw, 0.0),
        (-slot_hw, 0.0),
        (-slot_hw, slot_d),
        (slot_hw, slot_d),
        (slot_hw, 0.0),
        (hw, 0.0),
        (hw, shoulder),
        (hw * 0.85, h),
        (-hw * 0.85, h),
        (-hw, shoulder),
    ];

    let mut front = Vec::with_capacity(profile.len());
    let mut back = Vec::with_capacity(profile.len());
    for &(x, y) in &profile {
        front.push(mesh.add_vertex(Vec3::new(x, y, half_l)));
        back.push(mesh.add_vertex(Vec3::new(x, y, -half_l)));
    }
    let n = profile.len();
    for i in 0..n {
        let next = (i + 1) % n;
        let _ = mesh.add_face(&[back[i], back[next], front[next], front[i]]);
    }
    let bot_cap: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&front);

    // Four top M-bolt mounting bosses
    let boss_r = (hw * 0.14).max(0.015);
    let boss_h = (h * 0.12).max(0.01);
    for sx in [-1.0_f32, 1.0_f32] {
        for sz in [-1.0_f32, 1.0_f32] {
            add_cylinder_y(
                &mut mesh,
                Vec3::new(sx * hw * 0.58, h + boss_h * 0.5, sz * half_l * 0.58),
                boss_r,
                boss_h,
                14,
            );
        }
    }

    mesh.update_normals();
    mesh
}

// ─── Timing Belt Idler Tensioner Bracket ──────────────────────────────────────

/// Parameters for a U-shaped timing belt idler pulley & tensioner bracket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdlerBracketParams {
    pub pulley_diameter: f32,
    pub pulley_width: f32,
    pub bracket_length: f32,
    pub wall_thickness: f32,
}

impl Default for IdlerBracketParams {
    fn default() -> Self {
        Self {
            pulley_diameter: 0.30,
            pulley_width: 0.14,
            bracket_length: 0.52,
            wall_thickness: 0.04,
        }
    }
}

/// Generates a U-bracket timing belt tensioner with flanged idler pulley wheel and axle.
#[must_use]
pub fn generate_idler_bracket(params: &IdlerBracketParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_pulley = (params.pulley_diameter * 0.5).max(0.03);
    let pw = params.pulley_width.max(0.02);
    let len = params.bracket_length.max(r_pulley * 2.2);
    let wt = params.wall_thickness.max(0.01);

    // 1. Idler pulley drum + dual flanges
    add_cylinder_y(&mut mesh, Vec3::ZERO, r_pulley, pw, 28);
    let flange_t = (pw * 0.14).max(0.008);
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, pw * 0.5 + flange_t * 0.5, 0.0),
        r_pulley * 1.16,
        flange_t,
        28,
    );
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, -pw * 0.5 - flange_t * 0.5, 0.0),
        r_pulley * 1.16,
        flange_t,
        28,
    );

    // 2. Axle pin and top/bottom U-bracket arms + rear mounting block
    let arm_y = pw * 0.5 + flange_t + wt * 0.5 + 0.005;
    add_cylinder_y(&mut mesh, Vec3::ZERO, r_pulley * 0.25, arm_y * 2.0 + wt, 16);
    let arm_half_x = len * 0.5;
    let arm_half_z = r_pulley * 0.65;
    let arm_cx = len * 0.5 - r_pulley * 0.6;
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(arm_cx, arm_y, 0.0),
        Vec3::new(arm_half_x, wt * 0.5, arm_half_z),
    );
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(arm_cx, -arm_y, 0.0),
        Vec3::new(arm_half_x, wt * 0.5, arm_half_z),
    );
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(arm_cx + arm_half_x - wt * 0.5, 0.0, 0.0),
        Vec3::new(wt * 0.5, arm_y + wt * 0.5, arm_half_z),
    );

    mesh.update_normals();
    mesh
}

// ─── Cycloidal Pin-Wheel Ring ─────────────────────────────────────────────────

/// Parameters for a cycloidal reducer outer pin-wheel housing ring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CycloidalPinWheelParams {
    pub pin_count: usize,
    pub pitch_circle_diameter: f32,
    pub outer_diameter: f32,
    pub pin_diameter: f32,
    pub height: f32,
}

impl Default for CycloidalPinWheelParams {
    fn default() -> Self {
        Self {
            pin_count: 14,
            pitch_circle_diameter: 0.60,
            outer_diameter: 0.78,
            pin_diameter: 0.055,
            height: 0.16,
        }
    }
}

/// Generates a cycloidal reducer outer pin-wheel housing ring with internal roller pins.
#[must_use]
pub fn generate_cycloidal_pinwheel(params: &CycloidalPinWheelParams) -> Mesh {
    let mut mesh = Mesh::new();
    let pins = params.pin_count.clamp(6, 48);
    let r_pcd = (params.pitch_circle_diameter * 0.5).max(0.06);
    let r_pin = (params.pin_diameter * 0.5).clamp(0.005, r_pcd * 0.2);
    let r_out = (params.outer_diameter * 0.5).max(r_pcd + r_pin + 0.02);
    let h = params.height.max(0.02);

    add_annular_ring_y(&mut mesh, Vec3::ZERO, r_pcd, r_out, h, 48);
    for i in 0..pins {
        let a = (i as f32 / pins as f32) * TAU;
        add_cylinder_y(
            &mut mesh,
            Vec3::new(r_pcd * a.cos(), 0.0, r_pcd * a.sin()),
            r_pin,
            h * 0.94,
            14,
        );
    }

    mesh.update_normals();
    mesh
}

// ─── Lead / Ball Screw Mechanics Calculator ───────────────────────────────────

/// Engineering input for ball/lead screw torque, power, buckling & critical speed analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeadScrewCalcInput {
    pub root_diameter_mm: f32,
    pub lead_mm: f32,
    pub unsupported_length_mm: f32,
    pub axial_load_n: f32,
    pub efficiency: f32,
    pub rpm: f32,
    /// End-fixity factor C (0.25 fixed-free, 1.0 simple-simple, 2.0 fixed-simple, 4.0 fixed-fixed).
    pub end_fixity_factor: f32,
}

impl Default for LeadScrewCalcInput {
    fn default() -> Self {
        Self {
            root_diameter_mm: 16.0,
            lead_mm: 5.0,
            unsupported_length_mm: 800.0,
            axial_load_n: 2000.0,
            efficiency: 0.90,
            rpm: 600.0,
            end_fixity_factor: 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeadScrewCalcResult {
    pub driving_torque_nm: f32,
    pub mechanical_power_w: f32,
    pub linear_speed_mm_s: f32,
    pub critical_buckling_kn: f32,
    pub critical_speed_rpm: f32,
}

/// Computes ball/lead screw driving torque, linear speed, Euler buckling load, and critical RPM.
#[must_use]
pub fn compute_lead_screw_mechanics(input: &LeadScrewCalcInput) -> LeadScrewCalcResult {
    let d_mm = input.root_diameter_mm.max(2.0);
    let lead_mm = input.lead_mm.max(0.5);
    let len_mm = input.unsupported_length_mm.max(20.0);
    let load_n = input.axial_load_n.max(0.0);
    let eta = input.efficiency.clamp(0.15, 0.99);
    let rpm = input.rpm.max(0.0);
    let c_fix = input.end_fixity_factor.clamp(0.25, 4.0);

    let lead_m = lead_mm * 0.001;
    let torque = (load_n * lead_m) / (TAU * eta);
    let omega = rpm * TAU / 60.0;
    let power_w = torque * omega;
    let linear_mm_s = (rpm * lead_mm) / 60.0;

    // Steel E = 207,000 MPa (N/mm^2), I = pi * d^4 / 64 (mm^4)
    let area_moment = std::f32::consts::PI * d_mm.powi(4) / 64.0;
    let p_cr_n = (c_fix * std::f32::consts::PI.powi(2) * 207_000.0 * area_moment) / (len_mm * len_mm);
    // Critical speed approximation: Nc = C_fix_speed * 1.2e8 * d / L^2
    let n_cr = (c_fix.sqrt() * 1.1e8 * d_mm) / (len_mm * len_mm);

    LeadScrewCalcResult {
        driving_torque_nm: torque,
        mechanical_power_w: power_w,
        linear_speed_mm_s: linear_mm_s,
        critical_buckling_kn: p_cr_n * 0.001,
        critical_speed_rpm: n_cr,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_ball_screw_when_default_should_be_finite_and_non_empty() {
        let mesh = generate_ball_screw(&BallScrewParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_linear_carriage_when_default_should_be_finite() {
        let mesh = generate_linear_carriage(&LinearCarriageParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_idler_bracket_when_default_should_be_finite() {
        let mesh = generate_idler_bracket(&IdlerBracketParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_cycloidal_pinwheel_when_default_should_be_non_empty() {
        let mesh = generate_cycloidal_pinwheel(&CycloidalPinWheelParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_compute_lead_screw_mechanics_when_default_should_match_physics() {
        let res = compute_lead_screw_mechanics(&LeadScrewCalcInput::default());
        // T = (2000 * 0.005) / (2 * pi * 0.90) ≈ 1.768 N·m
        assert!((res.driving_torque_nm - 1.768).abs() < 0.05);
        assert!((res.linear_speed_mm_s - 50.0).abs() < 0.1);
        assert!(res.critical_buckling_kn > 5.0);
        assert!(res.critical_speed_rpm > 1000.0);
    }
}
