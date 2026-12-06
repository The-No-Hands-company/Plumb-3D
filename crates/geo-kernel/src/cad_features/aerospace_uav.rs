//! NACA 4-Digit Airfoil Wing Segment, UAV Tube Motor Mount, Aerodynamic Nose Spinner,
//! Fuselage Bulkhead Frame, and Wing Lift/Drag/Stall Speed Calculator (v1.28.0).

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
    let segs = segs.clamp(6, 48);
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
    let segs = segs.clamp(8, 64);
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

/// Parameters for a NACA 4-digit airfoil tapered wing segment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NacaAirfoilWingParams {
    pub root_chord: f32,
    pub tip_chord: f32,
    pub span: f32,
    pub thickness_ratio: f32,
    pub camber_ratio: f32,
    pub chord_samples: usize,
}

impl Default for NacaAirfoilWingParams {
    fn default() -> Self {
        Self {
            root_chord: 140.0,
            tip_chord: 95.0,
            span: 260.0,
            thickness_ratio: 0.12,
            camber_ratio: 0.02,
            chord_samples: 24,
        }
    }
}

/// Generates a lofted NACA 4-digit airfoil wing segment along Z.
#[must_use]
pub fn generate_naca_wing_segment(params: &NacaAirfoilWingParams) -> Mesh {
    let mut mesh = Mesh::new();
    let root_c = params.root_chord.clamp(20.0, 1000.0);
    let tip_c = params.tip_chord.clamp(10.0, root_c);
    let span = params.span.clamp(10.0, 2000.0);
    let t_max = params.thickness_ratio.clamp(0.04, 0.30);
    let camber = params.camber_ratio.clamp(0.0, 0.09);
    let n = params.chord_samples.clamp(8, 48);

    let mut profile_pts = Vec::with_capacity(n * 2);
    for i in 0..=n {
        let beta = (i as f32 / n as f32) * std::f32::consts::PI;
        let xc = 0.5 * (1.0 - beta.cos());
        let yt = 5.0
            * t_max
            * (0.2969 * xc.sqrt() - 0.1260 * xc - 0.3516 * xc * xc + 0.2843 * xc.powi(3)
                - 0.1036 * xc.powi(4));
        let yc = camber * 4.0 * xc * (1.0 - xc);
        profile_pts.push((xc, yc + yt));
    }
    for i in (1..n).rev() {
        let beta = (i as f32 / n as f32) * std::f32::consts::PI;
        let xc = 0.5 * (1.0 - beta.cos());
        let yt = 5.0
            * t_max
            * (0.2969 * xc.sqrt() - 0.1260 * xc - 0.3516 * xc * xc + 0.2843 * xc.powi(3)
                - 0.1036 * xc.powi(4));
        let yc = camber * 4.0 * xc * (1.0 - xc);
        profile_pts.push((xc, yc - yt));
    }

    let mut root_ring = Vec::with_capacity(profile_pts.len());
    let mut tip_ring = Vec::with_capacity(profile_pts.len());
    for &(xc, yc) in &profile_pts {
        root_ring.push(mesh.add_vertex(Vec3::new((xc - 0.25) * root_c, yc * root_c, 0.0)));
        tip_ring.push(mesh.add_vertex(Vec3::new((xc - 0.25) * tip_c, yc * tip_c, span)));
    }

    let ring_len = profile_pts.len();
    for i in 0..ring_len {
        let next = (i + 1) % ring_len;
        let _ = mesh.add_face(&[root_ring[i], root_ring[next], tip_ring[next], tip_ring[i]]);
    }
    let root_cap: Vec<VertexKey> = root_ring.iter().copied().rev().collect();
    let _ = mesh.add_face(&root_cap);
    let _ = mesh.add_face(&tip_ring);
    mesh
}

/// Parameters for a multi-rotor UAV carbon-tube motor mount pod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DroneMotorMountParams {
    pub boom_tube_diameter: f32,
    pub motor_plate_diameter: f32,
    pub plate_thickness: f32,
    pub clamp_length: f32,
    pub segments: usize,
}

impl Default for DroneMotorMountParams {
    fn default() -> Self {
        Self {
            boom_tube_diameter: 22.0,
            motor_plate_diameter: 44.0,
            plate_thickness: 5.0,
            clamp_length: 36.0,
            segments: 28,
        }
    }
}

/// Generates a UAV carbon-boom motor mount with circular stator deck and clamp collar.
#[must_use]
pub fn generate_drone_motor_mount(params: &DroneMotorMountParams) -> Mesh {
    let mut mesh = Mesh::new();
    let tube_r = (params.boom_tube_diameter * 0.5).clamp(4.0, 50.0);
    let plate_r = (params.motor_plate_diameter * 0.5).clamp(tube_r + 4.0, 120.0);
    let plate_t = params.plate_thickness.clamp(2.0, 20.0);
    let clamp_l = params.clamp_length.clamp(12.0, 150.0);
    let segs = params.segments.clamp(12, 48);

    // Upper motor stator mounting disc
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, tube_r + plate_t * 0.5, 0.0),
        plate_r,
        plate_t,
        segs,
    );
    // Tube clamp saddle block along Z
    let collar_r = tube_r + 3.5;
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(collar_r, collar_r, clamp_l * 0.5),
    );
    mesh
}

/// Parameters for an aerodynamic ogive/parabolic propeller nose cone spinner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropellerSpinnerParams {
    pub base_diameter: f32,
    pub cone_length: f32,
    pub flange_thickness: f32,
    pub stacks: usize,
    pub segments: usize,
}

impl Default for PropellerSpinnerParams {
    fn default() -> Self {
        Self {
            base_diameter: 58.0,
            cone_length: 68.0,
            flange_thickness: 4.0,
            stacks: 12,
            segments: 32,
        }
    }
}

/// Generates a parabolic aerodynamic propeller nose cone spinner with backplate flange.
#[must_use]
pub fn generate_propeller_spinner(params: &PropellerSpinnerParams) -> Mesh {
    let mut mesh = Mesh::new();
    let base_r = (params.base_diameter * 0.5).clamp(5.0, 200.0);
    let len = params.cone_length.clamp(10.0, 300.0);
    let flange_t = params.flange_thickness.clamp(1.0, 20.0);
    let stacks = params.stacks.clamp(4, 24);
    let segs = params.segments.clamp(12, 64);

    // Backplate flange
    add_cylinder_y(&mut mesh, Vec3::new(0.0, flange_t * 0.5, 0.0), base_r, flange_t, segs);

    // Parabolic ogive loft from y = flange_t to y = flange_t + len
    let mut rings = Vec::with_capacity(stacks);
    for s in 0..stacks {
        let t = s as f32 / stacks as f32;
        let y = flange_t + t * len;
        let r = base_r * (1.0 - t).powf(0.62);
        let mut ring = Vec::with_capacity(segs);
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * TAU;
            ring.push(mesh.add_vertex(Vec3::new(r * a.cos(), y, r * a.sin())));
        }
        rings.push(ring);
    }
    let tip = mesh.add_vertex(Vec3::new(0.0, flange_t + len, 0.0));
    for s in 0..(rings.len() - 1) {
        for i in 0..segs {
            let n = (i + 1) % segs;
            let _ = mesh.add_face(&[rings[s][i], rings[s][n], rings[s + 1][n], rings[s + 1][i]]);
        }
    }
    let last = rings.len() - 1;
    for i in 0..segs {
        let n = (i + 1) % segs;
        let _ = mesh.add_face(&[rings[last][i], rings[last][n], tip]);
    }
    mesh
}

/// Parameters for a circular fuselage bulkhead stiffening ring frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BulkheadFrameParams {
    pub outer_diameter: f32,
    pub inner_diameter: f32,
    pub web_thickness: f32,
    pub flange_height: f32,
    pub segments: usize,
}

impl Default for BulkheadFrameParams {
    fn default() -> Self {
        Self {
            outer_diameter: 140.0,
            inner_diameter: 104.0,
            web_thickness: 4.0,
            flange_height: 12.0,
            segments: 36,
        }
    }
}

/// Generates a circular fuselage bulkhead frame with outer stiffening rim flange.
#[must_use]
pub fn generate_bulkhead_frame(params: &BulkheadFrameParams) -> Mesh {
    let mut mesh = Mesh::new();
    let outer_r = (params.outer_diameter * 0.5).clamp(15.0, 500.0);
    let inner_r = (params.inner_diameter * 0.5).clamp(5.0, outer_r - 4.0);
    let web_t = params.web_thickness.clamp(1.0, 25.0);
    let flange_h = params.flange_height.clamp(web_t + 1.0, 60.0);
    let segs = params.segments.clamp(16, 72);

    // Flat radial web annulus
    add_annulus_y(&mut mesh, Vec3::new(0.0, web_t * 0.5, 0.0), inner_r, outer_r, web_t, segs);
    // Outer stiffening rim flange
    let rim_inner = (outer_r - web_t).max(inner_r + 1.0);
    add_annulus_y(
        &mut mesh,
        Vec3::new(0.0, flange_h * 0.5, 0.0),
        rim_inner,
        outer_r,
        flange_h,
        segs,
    );
    mesh
}

/// Input parameters for aerodynamic wing lift, drag, and stall speed calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingLiftDragInput {
    pub wing_area_m2: f32,
    pub aspect_ratio: f32,
    pub airspeed_mps: f32,
    pub air_density_kg_m3: f32,
    pub cl: f32,
    pub cd0: f32,
    pub cl_max: f32,
    pub mass_kg: f32,
}

impl Default for WingLiftDragInput {
    fn default() -> Self {
        Self {
            wing_area_m2: 0.42,
            aspect_ratio: 8.5,
            airspeed_mps: 22.0,
            air_density_kg_m3: 1.225,
            cl: 0.55,
            cd0: 0.028,
            cl_max: 1.35,
            mass_kg: 3.2,
        }
    }
}

/// Output results from aerodynamic wing lift, drag, and stall speed sizing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingLiftDragResult {
    pub lift_n: f32,
    pub drag_n: f32,
    pub lift_to_drag: f32,
    pub stall_speed_mps: f32,
}

/// Computes aerodynamic lift, total drag, L/D ratio, and stall speed.
#[must_use]
pub fn compute_wing_lift_drag(input: &WingLiftDragInput) -> WingLiftDragResult {
    const G: f32 = 9.81;
    let rho = input.air_density_kg_m3.max(0.05);
    let area = input.wing_area_m2.max(0.01);
    let v = input.airspeed_mps.max(0.0);
    let ar = input.aspect_ratio.max(1.0);
    let q = 0.5 * rho * v * v;

    let lift_n = q * area * input.cl;
    let e_oswald = 0.80_f32;
    let cd_induced = (input.cl * input.cl) / (std::f32::consts::PI * ar * e_oswald);
    let cd_total = input.cd0.max(0.001) + cd_induced;
    let drag_n = q * area * cd_total;
    let l_over_d = if drag_n > 1e-6 { lift_n / drag_n } else { 0.0 };

    let weight_n = input.mass_kg.max(0.01) * G;
    let stall_speed_mps = ((2.0 * weight_n) / (rho * area * input.cl_max.max(0.1))).sqrt();

    WingLiftDragResult {
        lift_n,
        drag_n,
        lift_to_drag: l_over_d,
        stall_speed_mps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naca_wing_segment_generates_nonempty_mesh() {
        let mesh = generate_naca_wing_segment(&NacaAirfoilWingParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.z - mn.z - 260.0).abs() < 1e-3);
    }

    #[test]
    fn test_drone_motor_mount_generates_nonempty_mesh() {
        let mesh = generate_drone_motor_mount(&DroneMotorMountParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_propeller_spinner_generates_nonempty_mesh() {
        let mesh = generate_propeller_spinner(&PropellerSpinnerParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.y - mn.y - 72.0).abs() < 1e-2);
    }

    #[test]
    fn test_bulkhead_frame_generates_nonempty_mesh() {
        let mesh = generate_bulkhead_frame(&BulkheadFrameParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_compute_wing_lift_drag_uav_cruise() {
        let res = compute_wing_lift_drag(&WingLiftDragInput::default());
        assert!(res.lift_n > 60.0 && res.lift_n < 75.0);
        assert!(res.lift_to_drag > 10.0);
        assert!(res.stall_speed_mps > 8.0 && res.stall_speed_mps < 12.0);
    }
}
