//! ISO-KF/ConFlat Vacuum Flange, Optical Breadboard Plate, Micrometer Linear Stage,
//! Kinematic Optics Mount, and Vacuum Conductance Calculator (v1.22.0).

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

// ─── ISO-KF / ConFlat Vacuum Flange ───────────────────────────────────────────

/// Parameters for an ISO-KF / ConFlat high-vacuum flange with sealing lip and bolt bosses.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VacuumFlangeParams {
    pub bore_diameter: f32,
    pub outer_diameter: f32,
    pub flange_thickness: f32,
    pub neck_height: f32,
    pub bolt_count: usize,
}

impl Default for VacuumFlangeParams {
    fn default() -> Self {
        Self {
            bore_diameter: 0.25,
            outer_diameter: 0.54,
            flange_thickness: 0.08,
            neck_height: 0.14,
            bolt_count: 8,
        }
    }
}

/// Generates a vacuum flange with weld neck, knife-edge sealing lip, and bolt-circle bosses.
#[must_use]
pub fn generate_vacuum_flange(params: &VacuumFlangeParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_in = (params.bore_diameter * 0.5).max(0.02);
    let r_out = (params.outer_diameter * 0.5).max(r_in + 0.04);
    let ft = params.flange_thickness.max(0.015);
    let nh = params.neck_height.max(0.02);
    let bolts = params.bolt_count.clamp(4, 24);

    // Flange base plate + weld neck + knife-edge lip
    add_annular_ring_y(&mut mesh, Vec3::ZERO, r_in, r_out, ft, 40);
    let r_neck = (r_in + (r_out - r_in) * 0.28).min(r_out - 0.01);
    add_annular_ring_y(
        &mut mesh,
        Vec3::new(0.0, ft * 0.5 + nh * 0.5, 0.0),
        r_in,
        r_neck,
        nh,
        36,
    );
    let r_lip_in = r_in + (r_out - r_in) * 0.36;
    let r_lip_out = r_lip_in + (r_out - r_in) * 0.10;
    add_annular_ring_y(
        &mut mesh,
        Vec3::new(0.0, -ft * 0.5 - 0.008, 0.0),
        r_lip_in,
        r_lip_out,
        0.016,
        36,
    );

    let bolt_pcd_r = (r_neck + r_out) * 0.5;
    let boss_r = ((r_out - r_neck) * 0.22).max(0.012);
    for i in 0..bolts {
        let a = (i as f32 / bolts as f32) * TAU;
        add_cylinder_y(
            &mut mesh,
            Vec3::new(bolt_pcd_r * a.cos(), ft * 0.5 + 0.008, bolt_pcd_r * a.sin()),
            boss_r,
            0.018,
            12,
        );
    }

    mesh.update_normals();
    mesh
}

// ─── Optical Breadboard / Mounting Plate ──────────────────────────────────────

/// Parameters for an optical breadboard mounting plate with tapped boss grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpticalPlateParams {
    pub width: f32,
    pub depth: f32,
    pub thickness: f32,
    pub grid_cols: usize,
    pub grid_rows: usize,
}

impl Default for OpticalPlateParams {
    fn default() -> Self {
        Self {
            width: 0.90,
            depth: 0.60,
            thickness: 0.08,
            grid_cols: 6,
            grid_rows: 4,
        }
    }
}

/// Generates an optical breadboard plate with a regular tapped-boss mounting matrix.
#[must_use]
pub fn generate_optical_plate(params: &OpticalPlateParams) -> Mesh {
    let mut mesh = Mesh::new();
    let hw = (params.width * 0.5).max(0.06);
    let hd = (params.depth * 0.5).max(0.06);
    let ht = (params.thickness * 0.5).max(0.01);
    let cols = params.grid_cols.clamp(2, 14);
    let rows = params.grid_rows.clamp(2, 14);

    add_box_to_mesh(&mut mesh, Vec3::ZERO, Vec3::new(hw, ht, hd));

    let span_x = hw * 1.65;
    let span_z = hd * 1.65;
    let boss_r = (hw.min(hd) / (cols.max(rows) as f32 * 3.2)).max(0.008);
    for r in 0..rows {
        let z = -span_z * 0.5 + (r as f32 / (rows - 1) as f32) * span_z;
        for c in 0..cols {
            let x = -span_x * 0.5 + (c as f32 / (cols - 1) as f32) * span_x;
            add_cylinder_y(&mut mesh, Vec3::new(x, ht + 0.005, z), boss_r, 0.01, 10);
        }
    }

    mesh.update_normals();
    mesh
}

// ─── Micrometer Linear Translation Stage ──────────────────────────────────────

/// Parameters for a precision micrometer-driven linear translation stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearStageParams {
    pub platform_size: f32,
    pub base_height: f32,
    pub carriage_offset: f32,
    pub micrometer_length: f32,
}

impl Default for LinearStageParams {
    fn default() -> Self {
        Self {
            platform_size: 0.50,
            base_height: 0.16,
            carriage_offset: 0.06,
            micrometer_length: 0.38,
        }
    }
}

/// Generates a precision linear translation stage with base, sliding top deck, and micrometer barrel.
#[must_use]
pub fn generate_linear_stage(params: &LinearStageParams) -> Mesh {
    let mut mesh = Mesh::new();
    let hs = (params.platform_size * 0.5).max(0.08);
    let bh = params.base_height.max(0.04);
    let off = params.carriage_offset.clamp(-hs * 0.5, hs * 0.5);
    let mic_len = params.micrometer_length.max(0.08);

    // Base housing + upper moving deck
    add_box_to_mesh(&mut mesh, Vec3::new(0.0, bh * 0.25, 0.0), Vec3::new(hs, bh * 0.25, hs));
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(off, bh * 0.78, 0.0),
        Vec3::new(hs * 0.94, bh * 0.22, hs * 0.94),
    );

    // Micrometer actuator mount block + barrel along -X
    let mic_r = (bh * 0.22).max(0.02);
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(-hs - mic_r * 0.8, bh * 0.45, 0.0),
        Vec3::new(mic_r * 0.8, bh * 0.3, mic_r * 1.4),
    );
    let segs = 20usize;
    let x0 = -hs - mic_r * 1.6;
    let x1 = x0 - mic_len;
    let mut r0 = Vec::with_capacity(segs);
    let mut r1 = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (y, z) = (bh * 0.45 + mic_r * a.cos(), mic_r * a.sin());
        r0.push(mesh.add_vertex(Vec3::new(x0, y, z)));
        r1.push(mesh.add_vertex(Vec3::new(x1, y, z)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[r1[i], r1[next], r0[next], r0[i]]);
    }
    let cap_left: Vec<VertexKey> = r1.iter().copied().rev().collect();
    let _ = mesh.add_face(&cap_left);
    let _ = mesh.add_face(&r0);

    mesh.update_normals();
    mesh
}

// ─── Kinematic Ring Optics Mount ──────────────────────────────────────────────

/// Parameters for a ring lens/mirror mount with retaining bezel and mounting post boss.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpticsMountParams {
    pub clear_aperture_diameter: f32,
    pub outer_diameter: f32,
    pub thickness: f32,
    pub post_height: f32,
}

impl Default for OpticsMountParams {
    fn default() -> Self {
        Self {
            clear_aperture_diameter: 0.30,
            outer_diameter: 0.48,
            thickness: 0.10,
            post_height: 0.28,
        }
    }
}

/// Generates an optical lens/mirror ring mount on a vertical support post.
#[must_use]
pub fn generate_optics_mount(params: &OpticsMountParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_in = (params.clear_aperture_diameter * 0.5).max(0.03);
    let r_out = (params.outer_diameter * 0.5).max(r_in + 0.02);
    let half_t = (params.thickness * 0.5).max(0.015);
    let post_h = params.post_height.max(0.05);

    // Vertical optic ring oriented along Z
    let segs = 36usize;
    let cy = post_h + r_out;
    let mut f_in = Vec::with_capacity(segs);
    let mut f_out = Vec::with_capacity(segs);
    let mut b_in = Vec::with_capacity(segs);
    let mut b_out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        f_in.push(mesh.add_vertex(Vec3::new(r_in * ca, cy + r_in * sa, half_t)));
        f_out.push(mesh.add_vertex(Vec3::new(r_out * ca, cy + r_out * sa, half_t)));
        b_in.push(mesh.add_vertex(Vec3::new(r_in * ca, cy + r_in * sa, -half_t)));
        b_out.push(mesh.add_vertex(Vec3::new(r_out * ca, cy + r_out * sa, -half_t)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[f_in[i], f_out[i], f_out[next], f_in[next]]);
        let _ = mesh.add_face(&[b_in[i], b_in[next], b_out[next], b_out[i]]);
        let _ = mesh.add_face(&[b_in[i], f_in[i], f_in[next], b_in[next]]);
        let _ = mesh.add_face(&[b_out[i], b_out[next], f_out[next], f_out[i]]);
    }

    // Optical post and base foot
    let post_r = (half_t * 0.75).max(0.02);
    add_cylinder_y(&mut mesh, Vec3::new(0.0, post_h * 0.5, 0.0), post_r, post_h + 0.02, 16);
    add_cylinder_y(&mut mesh, Vec3::new(0.0, 0.015, 0.0), post_r * 2.2, 0.03, 20);

    mesh.update_normals();
    mesh
}

// ─── Vacuum Conductance & Pumping Speed Calculator ────────────────────────────

/// Engineering input for cylindrical tube molecular vacuum conductance & effective pumping speed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VacuumCalcInput {
    pub tube_diameter_mm: f32,
    pub tube_length_mm: f32,
    pub pump_speed_l_s: f32,
    pub gas_temperature_k: f32,
}

impl Default for VacuumCalcInput {
    fn default() -> Self {
        Self {
            tube_diameter_mm: 40.0,
            tube_length_mm: 500.0,
            pump_speed_l_s: 120.0,
            gas_temperature_k: 293.15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VacuumCalcResult {
    pub aperture_conductance_l_s: f32,
    pub tube_conductance_l_s: f32,
    pub effective_pump_speed_l_s: f32,
    pub pumping_efficiency_pct: f32,
}

/// Computes molecular-flow conductance (N2/air) and effective chamber pumping speed.
#[must_use]
pub fn compute_vacuum_conductance(input: &VacuumCalcInput) -> VacuumCalcResult {
    let d_cm = (input.tube_diameter_mm * 0.1).max(0.2);
    let len_cm = (input.tube_length_mm * 0.1).max(0.5);
    let s_pump = input.pump_speed_l_s.max(0.1);
    let temp_scale = (input.gas_temperature_k.max(50.0) / 293.15).sqrt();

    // Air @ 293 K molecular conductance: C_ap = 11.6 * A (cm^2), C_tube = 12.1 * D^3 / L (L/s)
    let area_cm2 = std::f32::consts::FRAC_PI_4 * d_cm * d_cm;
    let c_ap = 11.6 * area_cm2 * temp_scale;
    let c_long = 12.1 * d_cm.powi(3) / len_cm * temp_scale;
    let c_eff = 1.0 / ((1.0 / c_ap) + (1.0 / c_long));

    let s_eff = (s_pump * c_eff) / (s_pump + c_eff);
    let eff_pct = (s_eff / s_pump) * 100.0;

    VacuumCalcResult {
        aperture_conductance_l_s: c_ap,
        tube_conductance_l_s: c_eff,
        effective_pump_speed_l_s: s_eff,
        pumping_efficiency_pct: eff_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_vacuum_flange_when_default_should_be_finite() {
        let mesh = generate_vacuum_flange(&VacuumFlangeParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_optical_plate_when_default_should_be_non_empty() {
        let mesh = generate_optical_plate(&OpticalPlateParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_linear_stage_when_default_should_be_finite() {
        let mesh = generate_linear_stage(&LinearStageParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_optics_mount_when_default_should_be_finite() {
        let mesh = generate_optics_mount(&OpticsMountParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_compute_vacuum_conductance_when_kf40_should_bound_effective_speed() {
        let res = compute_vacuum_conductance(&VacuumCalcInput::default());
        assert!(res.tube_conductance_l_s > 10.0);
        assert!(res.effective_pump_speed_l_s > 0.0 && res.effective_pump_speed_l_s < 120.0);
        assert!(res.pumping_efficiency_pct > 0.0 && res.pumping_efficiency_pct < 100.0);
    }
}
