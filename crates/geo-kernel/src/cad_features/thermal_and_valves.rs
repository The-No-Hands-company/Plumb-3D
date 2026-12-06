//! Butterfly Valve, Plate-Fin Heat Exchanger Core, Centrifugal Impeller,
//! Dovetail Optical Slide, and Darcy-Weisbach Pipe Flow Loss Calculator (v1.19.0).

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

// ─── Butterfly Valve Disc & Seat Body ─────────────────────────────────────────

/// Parameters for a wafer-style butterfly valve body, stem, and rotatable disc.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButterflyValveParams {
    pub bore_diameter: f32,
    pub outer_diameter: f32,
    pub body_length: f32,
    pub disc_angle_deg: f32,
    pub stem_diameter: f32,
    pub segments: usize,
}

impl Default for ButterflyValveParams {
    fn default() -> Self {
        Self {
            bore_diameter: 0.40,
            outer_diameter: 0.56,
            body_length: 0.22,
            disc_angle_deg: 25.0,
            stem_diameter: 0.05,
            segments: 36,
        }
    }
}

/// Generates a butterfly valve body ring with rotatable disc and vertical stem shaft.
#[must_use]
pub fn generate_valve_butterfly(params: &ButterflyValveParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_in = (params.bore_diameter * 0.5).max(0.03);
    let r_out = (params.outer_diameter * 0.5).max(r_in + 0.02);
    let half_l = (params.body_length * 0.5).max(0.02);
    let segs = params.segments.clamp(12, 72);

    // 1. Annular seat body aligned along Z axis
    let mut f_in = Vec::with_capacity(segs);
    let mut f_out = Vec::with_capacity(segs);
    let mut b_in = Vec::with_capacity(segs);
    let mut b_out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        f_in.push(mesh.add_vertex(Vec3::new(r_in * ca, r_in * sa, half_l)));
        f_out.push(mesh.add_vertex(Vec3::new(r_out * ca, r_out * sa, half_l)));
        b_in.push(mesh.add_vertex(Vec3::new(r_in * ca, r_in * sa, -half_l)));
        b_out.push(mesh.add_vertex(Vec3::new(r_out * ca, r_out * sa, -half_l)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[f_in[i], f_out[i], f_out[next], f_in[next]]);
        let _ = mesh.add_face(&[b_in[i], b_in[next], b_out[next], b_out[i]]);
        let _ = mesh.add_face(&[b_in[i], f_in[i], f_in[next], b_in[next]]);
        let _ = mesh.add_face(&[b_out[i], b_out[next], f_out[next], f_out[i]]);
    }

    // 2. Rotatable disc inside bore (rotated around Y stem axis)
    let disc_r = r_in * 0.96;
    let disc_half_t = (r_in * 0.08).max(0.008);
    let angle = params.disc_angle_deg.clamp(0.0, 90.0).to_radians();
    let (ca, sa) = (angle.cos(), angle.sin());
    let mut d_front = Vec::with_capacity(segs);
    let mut d_back = Vec::with_capacity(segs);
    for i in 0..segs {
        let phi = (i as f32 / segs as f32) * TAU;
        let lx = disc_r * phi.cos();
        let ly = disc_r * phi.sin();
        let rot = |lz: f32| Vec3::new(lx * ca + lz * sa, ly, -lx * sa + lz * ca);
        d_front.push(mesh.add_vertex(rot(disc_half_t)));
        d_back.push(mesh.add_vertex(rot(-disc_half_t)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[d_back[i], d_back[next], d_front[next], d_front[i]]);
    }
    let back_cap: Vec<VertexKey> = d_back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_cap);
    let _ = mesh.add_face(&d_front);

    // 3. Through-stem shaft along Y
    let stem_r = (params.stem_diameter * 0.5).clamp(0.006, r_out * 0.35);
    add_cylinder_y(&mut mesh, Vec3::ZERO, stem_r, r_out * 2.5, 16);

    mesh.update_normals();
    mesh
}

// ─── Plate-Fin Heat Exchanger Core ────────────────────────────────────────────

/// Parameters for a stacked plate-fin heat exchanger core.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinStackParams {
    pub fin_count: usize,
    pub fin_width: f32,
    pub fin_depth: f32,
    pub fin_thickness: f32,
    pub fin_pitch: f32,
}

impl Default for FinStackParams {
    fn default() -> Self {
        Self {
            fin_count: 10,
            fin_width: 0.60,
            fin_depth: 0.45,
            fin_thickness: 0.014,
            fin_pitch: 0.055,
        }
    }
}

/// Generates a stacked plate-fin heat exchanger core with twin tie-rods.
#[must_use]
pub fn generate_fin_stack(params: &FinStackParams) -> Mesh {
    let mut mesh = Mesh::new();
    let n = params.fin_count.clamp(2, 48);
    let hw = (params.fin_width * 0.5).max(0.03);
    let hd = (params.fin_depth * 0.5).max(0.03);
    let ht = (params.fin_thickness * 0.5).max(0.002);
    let pitch = params.fin_pitch.max(ht * 2.5);
    let total_h = (n - 1) as f32 * pitch;

    for i in 0..n {
        let y = -total_h * 0.5 + i as f32 * pitch;
        add_box_to_mesh(&mut mesh, Vec3::new(0.0, y, 0.0), Vec3::new(hw, ht, hd));
    }

    // Twin fluid/tie tubes passing through the fin stack
    let tube_r = (hw.min(hd) * 0.14).max(0.012);
    let tube_h = total_h + pitch * 1.4;
    add_cylinder_y(&mut mesh, Vec3::new(-hw * 0.45, 0.0, 0.0), tube_r, tube_h, 16);
    add_cylinder_y(&mut mesh, Vec3::new(hw * 0.45, 0.0, 0.0), tube_r, tube_h, 16);

    mesh.update_normals();
    mesh
}

// ─── Centrifugal Impeller Rotor Wheel ─────────────────────────────────────────

/// Parameters for a centrifugal impeller rotor wheel with swept radial vanes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CentrifugalImpellerParams {
    pub blade_count: usize,
    pub outer_diameter: f32,
    pub hub_diameter: f32,
    pub blade_height: f32,
    pub blade_thickness: f32,
    pub twist_deg: f32,
}

impl Default for CentrifugalImpellerParams {
    fn default() -> Self {
        Self {
            blade_count: 7,
            outer_diameter: 0.72,
            hub_diameter: 0.22,
            blade_height: 0.16,
            blade_thickness: 0.02,
            twist_deg: 32.0,
        }
    }
}

/// Generates a centrifugal impeller wheel with back shroud, central hub, and curved blades.
#[must_use]
pub fn generate_centrifugal_impeller(params: &CentrifugalImpellerParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_out = (params.outer_diameter * 0.5).max(0.08);
    let r_hub = (params.hub_diameter * 0.5).clamp(0.02, r_out * 0.6);
    let blade_h = params.blade_height.max(0.02);
    let half_bt = (params.blade_thickness * 0.5).max(0.003);
    let shroud_h = (blade_h * 0.22).max(0.01);
    let blades = params.blade_count.clamp(3, 24);
    let twist_rad = params.twist_deg.clamp(-65.0, 65.0).to_radians();

    // 1. Back shroud plate and central hub boss
    add_cylinder_y(&mut mesh, Vec3::new(0.0, -shroud_h * 0.5, 0.0), r_out, shroud_h, 36);
    add_cylinder_y(&mut mesh, Vec3::new(0.0, blade_h * 0.5, 0.0), r_hub, blade_h, 24);

    // 2. Curved swept impeller vanes (3 radial stations per vane)
    let r_start = r_hub * 0.95;
    let r_end = r_out * 0.96;
    for b in 0..blades {
        let base_a = (b as f32 / blades as f32) * TAU;
        let steps = 4usize;
        let mut inner_l = Vec::with_capacity(steps + 1);
        let mut inner_r = Vec::with_capacity(steps + 1);
        let mut outer_l = Vec::with_capacity(steps + 1);
        let mut outer_r = Vec::with_capacity(steps + 1);

        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let r = r_start + (r_end - r_start) * u;
            let a = base_a + twist_rad * u * u;
            let dir = Vec3::new(a.cos(), 0.0, a.sin());
            let perp = Vec3::new(-a.sin(), 0.0, a.cos()) * half_bt;
            let p_bot = dir * r;
            let p_top = p_bot + Vec3::new(0.0, blade_h, 0.0);
            inner_l.push(mesh.add_vertex(p_bot - perp));
            inner_r.push(mesh.add_vertex(p_bot + perp));
            outer_l.push(mesh.add_vertex(p_top - perp));
            outer_r.push(mesh.add_vertex(p_top + perp));
        }
        for s in 0..steps {
            let _ = mesh.add_face(&[inner_l[s], inner_l[s + 1], outer_l[s + 1], outer_l[s]]);
            let _ = mesh.add_face(&[inner_r[s], outer_r[s], outer_r[s + 1], inner_r[s + 1]]);
            let _ = mesh.add_face(&[outer_l[s], outer_l[s + 1], outer_r[s + 1], outer_r[s]]);
        }
        let _ = mesh.add_face(&[inner_l[0], outer_l[0], outer_r[0], inner_r[0]]);
        let _ = mesh.add_face(&[inner_l[steps], inner_r[steps], outer_r[steps], outer_l[steps]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Dovetail Optical / Linear Stage Slide ────────────────────────────────────

/// Parameters for a precision trapezoidal dovetail optical/linear stage rail.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DovetailSlideParams {
    pub length: f32,
    pub base_width: f32,
    pub dovetail_top_width: f32,
    pub height: f32,
    pub dovetail_angle_deg: f32,
}

impl Default for DovetailSlideParams {
    fn default() -> Self {
        Self {
            length: 0.90,
            base_width: 0.42,
            dovetail_top_width: 0.34,
            height: 0.16,
            dovetail_angle_deg: 60.0,
        }
    }
}

/// Generates a precision dovetail optical/linear stage slide extruded along Z.
#[must_use]
pub fn generate_dovetail_slide(params: &DovetailSlideParams) -> Mesh {
    let mut mesh = Mesh::new();
    let half_l = (params.length * 0.5).max(0.03);
    let half_base = (params.base_width * 0.5).max(0.03);
    let half_top = (params.dovetail_top_width * 0.5).max(0.02);
    let h = params.height.max(0.02);
    let base_h = h * 0.35;
    let dove_h = h - base_h;
    let angle = params.dovetail_angle_deg.clamp(35.0, 75.0).to_radians();
    let inset = dove_h / angle.tan();
    let half_neck = (half_top - inset).max(0.01);

    let profile = [
        (-half_base, 0.0),
        (half_base, 0.0),
        (half_base, base_h),
        (half_neck, base_h),
        (half_top, h),
        (-half_top, h),
        (-half_neck, base_h),
        (-half_base, base_h),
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
    let back_cap: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_cap);
    let _ = mesh.add_face(&front);

    mesh.update_normals();
    mesh
}

// ─── Darcy-Weisbach Pipe Flow & Reynolds Number Calculator ────────────────────

/// Engineering input for incompressible circular pipe pressure-drop analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PipeFlowInput {
    pub pipe_diameter_mm: f32,
    pub pipe_length_m: f32,
    pub roughness_mm: f32,
    pub volumetric_flow_lpm: f32,
    pub density_kg_m3: f32,
    pub viscosity_mpa_s: f32,
}

impl Default for PipeFlowInput {
    fn default() -> Self {
        Self {
            pipe_diameter_mm: 25.0,
            pipe_length_m: 10.0,
            roughness_mm: 0.045,
            volumetric_flow_lpm: 30.0,
            density_kg_m3: 998.0,
            viscosity_mpa_s: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowRegime {
    Laminar,
    Transitional,
    Turbulent,
}

impl FlowRegime {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Laminar => "Laminar (Re < 2300)",
            Self::Transitional => "Transitional (2300 <= Re < 4000)",
            Self::Turbulent => "Turbulent (Re >= 4000)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PipeFlowResult {
    pub velocity_m_s: f32,
    pub reynolds_number: f32,
    pub regime: FlowRegime,
    pub friction_factor: f32,
    pub pressure_drop_kpa: f32,
    pub head_loss_m: f32,
}

/// Computes velocity, Reynolds number, Swamee-Jain friction factor, and Darcy-Weisbach loss.
#[must_use]
pub fn compute_pipe_flow_loss(input: &PipeFlowInput) -> PipeFlowResult {
    let d_m = (input.pipe_diameter_mm * 0.001).max(0.001);
    let len_m = input.pipe_length_m.max(0.01);
    let eps_m = (input.roughness_mm * 0.001).max(0.0);
    let q_m3_s = (input.volumetric_flow_lpm / 60_000.0).max(0.0);
    let rho = input.density_kg_m3.max(1.0);
    let mu = (input.viscosity_mpa_s * 0.001).max(1e-6);

    let area = std::f32::consts::FRAC_PI_4 * d_m * d_m;
    let velocity = q_m3_s / area;
    let re = (rho * velocity * d_m) / mu;

    let regime = if re < 2300.0 {
        FlowRegime::Laminar
    } else if re < 4000.0 {
        FlowRegime::Transitional
    } else {
        FlowRegime::Turbulent
    };

    let f = if re < 1.0 {
        0.0
    } else if re < 2300.0 {
        64.0 / re
    } else {
        let term = (eps_m / (3.7 * d_m)) + (5.74 / re.powf(0.9));
        let log10_term = term.max(1e-9).log10();
        0.25 / (log10_term * log10_term)
    };

    let dp_pa = f * (len_m / d_m) * (0.5 * rho * velocity * velocity);
    let head_m = dp_pa / (rho * 9.80665);

    PipeFlowResult {
        velocity_m_s: velocity,
        reynolds_number: re,
        regime,
        friction_factor: f,
        pressure_drop_kpa: dp_pa * 0.001,
        head_loss_m: head_m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_valve_butterfly_when_default_should_be_finite() {
        let mesh = generate_valve_butterfly(&ButterflyValveParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_fin_stack_when_10_fins_should_build_all_fins_and_tubes() {
        let mesh = generate_fin_stack(&FinStackParams::default());
        // 10 fins * 6 faces + 2 tubes * (16 + 2) faces = 96 faces
        assert_eq!(mesh.faces.len(), 96);
    }

    #[test]
    fn test_generate_centrifugal_impeller_when_default_should_be_non_empty() {
        let mesh = generate_centrifugal_impeller(&CentrifugalImpellerParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_dovetail_slide_when_default_should_have_10_faces() {
        let mesh = generate_dovetail_slide(&DovetailSlideParams::default());
        // 8 side quads + 2 end caps = 10 faces
        assert_eq!(mesh.faces.len(), 10);
    }

    #[test]
    fn test_compute_pipe_flow_loss_when_turbulent_water_should_return_positive_drop() {
        let res = compute_pipe_flow_loss(&PipeFlowInput::default());
        assert_eq!(res.regime, FlowRegime::Turbulent);
        assert!(res.reynolds_number > 20_000.0);
        assert!(res.pressure_drop_kpa > 0.5);
        assert!(res.head_loss_m > 0.05);
    }
}
