//! Deep-Groove Ball Bearing, Pillow Block Housing, Stepped Drive Shaft,
//! Set-Screw Shaft Collar, and Shaft Torsion & Shear Stress Calculator (v1.24.0).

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

fn add_annulus_y(
    mesh: &mut Mesh,
    center: Vec3,
    inner_r: f32,
    outer_r: f32,
    height: f32,
    segs: usize,
) {
    let segs = segs.clamp(8, 72);
    let half_h = height * 0.5;
    let mut ib = Vec::with_capacity(segs);
    let mut it = Vec::with_capacity(segs);
    let mut ob = Vec::with_capacity(segs);
    let mut ot = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        ib.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, -half_h, inner_r * sa)));
        it.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, half_h, inner_r * sa)));
        ob.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, -half_h, outer_r * sa)));
        ot.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, half_h, outer_r * sa)));
    }
    for i in 0..segs {
        let n = (i + 1) % segs;
        let _ = mesh.add_face(&[ob[i], ob[n], ot[n], ot[i]]);
        let _ = mesh.add_face(&[ib[n], ib[i], it[i], it[n]]);
        let _ = mesh.add_face(&[it[i], ot[i], ot[n], it[n]]);
        let _ = mesh.add_face(&[ib[n], ob[n], ob[i], ib[i]]);
    }
}

fn add_annulus_z(
    mesh: &mut Mesh,
    center: Vec3,
    inner_r: f32,
    outer_r: f32,
    depth: f32,
    segs: usize,
) {
    let segs = segs.clamp(8, 72);
    let half_d = depth * 0.5;
    let mut ib = Vec::with_capacity(segs);
    let mut it = Vec::with_capacity(segs);
    let mut ob = Vec::with_capacity(segs);
    let mut ot = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        ib.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, inner_r * sa, -half_d)));
        it.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, inner_r * sa, half_d)));
        ob.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, outer_r * sa, -half_d)));
        ot.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, outer_r * sa, half_d)));
    }
    for i in 0..segs {
        let n = (i + 1) % segs;
        let _ = mesh.add_face(&[ob[i], ob[n], ot[n], ot[i]]);
        let _ = mesh.add_face(&[ib[n], ib[i], it[i], it[n]]);
        let _ = mesh.add_face(&[it[i], ot[i], ot[n], it[n]]);
        let _ = mesh.add_face(&[ib[n], ob[n], ob[i], ib[i]]);
    }
}

fn add_sphere_at(mesh: &mut Mesh, center: Vec3, radius: f32, stacks: usize, slices: usize) {
    let stacks = stacks.clamp(4, 16);
    let slices = slices.clamp(6, 24);
    let south = mesh.add_vertex(center + Vec3::new(0.0, -radius, 0.0));
    let north = mesh.add_vertex(center + Vec3::new(0.0, radius, 0.0));
    let mut rings = Vec::with_capacity(stacks - 1);
    for st in 1..stacks {
        let phi = -std::f32::consts::FRAC_PI_2
            + (st as f32 / stacks as f32) * std::f32::consts::PI;
        let (y, r) = (radius * phi.sin(), radius * phi.cos());
        let mut ring = Vec::with_capacity(slices);
        for sl in 0..slices {
            let theta = (sl as f32 / slices as f32) * TAU;
            ring.push(mesh.add_vertex(center + Vec3::new(r * theta.cos(), y, r * theta.sin())));
        }
        rings.push(ring);
    }
    for sl in 0..slices {
        let n = (sl + 1) % slices;
        let _ = mesh.add_face(&[south, rings[0][n], rings[0][sl]]);
        let last = rings.len() - 1;
        let _ = mesh.add_face(&[north, rings[last][sl], rings[last][n]]);
    }
    for st in 0..(rings.len() - 1) {
        for sl in 0..slices {
            let n = (sl + 1) % slices;
            let _ = mesh.add_face(&[
                rings[st][sl],
                rings[st][n],
                rings[st + 1][n],
                rings[st + 1][sl],
            ]);
        }
    }
}

/// Parameters for a deep-groove radial ball bearing (aligned along Y).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallBearingParams {
    pub bore_diameter: f32,
    pub outer_diameter: f32,
    pub width: f32,
    pub ball_count: usize,
    pub segments: usize,
}

impl Default for BallBearingParams {
    fn default() -> Self {
        Self {
            bore_diameter: 20.0,
            outer_diameter: 47.0,
            width: 14.0,
            ball_count: 8,
            segments: 36,
        }
    }
}

/// Generates a deep-groove radial ball bearing with inner/outer races and rolling balls.
#[must_use]
pub fn generate_ball_bearing(params: &BallBearingParams) -> Mesh {
    let mut mesh = Mesh::new();
    let bore_r = (params.bore_diameter * 0.5).clamp(1.0, 200.0);
    let outer_r = (params.outer_diameter * 0.5).clamp(bore_r + 3.0, 400.0);
    let width = params.width.clamp(2.0, 150.0);
    let segs = params.segments.clamp(16, 72);
    let balls = params.ball_count.clamp(4, 24);

    let radial_span = outer_r - bore_r;
    let inner_race_outer_r = bore_r + radial_span * 0.28;
    let outer_race_inner_r = outer_r - radial_span * 0.28;
    let pitch_r = (inner_race_outer_r + outer_race_inner_r) * 0.5;
    let ball_r = ((outer_race_inner_r - inner_race_outer_r) * 0.48).min(width * 0.42);

    add_annulus_y(&mut mesh, Vec3::ZERO, bore_r, inner_race_outer_r, width, segs);
    add_annulus_y(&mut mesh, Vec3::ZERO, outer_race_inner_r, outer_r, width, segs);
    for i in 0..balls {
        let a = (i as f32 / balls as f32) * TAU;
        let center = Vec3::new(pitch_r * a.cos(), 0.0, pitch_r * a.sin());
        add_sphere_at(&mut mesh, center, ball_r, 6, 10);
    }
    mesh
}

/// Parameters for a UCP-style pillow block bearing housing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PillowBlockParams {
    pub shaft_diameter: f32,
    pub center_height: f32,
    pub base_length: f32,
    pub base_width: f32,
    pub base_thickness: f32,
    pub bolt_spacing: f32,
    pub segments: usize,
}

impl Default for PillowBlockParams {
    fn default() -> Self {
        Self {
            shaft_diameter: 20.0,
            center_height: 33.3,
            base_length: 127.0,
            base_width: 38.0,
            base_thickness: 14.0,
            bolt_spacing: 95.0,
            segments: 32,
        }
    }
}

/// Generates a pillow block bearing housing with slotted mounting base and through-bore.
#[must_use]
pub fn generate_pillow_block(params: &PillowBlockParams) -> Mesh {
    let mut mesh = Mesh::new();
    let bore_r = (params.shaft_diameter * 0.5).clamp(2.0, 120.0);
    let housing_outer_r = (bore_r * 1.85).clamp(bore_r + 5.0, 220.0);
    let base_l = params.base_length.clamp(housing_outer_r * 2.4, 500.0);
    let base_w = params.base_width.clamp(8.0, 200.0);
    let base_t = params.base_thickness.clamp(3.0, 80.0);
    let center_h = params.center_height.clamp(base_t + bore_r + 2.0, 250.0);
    let bolt_span = params.bolt_spacing.clamp(housing_outer_r * 2.1, base_l - 12.0);
    let segs = params.segments.clamp(16, 64);

    // Mounting base plate resting on Y = 0
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_t * 0.5, 0.0),
        Vec3::new(base_l * 0.5, base_t * 0.5, base_w * 0.5),
    );
    // Support web connecting base to bearing ring
    let web_h = (center_h - base_t).max(2.0);
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_t + web_h * 0.5, 0.0),
        Vec3::new(housing_outer_r * 0.88, web_h * 0.5, base_w * 0.42),
    );
    // Cylindrical bearing housing ring along Z
    add_annulus_z(
        &mut mesh,
        Vec3::new(0.0, center_h, 0.0),
        bore_r,
        housing_outer_r,
        base_w * 0.92,
        segs,
    );
    // Two raised bolt bosses on the base ears
    let boss_r = (base_w * 0.22).clamp(3.0, 18.0);
    for side in [-1.0_f32, 1.0] {
        add_cylinder_y(
            &mut mesh,
            Vec3::new(side * bolt_span * 0.5, base_t + 1.0, 0.0),
            boss_r,
            2.0,
            16,
        );
    }
    mesh
}

/// Parameters for a stepped precision drive shaft (aligned along Y).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteppedShaftParams {
    pub main_diameter: f32,
    pub main_length: f32,
    pub step_diameter: f32,
    pub step_length: f32,
    pub groove_width: f32,
    pub groove_depth: f32,
    pub segments: usize,
}

impl Default for SteppedShaftParams {
    fn default() -> Self {
        Self {
            main_diameter: 24.0,
            main_length: 60.0,
            step_diameter: 18.0,
            step_length: 30.0,
            groove_width: 2.0,
            groove_depth: 1.2,
            segments: 32,
        }
    }
}

/// Generates a symmetric stepped drive shaft with circlip grooves on both end journals.
#[must_use]
pub fn generate_stepped_shaft(params: &SteppedShaftParams) -> Mesh {
    let mut mesh = Mesh::new();
    let main_r = (params.main_diameter * 0.5).clamp(2.0, 150.0);
    let main_l = params.main_length.clamp(4.0, 600.0);
    let step_r = (params.step_diameter * 0.5).clamp(1.5, main_r - 0.5);
    let step_l = params.step_length.clamp(4.0, 300.0);
    let groove_w = params.groove_width.clamp(0.5, step_l * 0.3);
    let groove_r = (step_r - params.groove_depth.clamp(0.2, step_r * 0.4)).max(0.8);
    let segs = params.segments.clamp(12, 64);

    // Central main journal
    add_cylinder_y(&mut mesh, Vec3::ZERO, main_r, main_l, segs);

    // Symmetric stepped journals with retaining ring groove
    let inner_seg_l = (step_l * 0.65).max(1.0);
    let outer_seg_l = (step_l - inner_seg_l - groove_w).max(1.0);
    for side in [-1.0_f32, 1.0] {
        let y_inner = side * (main_l * 0.5 + inner_seg_l * 0.5);
        add_cylinder_y(&mut mesh, Vec3::new(0.0, y_inner, 0.0), step_r, inner_seg_l, segs);

        let y_groove = side * (main_l * 0.5 + inner_seg_l + groove_w * 0.5);
        add_cylinder_y(&mut mesh, Vec3::new(0.0, y_groove, 0.0), groove_r, groove_w, segs);

        let y_outer = side * (main_l * 0.5 + inner_seg_l + groove_w + outer_seg_l * 0.5);
        add_cylinder_y(&mut mesh, Vec3::new(0.0, y_outer, 0.0), step_r, outer_seg_l, segs);
    }
    mesh
}

/// Parameters for a set-screw clamping collar (aligned along Y).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClampingCollarParams {
    pub bore_diameter: f32,
    pub outer_diameter: f32,
    pub width: f32,
    pub set_screw_diameter: f32,
    pub segments: usize,
}

impl Default for ClampingCollarParams {
    fn default() -> Self {
        Self {
            bore_diameter: 16.0,
            outer_diameter: 28.0,
            width: 12.0,
            set_screw_diameter: 5.0,
            segments: 32,
        }
    }
}

/// Generates a clamping shaft collar with a radial set-screw boss.
#[must_use]
pub fn generate_clamping_collar(params: &ClampingCollarParams) -> Mesh {
    let mut mesh = Mesh::new();
    let bore_r = (params.bore_diameter * 0.5).clamp(1.5, 150.0);
    let outer_r = (params.outer_diameter * 0.5).clamp(bore_r + 2.0, 250.0);
    let width = params.width.clamp(3.0, 120.0);
    let screw_r = (params.set_screw_diameter * 0.5).clamp(1.0, width * 0.42);
    let segs = params.segments.clamp(12, 64);

    add_annulus_y(&mut mesh, Vec3::ZERO, bore_r, outer_r, width, segs);
    // Radial set-screw boss protruding on +X
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(outer_r + screw_r * 0.45, 0.0, 0.0),
        Vec3::new(screw_r * 0.55, screw_r * 1.15, screw_r * 1.15),
    );
    mesh
}

/// Input parameters for solid/hollow circular shaft torsion calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShaftTorsionInput {
    /// Applied torque (N·m).
    pub torque_nm: f32,
    /// Outer shaft diameter (mm).
    pub outer_diameter_mm: f32,
    /// Inner bore diameter (mm, 0 for solid shaft).
    pub inner_diameter_mm: f32,
    /// Active shaft length (mm).
    pub length_mm: f32,
    /// Shear modulus G (GPa, ~79.3 GPa for steel, ~26 GPa for aluminum).
    pub shear_modulus_gpa: f32,
    /// Allowable shear yield strength (MPa, ~145 MPa for mild steel).
    pub allowable_shear_mpa: f32,
}

impl Default for ShaftTorsionInput {
    fn default() -> Self {
        Self {
            torque_nm: 85.0,
            outer_diameter_mm: 20.0,
            inner_diameter_mm: 0.0,
            length_mm: 300.0,
            shear_modulus_gpa: 79.3,
            allowable_shear_mpa: 145.0,
        }
    }
}

/// Output results from circular shaft torsion analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShaftTorsionResult {
    pub polar_moment_mm4: f32,
    pub max_shear_stress_mpa: f32,
    pub twist_angle_deg: f32,
    pub safety_factor: f32,
}

/// Computes polar moment of inertia, max shear stress, twist angle, and safety factor.
#[must_use]
pub fn compute_shaft_torsion(input: &ShaftTorsionInput) -> ShaftTorsionResult {
    let d_o = input.outer_diameter_mm.max(0.5);
    let d_i = input.inner_diameter_mm.clamp(0.0, d_o - 0.1);
    let r_o = d_o * 0.5;
    let torque_nmm = input.torque_nm.abs() * 1000.0;
    let length_mm = input.length_mm.max(1.0);
    let g_mpa = input.shear_modulus_gpa.max(1.0) * 1000.0;

    let j_mm4 = (std::f32::consts::PI / 32.0) * (d_o.powi(4) - d_i.powi(4));
    let tau_mpa = (torque_nmm * r_o) / j_mm4.max(1e-6);
    let theta_rad = (torque_nmm * length_mm) / (g_mpa * j_mm4.max(1e-6));
    let twist_deg = theta_rad.to_degrees();
    let sf = if tau_mpa > 1e-6 {
        input.allowable_shear_mpa.max(1.0) / tau_mpa
    } else {
        999.0
    };

    ShaftTorsionResult {
        polar_moment_mm4: j_mm4,
        max_shear_stress_mpa: tau_mpa,
        twist_angle_deg: twist_deg,
        safety_factor: sf,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ball_bearing_generates_nonempty_mesh() {
        let mesh = generate_ball_bearing(&BallBearingParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_pillow_block_generates_nonempty_mesh() {
        let mesh = generate_pillow_block(&PillowBlockParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!(mx.y > mn.y && mn.y >= -1e-4);
    }

    #[test]
    fn test_stepped_shaft_span_matches_expected_length() {
        let params = SteppedShaftParams::default();
        let mesh = generate_stepped_shaft(&params);
        let (mn, mx) = mesh.bounding_box();
        let total = mx.y - mn.y;
        let expected = params.main_length + 2.0 * params.step_length;
        assert!((total - expected).abs() < 1e-3);
    }

    #[test]
    fn test_clamping_collar_generates_nonempty_mesh() {
        let mesh = generate_clamping_collar(&ClampingCollarParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_compute_shaft_torsion_steel_solid_shaft() {
        let res = compute_shaft_torsion(&ShaftTorsionInput::default());
        assert!(res.polar_moment_mm4 > 15_000.0);
        assert!(res.max_shear_stress_mpa > 50.0 && res.max_shear_stress_mpa < 60.0);
        assert!(res.twist_angle_deg > 0.5 && res.twist_angle_deg < 2.0);
        assert!(res.safety_factor > 2.0);
    }
}
