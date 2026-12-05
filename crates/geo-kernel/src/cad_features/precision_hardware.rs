//! Planetary carrier, harmonic flex spline cup, taper-lock bush,
//! cross roller ring, and press-fit interference calculator (v1.17.0).

use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;
const PI:  f32 = std::f32::consts::PI;

// ─── Planetary Carrier ────────────────────────────────────────────────────────

/// Parameters for a planetary gear carrier plate.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanetaryCarrierParams {
    /// Outer radius of the carrier plate (m).
    pub outer_radius_m:    f32,
    /// Central bore diameter for the sun-gear shaft (m).
    pub bore_diameter_m:   f32,
    /// Plate thickness (m).
    pub thickness_m:       f32,
    /// Number of planet gears / pin holes (3–6).
    pub planet_count:      usize,
    /// Planet pin-hole pitch circle radius (m).
    pub pcd_radius_m:      f32,
    /// Planet pin-hole diameter (m).
    pub pin_diameter_m:    f32,
    /// Circular segment resolution.
    pub segments:          usize,
}

impl Default for PlanetaryCarrierParams {
    fn default() -> Self {
        Self {
            outer_radius_m:  0.060,
            bore_diameter_m: 0.020,
            thickness_m:     0.012,
            planet_count:    3,
            pcd_radius_m:    0.038,
            pin_diameter_m:  0.012,
            segments:        48,
        }
    }
}

/// Generates a planetary carrier plate.  Planet pin positions are indicated
/// by cylindrical boss features (the mesh is a reference solid — use Boolean
/// to convert bosses to true through-holes if needed).
#[must_use]
pub fn generate_planetary_carrier(params: &PlanetaryCarrierParams) -> Mesh {
    let r_out  = params.outer_radius_m.clamp(0.010, 2.0);
    let r_bore = (params.bore_diameter_m * 0.5).clamp(0.002, r_out * 0.5);
    let hw     = (params.thickness_m * 0.5).clamp(0.001, 1.0);
    let n_p    = params.planet_count.clamp(2, 8);
    let r_pcd  = params.pcd_radius_m.clamp(r_bore + 0.005, r_out - 0.005);
    let r_pin  = (params.pin_diameter_m * 0.5).clamp(0.001, r_pcd * 0.4);
    let segs   = params.segments.clamp(12, 128);

    let outer = uniform_circle(r_out,  segs);
    let bore  = uniform_circle(r_bore, segs);
    let disc  = build_hollow_tube_rings(&outer, &bore, hw);

    let mut parts = vec![disc];
    for i in 0..n_p {
        let a  = TAU * i as f32 / n_p as f32;
        let cx = r_pcd * a.cos();
        let cz = r_pcd * a.sin();
        let pin_boss = build_boss_cylinder(cx, hw, cz, r_pin, hw * 0.5, segs / 4);
        parts.push(pin_boss);
    }

    let mut m = merge_meshes(&parts);
    m.update_normals();
    m
}

// ─── Harmonic Drive Flex Spline Cup ───────────────────────────────────────────

/// Parameters for a harmonic drive flex spline cup.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlexsplineCupParams {
    /// Pitch radius of the flex spline at the open (tooth) end (m).
    pub pitch_radius_m:   f32,
    /// Gear module (m) for the flex spline teeth.
    pub module_size:      f32,
    /// Number of teeth (typically even — 2 fewer than wave generator/circular spline).
    pub tooth_count:      usize,
    /// Cup wall height from base to tooth rim (m).
    pub cup_height_m:     f32,
    /// Wall thickness (m) — flex splines are thin-walled.
    pub wall_thickness_m: f32,
    /// Output hub stub height below the closed base (m).
    pub hub_height_m:     f32,
    /// Hub stub bore diameter (m).
    pub bore_diameter_m:  f32,
    /// Hub stub outer diameter (m).
    pub hub_diameter_m:   f32,
}

impl Default for FlexsplineCupParams {
    fn default() -> Self {
        Self {
            pitch_radius_m:   0.040,
            module_size:      0.001,
            tooth_count:      200,
            cup_height_m:     0.050,
            wall_thickness_m: 0.002,
            hub_height_m:     0.015,
            bore_diameter_m:  0.020,
            hub_diameter_m:   0.035,
        }
    }
}

/// Generates a harmonic drive flex spline cup with external spur teeth at the
/// open rim and a closed base disc plus output hub stub.
#[must_use]
pub fn generate_flexspline_cup(params: &FlexsplineCupParams) -> Mesh {
    let r_p    = params.pitch_radius_m.clamp(0.005, 2.0);
    let m      = params.module_size.clamp(0.0005, 0.02);
    let z      = params.tooth_count.clamp(10, 500);
    let r_tip  = r_p + m;
    let r_root = (r_p - 1.25 * m).max(0.001);
    let wall   = params.wall_thickness_m.clamp(0.0005, r_root * 0.5);
    let r_in   = (r_root - wall).max(0.001);
    let hw     = (params.cup_height_m * 0.5).max(0.001);
    let r_bore = (params.bore_diameter_m * 0.5).clamp(0.001, r_in * 0.9);
    let r_hub  = (params.hub_diameter_m * 0.5).clamp(r_bore * 1.1, r_in);
    let hub_h  = params.hub_height_m.max(0.0);

    let n      = z * 4;
    let step   = TAU / z as f32;

    // Tooth profile ring (outer) at open rim y=+hw.
    let tooth_outer: Vec<(f32, f32)> = (0..z).flat_map(|ti| {
        let base = step * ti as f32;
        let pts: [(f32, f32); 4] = [(0.00, r_root), (0.22, r_root), (0.34, r_tip), (0.66, r_tip)];
        pts.into_iter().map(move |(frac, r)| {
            let a = base + frac * step;
            (a.cos() * r, a.sin() * r)
        })
    }).collect();

    // Smooth inner bore ring.
    let bore_ring: Vec<(f32, f32)> = (0..n).map(|i| {
        let a = TAU * i as f32 / n as f32;
        (a.cos() * r_in, a.sin() * r_in)
    }).collect();

    // Build the cup wall (tooth_outer → bore_ring, height = cup_height).
    let cup_wall = build_hollow_tube_rings(&tooth_outer, &bore_ring, hw);

    // Closed base disc at y = -hw.
    let base_out = uniform_circle(r_root, n);
    let base_bor = uniform_circle(r_bore, n);
    let base     = build_hollow_tube_rings(&base_out, &base_bor, hw * 0.05);

    // Hub stub below base.
    let hub_out = uniform_circle(r_hub,  n);
    let hub_bor = uniform_circle(r_bore, n);
    let hub     = build_hollow_tube_rings(&hub_out, &hub_bor, hub_h * 0.5);

    let mut m = merge_meshes(&[cup_wall, base, hub]);
    m.update_normals();
    m
}

// ─── Taper-Lock Bushing ───────────────────────────────────────────────────────

/// Parameters for a taper-lock (taper-bore) adapter bushing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaperLockBushParams {
    /// Outer cylindrical radius (m).
    pub outer_radius_m:   f32,
    /// Bore diameter at the small (top) end (m).
    pub bore_small_m:     f32,
    /// Bore diameter at the large (bottom) end (m) — sets taper angle.
    pub bore_large_m:     f32,
    /// Overall height of the bushing body (m).
    pub height_m:         f32,
    /// Flange outer radius (m) — set to outer_radius to omit flange.
    pub flange_radius_m:  f32,
    /// Flange height (m).
    pub flange_height_m:  f32,
    /// Axial resolution rings.
    pub rings:            usize,
    /// Circular segment resolution.
    pub segments:         usize,
}

impl Default for TaperLockBushParams {
    fn default() -> Self {
        Self {
            outer_radius_m:  0.030,
            bore_small_m:    0.020,
            bore_large_m:    0.022,
            height_m:        0.040,
            flange_radius_m: 0.038,
            flange_height_m: 0.008,
            rings:           8,
            segments:        32,
        }
    }
}

/// Generates a taper-lock bushing with a linearly tapered bore and an
/// optional flange at the large-bore end.
#[must_use]
pub fn generate_taper_lock_bush(params: &TaperLockBushParams) -> Mesh {
    let r_out    = params.outer_radius_m.clamp(0.003, 2.0);
    let r_bs     = (params.bore_small_m * 0.5).clamp(0.001, r_out * 0.95);
    let r_bl     = (params.bore_large_m * 0.5).clamp(r_bs, r_out * 0.95);
    let h        = params.height_m.max(0.002);
    let r_fl     = params.flange_radius_m.clamp(r_out, 2.0);
    let h_fl     = params.flange_height_m.max(0.0);
    let nr       = params.rings.clamp(2, 32);
    let segs     = params.segments.clamp(8, 128);

    let mut mesh = Mesh::new();

    // Build nr rings along height; outer = r_out (constant), bore tapers.
    let mut outer_v: Vec<Vec<VertexKey>> = Vec::with_capacity(nr);
    let mut bore_v:  Vec<Vec<VertexKey>> = Vec::with_capacity(nr);
    for ri in 0..nr {
        let t  = ri as f32 / (nr - 1).max(1) as f32;
        let y  = t * h;
        let rb = r_bs + t * (r_bl - r_bs);
        outer_v.push(build_ring(&mut mesh, r_out, y, segs));
        bore_v.push(build_ring(&mut mesh, rb, y, segs));
    }

    // Lateral quads.
    for ri in 0..nr - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[outer_v[ri][i], outer_v[ri][j], outer_v[ri+1][j], outer_v[ri+1][i]]);
            let _ = mesh.add_face(&[bore_v[ri][i], bore_v[ri+1][i], bore_v[ri+1][j], bore_v[ri][j]]);
        }
    }
    // Bottom cap (small bore, ri=0, y=0).
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = mesh.add_face(&[bore_v[0][i], outer_v[0][i], outer_v[0][j], bore_v[0][j]]);
    }
    // Top cap (large bore, ri=nr-1, y=h).
    let last = nr - 1;
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = mesh.add_face(&[outer_v[last][i], bore_v[last][i], bore_v[last][j], outer_v[last][j]]);
    }

    // Flange annulus at large-bore end (y = h).
    if h_fl > 0.001 && r_fl > r_out + 0.001 {
        let fl_top_o = build_ring(&mut mesh, r_fl,  h + h_fl, segs);
        let fl_top_b = build_ring(&mut mesh, r_out, h + h_fl, segs);
        let fl_bot_o = build_ring(&mut mesh, r_fl,  h,        segs);
        let fl_bot_b = build_ring(&mut mesh, r_out, h,        segs);
        for i in 0..segs {
            let j = (i + 1) % segs;
            // outer wall
            let _ = mesh.add_face(&[fl_bot_o[i], fl_top_o[i], fl_top_o[j], fl_bot_o[j]]);
            // top face
            let _ = mesh.add_face(&[fl_top_o[i], fl_top_b[i], fl_top_b[j], fl_top_o[j]]);
            // inner wall (connects to bushing outer wall — flush, but winding reversed)
            let _ = mesh.add_face(&[fl_bot_b[i], fl_bot_b[j], fl_top_b[j], fl_top_b[i]]);
        }
        // Bottom of flange annulus (at y=h, connects outer to bushing outer).
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[fl_bot_b[i], fl_bot_o[i], fl_bot_o[j], fl_bot_b[j]]);
        }
    }

    mesh.update_normals();
    mesh
}

// ─── Cross Roller Ring ────────────────────────────────────────────────────────

/// Parameters for a cross roller bearing outer ring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossRollerRingParams {
    /// Outer radius of the ring (m).
    pub outer_radius_m:  f32,
    /// Bore radius — sets the V-groove root (m).
    pub bore_radius_m:   f32,
    /// Half-height of the ring (m) — total height = 2 × half_height.
    pub half_height_m:   f32,
    /// V-groove depth from the bore face (m).
    pub groove_depth_m:  f32,
    /// Revolution segment count.
    pub segments:        usize,
}

impl Default for CrossRollerRingParams {
    fn default() -> Self {
        Self {
            outer_radius_m: 0.060,
            bore_radius_m:  0.040,
            half_height_m:  0.010,
            groove_depth_m: 0.006,
            segments:       64,
        }
    }
}

/// Generates a cross roller bearing outer ring with a 90° V-groove on the
/// bore face.  Revolves a 5-point closed cross-section profile 360°.
#[must_use]
pub fn generate_cross_roller_ring(params: &CrossRollerRingParams) -> Mesh {
    let r_out = params.outer_radius_m.clamp(0.010, 2.0);
    let r_bor = params.bore_radius_m.clamp(0.005, r_out - 0.003);
    let hw    = params.half_height_m.clamp(0.001, 0.5);
    let gd    = params.groove_depth_m.clamp(0.001, (r_out - r_bor) * 0.8);
    let segs  = params.segments.clamp(16, 256);

    // Cross-section profile (r, y) — closed path going CCW when viewed from +Z:
    // groove vertex → bore-top → outer-top → outer-bot → bore-bot → back to groove vertex
    let profile: &[(f32, f32)] = &[
        (r_bor - gd, 0.0),   // groove vertex (deepest inward point)
        (r_bor,  hw),         // bore top corner
        (r_out,  hw),         // outer top
        (r_out, -hw),         // outer bottom
        (r_bor, -hw),         // bore bottom corner
    ];

    let mut mesh = Mesh::new();
    revolve_closed_profile(&mut mesh, profile, segs);
    mesh.update_normals();
    mesh
}

// ─── Press-Fit / Interference Fit Calculator ──────────────────────────────────

/// Input parameters for a Lamé thick-wall press-fit analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PressFitParams {
    /// Nominal shaft (interface) diameter in mm.
    pub shaft_diameter_mm:  f32,
    /// Hub outer diameter in mm.
    pub hub_outer_mm:       f32,
    /// Diametral interference (δ) in µm (positive = shaft larger than hub bore).
    pub interference_um:    f32,
    /// Engagement length in mm.
    pub engagement_mm:      f32,
    /// Friction coefficient (dry steel ≈ 0.12, lubricated ≈ 0.08).
    pub friction_coeff:     f32,
    /// Hub Young's modulus in GPa.
    pub hub_e_gpa:          f32,
    /// Hub Poisson's ratio.
    pub hub_nu:             f32,
    /// Shaft Young's modulus in GPa.
    pub shaft_e_gpa:        f32,
    /// Shaft Poisson's ratio.
    pub shaft_nu:           f32,
    /// Hub tensile yield strength in MPa.
    pub hub_yield_mpa:      f32,
}

impl Default for PressFitParams {
    fn default() -> Self {
        Self {
            shaft_diameter_mm: 50.0,
            hub_outer_mm:      90.0,
            interference_um:   40.0,
            engagement_mm:     60.0,
            friction_coeff:    0.12,
            hub_e_gpa:         200.0,
            hub_nu:            0.30,
            shaft_e_gpa:       200.0,
            shaft_nu:          0.30,
            hub_yield_mpa:     355.0,
        }
    }
}

/// Results of press-fit / interference-fit analysis (Lamé equations).
#[derive(Debug, Clone)]
pub struct PressFitResult {
    /// Interface contact pressure (MPa).
    pub contact_pressure_mpa:  f32,
    /// Hoop (tangential) stress at hub bore (MPa) — highest tensile stress.
    pub hoop_stress_bore_mpa:  f32,
    /// Safety factor against hub yielding at the bore.
    pub yield_safety_factor:   f32,
    /// Assembly (press-in) force (kN).
    pub assembly_force_kn:     f32,
    /// Maximum transmissible torque based on friction (N·m).
    pub max_torque_nm:         f32,
}

/// Computes press-fit contact pressure, hub hoop stress, assembly force,
/// and transmissible torque using Lamé's thick-wall cylinder equations.
#[must_use]
pub fn compute_press_fit(params: &PressFitParams) -> PressFitResult {
    let d_i   = (params.shaft_diameter_mm * 0.001).max(0.001);
    let r_i   = d_i * 0.5;
    let r_o   = (params.hub_outer_mm * 0.001 * 0.5).max(r_i + 0.001);
    let delta = (params.interference_um * 1.0e-6).max(0.0); // radial interference = diametral/2
    let radial_delta = delta * 0.5;
    let l     = (params.engagement_mm * 0.001).max(0.001);
    let mu    = params.friction_coeff.clamp(0.0, 1.0);
    let e_h   = params.hub_e_gpa.max(1.0) * 1.0e9;
    let nu_h  = params.hub_nu.clamp(0.0, 0.5);
    let e_s   = params.shaft_e_gpa.max(1.0) * 1.0e9;
    let nu_s  = params.shaft_nu.clamp(0.0, 0.5);
    let sy    = params.hub_yield_mpa.max(1.0) * 1.0e6;

    // Lamé hub compliance factor (thick-wall outer ring).
    let c_hub   = (r_i * (r_o * r_o + r_i * r_i) / (r_o * r_o - r_i * r_i) + nu_h * r_i) / e_h;
    // Shaft compliance (solid shaft, Lamé for inner cylinder with zero bore).
    let c_shaft = r_i * (1.0 - nu_s) / e_s;

    let p = radial_delta / (c_hub + c_shaft); // contact pressure (Pa)

    // Hoop stress at hub bore (highest tensile, inner surface of hub).
    let sigma_t = p * (r_o * r_o + r_i * r_i) / (r_o * r_o - r_i * r_i);

    let sy_ratio = sy / sigma_t.max(1.0);

    // Assembly force: F = p * π * d_i * L * μ
    let f_assemble = p * PI * d_i * l * mu;

    // Max torque: T = p * π * d_i * L * μ * (d_i/2)
    let torque = f_assemble * r_i;

    PressFitResult {
        contact_pressure_mpa:  p / 1.0e6,
        hoop_stress_bore_mpa:  sigma_t / 1.0e6,
        yield_safety_factor:   sy_ratio,
        assembly_force_kn:     f_assemble / 1000.0,
        max_torque_nm:         torque,
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn uniform_circle(r: f32, segs: usize) -> Vec<(f32, f32)> {
    (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        (a.cos() * r, a.sin() * r)
    }).collect()
}

fn build_ring(mesh: &mut Mesh, r: f32, y: f32, segs: usize) -> Vec<VertexKey> {
    (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r))
    }).collect()
}

/// Builds a short upward-protruding cylinder (boss) centred at (cx, base_y, cz).
fn build_boss_cylinder(cx: f32, base_y: f32, cz: f32, r: f32, h: f32, segs: usize) -> Mesh {
    let segs = segs.max(4);
    let mut m = Mesh::new();
    let top: Vec<VertexKey> = (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        m.add_vertex(Vec3::new(cx + a.cos() * r, base_y + h, cz + a.sin() * r))
    }).collect();
    let bot: Vec<VertexKey> = (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        m.add_vertex(Vec3::new(cx + a.cos() * r, base_y, cz + a.sin() * r))
    }).collect();
    let apex = m.add_vertex(Vec3::new(cx, base_y + h, cz));
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = m.add_face(&[bot[i], bot[j], top[j], top[i]]);
        let _ = m.add_face(&[top[i], top[j], apex]);
    }
    m.update_normals();
    m
}

/// Revolves a closed cross-section profile (r, y) around the Y axis.
/// Handles r=0 entries as degenerate (fan) rings.
fn revolve_closed_profile(mesh: &mut Mesh, profile: &[(f32, f32)], segs: usize) {
    let np = profile.len();
    let mut rings: Vec<Vec<VertexKey>> = Vec::with_capacity(np + 1);

    for &(r, y) in profile {
        if r < 1.0e-6 {
            let apex = mesh.add_vertex(Vec3::new(0.0, y, 0.0));
            rings.push(vec![apex; segs]);
        } else {
            rings.push((0..segs).map(|i| {
                let a = TAU * i as f32 / segs as f32;
                mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r))
            }).collect());
        }
    }
    // Close the profile by connecting last back to first.
    rings.push(rings[0].clone());

    for pi in 0..np {
        for i in 0..segs {
            let j = (i + 1) % segs;
            let a = rings[pi][i];
            let b = rings[pi][j];
            let c = rings[pi + 1][j];
            let d = rings[pi + 1][i];
            if a == b {
                let _ = mesh.add_face(&[a, c, d]);
            } else if c == d {
                let _ = mesh.add_face(&[a, b, c]);
            } else {
                let _ = mesh.add_face(&[a, b, c, d]);
            }
        }
    }
}
