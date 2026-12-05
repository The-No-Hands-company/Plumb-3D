//! Helical gear, straight bevel gear, wave spring, Oldham coupling disc,
//! and shaft critical speed calculator (v1.16.0).

use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;
const PI:  f32 = std::f32::consts::PI;
const G:   f32 = 9.806_65_f32; // m/s²

// ─── Helical Gear ─────────────────────────────────────────────────────────────

/// Parameters for a helical spur gear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelicalGearParams {
    /// Gear module in metres (e.g. 0.004 = 4 mm module).
    pub module_size:     f32,
    /// Number of teeth (z).
    pub tooth_count:     usize,
    /// Helix angle in degrees (10–35° typical).
    pub helix_angle_deg: f32,
    /// Face width in metres.
    pub face_width_m:    f32,
    /// Bore diameter in metres.
    pub bore_diameter_m: f32,
    /// Hub outer diameter in metres.
    pub hub_diameter_m:  f32,
    /// Hub axial extension beyond the face (metres, 0 = flush).
    pub hub_height_m:    f32,
    /// Axial face rings (resolution along helix — min 4).
    pub face_rings:      usize,
}

impl Default for HelicalGearParams {
    fn default() -> Self {
        Self {
            module_size:     0.004,
            tooth_count:     20,
            helix_angle_deg: 20.0,
            face_width_m:    0.030,
            bore_diameter_m: 0.016,
            hub_diameter_m:  0.030,
            hub_height_m:    0.010,
            face_rings:      16,
        }
    }
}

/// Generates a helical gear solid.  Teeth are twisted uniformly along the
/// Y-axis rotation axis according to `helix_angle_deg`.
#[must_use]
pub fn generate_helical_gear(params: &HelicalGearParams) -> Mesh {
    let m       = params.module_size.clamp(0.001, 0.3);
    let z       = params.tooth_count.clamp(6, 400);
    let r_pitch = 0.5 * m * z as f32;
    let r_tip   = r_pitch + m;
    let r_root  = (r_pitch - 1.25 * m).max(0.001);
    let r_bore  = (params.bore_diameter_m * 0.5).clamp(0.001, r_root * 0.75);
    let half_w  = (params.face_width_m * 0.5).max(0.001);
    let helix   = params.helix_angle_deg.to_radians().clamp(0.0, 60_f32.to_radians());
    let twist   = helix.tan() * params.face_width_m / r_pitch;
    let nf      = params.face_rings.clamp(4, 128);
    let n       = z * 4; // points per ring
    let step    = TAU / z as f32;

    let mut mesh = Mesh::new();

    // Build outer and bore vertex rings for each face slice.
    let mut outer: Vec<Vec<VertexKey>> = Vec::with_capacity(nf);
    let mut bore:  Vec<Vec<VertexKey>> = Vec::with_capacity(nf);

    for fi in 0..nf {
        let t  = fi as f32 / (nf - 1).max(1) as f32;
        let y  = -half_w + t * 2.0 * half_w;
        let tw = t * twist;

        let mut ov = Vec::with_capacity(n);
        let mut bv = Vec::with_capacity(n);
        for ti in 0..z {
            let base = step * ti as f32 + tw;
            for (frac, r) in [(0.00_f32, r_root), (0.22, r_root), (0.34, r_tip), (0.66, r_tip)] {
                let a = base + frac * step;
                ov.push(mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r)));
            }
            for k in 0..4_usize {
                let a = base + step * (k as f32 * 0.25);
                bv.push(mesh.add_vertex(Vec3::new(a.cos() * r_bore, y, a.sin() * r_bore)));
            }
        }
        outer.push(ov);
        bore.push(bv);
    }

    // Lateral quad strips — outer surface.
    for fi in 0..nf - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[outer[fi][i], outer[fi][j], outer[fi + 1][j], outer[fi + 1][i]]);
        }
    }
    // Lateral quad strips — bore (reversed winding).
    for fi in 0..nf - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[bore[fi][i], bore[fi + 1][i], bore[fi + 1][j], bore[fi][j]]);
        }
    }
    // Bottom cap (fi=0).
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[bore[0][i], outer[0][i], outer[0][j], bore[0][j]]);
    }
    // Top cap (fi=nf-1).
    let last = nf - 1;
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[outer[last][i], bore[last][i], bore[last][j], outer[last][j]]);
    }

    // Hub disc on top.
    let r_hub      = params.hub_diameter_m.clamp(r_bore * 2.0, r_root - 0.001) * 0.5;
    let hub_h      = params.hub_height_m.max(0.0);
    if hub_h > 0.001 {
        let hub_top = half_w + hub_h;
        let segs    = n; // reuse same segment count
        let hub_out = build_circular_ring(&mut mesh, r_hub,  hub_top, segs);
        let hub_bor = build_circular_ring(&mut mesh, r_bore, hub_top, segs);
        let bas_out = build_circular_ring(&mut mesh, r_hub,  half_w,  segs);
        let bas_bor = build_circular_ring(&mut mesh, r_bore, half_w,  segs);
        // top cap
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[hub_out[i], hub_bor[i], hub_bor[j], hub_out[j]]);
        }
        // outer wall
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[bas_out[i], hub_out[i], hub_out[j], bas_out[j]]);
        }
        // bore wall (reversed)
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[hub_bor[i], bas_bor[i], bas_bor[j], hub_bor[j]]);
        }
        // bottom annulus bridges gear top cap to hub base — already closed by top cap faces above.
    }

    mesh.update_normals();
    mesh
}

// ─── Bevel Gear ───────────────────────────────────────────────────────────────

/// Parameters for a straight bevel gear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BevelGearParams {
    /// Module at the large (outer/heel) end in metres.
    pub module_size:         f32,
    /// Number of teeth.
    pub tooth_count:         usize,
    /// Pitch cone half-angle in degrees (45° = miter/1:1 ratio).
    pub pitch_cone_angle_deg: f32,
    /// Face width in metres (along the pitch cone surface).
    pub face_width_m:        f32,
    /// Bore diameter in metres.
    pub bore_diameter_m:     f32,
    /// Hub outer diameter in metres.
    pub hub_diameter_m:      f32,
    /// Hub axial height beyond the back face in metres.
    pub hub_height_m:        f32,
    /// Axial resolution rings.
    pub face_rings:          usize,
}

impl Default for BevelGearParams {
    fn default() -> Self {
        Self {
            module_size:          0.004,
            tooth_count:          20,
            pitch_cone_angle_deg: 45.0,
            face_width_m:         0.025,
            bore_diameter_m:      0.016,
            hub_diameter_m:       0.032,
            hub_height_m:         0.012,
            face_rings:           12,
        }
    }
}

/// Generates a straight bevel gear solid using Tregold's approximation:
/// tooth module and radii scale linearly from heel (large end, y=0) to
/// toe (small end, y=face_height).
#[must_use]
pub fn generate_bevel_gear(params: &BevelGearParams) -> Mesh {
    let m_e    = params.module_size.clamp(0.001, 0.3);
    let z      = params.tooth_count.clamp(6, 200);
    let gamma  = params.pitch_cone_angle_deg.to_radians().clamp(5_f32.to_radians(), 85_f32.to_radians());
    let fw     = params.face_width_m.max(0.002);
    let r_bore = (params.bore_diameter_m * 0.5).clamp(0.001, 0.08);
    let r_hub  = (params.hub_diameter_m * 0.5).clamp(r_bore * 1.1, 0.12);
    let hub_h  = params.hub_height_m.max(0.0);
    let nf     = params.face_rings.clamp(3, 64);

    // Outer pitch radius at large end.
    let r_pitch_e  = 0.5 * m_e * z as f32;
    // Face height along Y axis (axial projection of face width).
    let face_y     = fw * gamma.cos();
    // Heel is at y=0 (large end), toe at y=face_y (small end).
    // The cone narrows: at fraction t into the face, r_pitch = r_pitch_e * (1 - t*sin(gamma)*fw/(r_pitch_e/sin(gamma)))
    // Simplified: r_pitch(t) = r_pitch_e * (1 - t * fw * sin(gamma) / (r_pitch_e / sin(gamma)))
    // = r_pitch_e * (1 - t * fw * sin²(gamma) / r_pitch_e)
    // Even simpler: cone_distance_e = r_pitch_e / sin(gamma)
    // r_pitch at fraction t: r_pitch_e - t * fw * sin(gamma)
    let cone_sin   = gamma.sin();

    let n    = z * 4; // ring point count
    let step = TAU / z as f32;

    let mut mesh = Mesh::new();

    let mut outer: Vec<Vec<VertexKey>> = Vec::with_capacity(nf);
    let mut bore:  Vec<Vec<VertexKey>> = Vec::with_capacity(nf);

    for fi in 0..nf {
        let t     = fi as f32 / (nf - 1).max(1) as f32;
        let y     = t * face_y;
        let r_p   = (r_pitch_e - t * fw * cone_sin).max(0.002);
        let m_loc = 2.0 * r_p / z as f32;
        let r_tip = r_p + m_loc;
        let r_roo = (r_p - 1.25 * m_loc).max(0.001);
        let r_b   = r_bore.min(r_roo * 0.8);

        let mut ov = Vec::with_capacity(n);
        let mut bv = Vec::with_capacity(n);
        for ti in 0..z {
            let base = step * ti as f32;
            for (frac, r) in [(0.00_f32, r_roo), (0.22, r_roo), (0.34, r_tip), (0.66, r_tip)] {
                let a = base + frac * step;
                ov.push(mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r)));
            }
            for k in 0..4_usize {
                let a = base + step * (k as f32 * 0.25);
                bv.push(mesh.add_vertex(Vec3::new(a.cos() * r_b, y, a.sin() * r_b)));
            }
        }
        outer.push(ov);
        bore.push(bv);
    }

    // Tooth surface and bore wall quads.
    for fi in 0..nf - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[outer[fi][i], outer[fi][j], outer[fi + 1][j], outer[fi + 1][i]]);
            let _ = mesh.add_face(&[bore[fi][i], bore[fi + 1][i], bore[fi + 1][j], bore[fi][j]]);
        }
    }
    // Heel cap (fi=0, large end, y=0) — solid face with bore hole.
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[bore[0][i], outer[0][i], outer[0][j], bore[0][j]]);
    }
    // Toe cap (fi=nf-1, small end, y=face_y).
    let last = nf - 1;
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[outer[last][i], bore[last][i], bore[last][j], outer[last][j]]);
    }

    // Hub extending down from heel (y < 0).
    if hub_h > 0.001 {
        let y_bot = -hub_h;
        let segs  = n;
        let ho    = build_circular_ring(&mut mesh, r_hub,  y_bot, segs);
        let hb    = build_circular_ring(&mut mesh, r_bore, y_bot, segs);
        let to_o  = build_circular_ring(&mut mesh, r_hub,  0.0,   segs);
        let to_b  = build_circular_ring(&mut mesh, r_bore, 0.0,   segs);
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[ho[i], to_o[i], to_o[j], ho[j]]);       // outer wall
            let _ = mesh.add_face(&[hb[i], ho[i], ho[j], hb[j]]);            // bottom cap
            let _ = mesh.add_face(&[to_b[i], hb[i], hb[j], to_b[j]]);        // bore (reversed)
        }
    }

    mesh.update_normals();
    mesh
}

// ─── Wave Spring ──────────────────────────────────────────────────────────────

/// Parameters for a multi-turn wave (corrugated) spring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveSpringParams {
    /// Mean coil diameter in metres.
    pub mean_diameter_m:    f32,
    /// Wire (strip) diameter in metres (cross-section of the spring material).
    pub wire_diameter_m:    f32,
    /// Number of active turns.
    pub active_turns:       f32,
    /// Number of wave peaks per turn (2–8).
    pub waves_per_turn:     f32,
    /// Peak-to-peak wave height (axial amplitude) in metres.
    pub wave_height_m:      f32,
    /// Free length (total axial height under no load) in metres.
    pub free_length_m:      f32,
    /// Spine segments per turn.
    pub coil_segments:      usize,
    /// Cross-section segments around the wire.
    pub wire_segments:      usize,
}

impl Default for WaveSpringParams {
    fn default() -> Self {
        Self {
            mean_diameter_m: 0.040,
            wire_diameter_m: 0.004,
            active_turns:    3.0,
            waves_per_turn:  4.0,
            wave_height_m:   0.003,
            free_length_m:   0.025,
            coil_segments:   80,
            wire_segments:   8,
        }
    }
}

/// Generates a multi-turn wave spring as a tube mesh along a corrugated helix.
#[must_use]
pub fn generate_wave_spring(params: &WaveSpringParams) -> Mesh {
    let r_mean  = (params.mean_diameter_m * 0.5).clamp(0.003, 2.0);
    let r_wire  = (params.wire_diameter_m * 0.5).clamp(0.0005, r_mean * 0.4);
    let turns   = params.active_turns.clamp(0.5, 50.0);
    let wptu    = params.waves_per_turn.clamp(2.0, 20.0);
    let amp     = params.wave_height_m.clamp(0.0, 0.1);
    let fl      = params.free_length_m.clamp(r_wire * 4.0, 2.0);
    let segs_t  = params.coil_segments.clamp(16, 512); // per turn
    let total_s = ((segs_t as f32 * turns) as usize).max(8);
    let wseg    = params.wire_segments.clamp(4, 32);

    // Build spine: helical with sinusoidal Z (axial) wave.
    let mut spine: Vec<Vec3> = Vec::with_capacity(total_s + 1);
    for si in 0..=total_s {
        let theta  = TAU * turns * (si as f32 / total_s as f32);
        let y_base = fl * (si as f32 / total_s as f32);
        let y_wave = amp * (wptu * theta).sin();
        spine.push(Vec3::new(
            r_mean * theta.cos(),
            y_base + y_wave,
            r_mean * theta.sin(),
        ));
    }

    build_tube_from_spine(&spine, r_wire, wseg)
}

// ─── Oldham Coupling Disc ─────────────────────────────────────────────────────

/// Parameters for an Oldham coupling centre disc.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OldhamCouplingDiscParams {
    /// Outer radius of the central disc in metres.
    pub disc_radius_m:     f32,
    /// Total height of the central disc in metres.
    pub disc_height_m:     f32,
    /// Width of each tongue (the sliding dog) in metres.
    pub tongue_width_m:    f32,
    /// Thickness (depth) of each tongue in metres.
    pub tongue_thickness_m: f32,
    /// Axial height of each tongue beyond the disc face in metres.
    pub tongue_height_m:   f32,
    /// Bore diameter in metres (0 = solid disc).
    pub bore_diameter_m:   f32,
    /// Circular segment count.
    pub segments:          usize,
}

impl Default for OldhamCouplingDiscParams {
    fn default() -> Self {
        Self {
            disc_radius_m:      0.030,
            disc_height_m:      0.012,
            tongue_width_m:     0.036,
            tongue_thickness_m: 0.008,
            tongue_height_m:    0.006,
            bore_diameter_m:    0.0,
            segments:           32,
        }
    }
}

/// Generates an Oldham coupling centre disc with two perpendicular driving
/// tongues — one on each flat face, rotated 90° relative to each other.
#[must_use]
pub fn generate_oldham_coupling_disc(params: &OldhamCouplingDiscParams) -> Mesh {
    let r_disc  = params.disc_radius_m.clamp(0.005, 2.0);
    let hd      = (params.disc_height_m * 0.5).clamp(0.001, 1.0);
    let tw      = params.tongue_width_m.clamp(0.002, r_disc * 2.2);
    let tt      = params.tongue_thickness_m.clamp(0.001, params.disc_height_m * 0.6);
    let th      = params.tongue_height_m.clamp(0.001, 1.0);
    let r_bore  = (params.bore_diameter_m * 0.5).clamp(0.0, r_disc * 0.7);
    let segs    = params.segments.clamp(8, 128);

    // Central disc.
    let disc = if r_bore > 0.001 {
        build_hollow_tube_rings(
            &uniform_circle(r_disc, segs),
            &uniform_circle(r_bore, segs),
            hd,
        )
    } else {
        build_solid_disc(r_disc, hd, segs)
    };

    // Front tongue (+Y face): runs along X axis.
    let tongue_front = build_box_mesh(
        0.0, hd + th * 0.5, 0.0,
        tw * 0.5, th * 0.5, tt * 0.5,
    );
    // Back tongue (-Y face): runs along Z axis (90° rotated).
    let tongue_back = build_box_mesh(
        0.0, -(hd + th * 0.5), 0.0,
        tt * 0.5, th * 0.5, tw * 0.5,
    );

    let mut m = merge_meshes(&[disc, tongue_front, tongue_back]);
    m.update_normals();
    m
}

// ─── Shaft Critical Speed ─────────────────────────────────────────────────────

/// End-condition for a shaft span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ShaftEndCondition {
    #[default]
    SimplySupported,
    Cantilever,
    FixedFixed,
}


/// Input parameters for shaft critical speed (whirling) analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShaftCriticalSpeedParams {
    /// Shaft diameter in mm.
    pub shaft_diameter_mm:   f32,
    /// Bearing span (supported length) in mm.
    pub shaft_length_mm:     f32,
    /// Material density in kg/m³ (steel ≈ 7850).
    pub material_density:    f32,
    /// Young's modulus in GPa (steel ≈ 200).
    pub elastic_modulus_gpa: f32,
    /// Bearing / end condition.
    pub end_condition:       ShaftEndCondition,
    /// Concentrated disk or load mass at mid-span in kg (0 = none).
    pub disk_mass_kg:        f32,
    /// Operating speed in rpm — used to compute safety margin.
    pub operating_rpm:       f32,
}

impl Default for ShaftCriticalSpeedParams {
    fn default() -> Self {
        Self {
            shaft_diameter_mm:   20.0,
            shaft_length_mm:     300.0,
            material_density:    7850.0,
            elastic_modulus_gpa: 200.0,
            end_condition:       ShaftEndCondition::SimplySupported,
            disk_mass_kg:        0.0,
            operating_rpm:       1500.0,
        }
    }
}

/// Results of shaft critical speed analysis.
#[derive(Debug, Clone)]
pub struct ShaftCriticalSpeedResult {
    /// Moment of inertia of the cross-section (m⁴).
    pub moment_of_inertia_m4:   f32,
    /// Shaft mass (kg).
    pub shaft_mass_kg:          f32,
    /// Static deflection under combined self-weight + disk load (mm).
    pub static_deflection_mm:   f32,
    /// First (Rayleigh) critical speed (rpm).
    pub critical_speed_rpm:     f32,
    /// Safety ratio Nc / N_operating (should be ≥ 1.5 below, ≥ 3.0 above).
    pub safety_ratio:           f32,
    /// Whether the operating speed is below or above the critical speed.
    pub is_subcritical:         bool,
    /// Recommended maximum operating speed (80 % of Nc for subcritical).
    pub recommended_max_rpm:    f32,
}

/// Computes shaft critical speed (first whirling speed) using the Rayleigh
/// method with Euler–Bernoulli beam deflections under self-weight and a
/// midspan concentrated load.
#[must_use]
pub fn compute_shaft_critical_speed(params: &ShaftCriticalSpeedParams) -> ShaftCriticalSpeedResult {
    let d   = (params.shaft_diameter_mm   * 0.001).max(0.001); // metres
    let l   = (params.shaft_length_mm     * 0.001).max(0.001);
    let rho = params.material_density.clamp(100.0, 25_000.0);
    let e   = params.elastic_modulus_gpa.clamp(1.0, 1_000.0) * 1.0e9; // Pa
    let m_d = params.disk_mass_kg.clamp(0.0, 1_000.0);
    let n_op = params.operating_rpm.clamp(1.0, 1_000_000.0);

    let i   = PI * d.powi(4) / 64.0;              // m⁴
    let a   = PI * d.powi(2) / 4.0;               // m²
    let m_s = rho * a * l;                         // shaft mass kg
    let w   = m_s * G / l;                        // distributed load N/m
    let f_d = m_d * G;                             // point load at midspan N

    // Static deflection: simply-supported by default coefficients.
    let (c_udl, c_pt) = match params.end_condition {
        ShaftEndCondition::SimplySupported => (5.0 / 384.0, 1.0 / 48.0),
        ShaftEndCondition::Cantilever      => (1.0 / 8.0,   1.0 / 3.0),
        ShaftEndCondition::FixedFixed      => (1.0 / 384.0, 1.0 / 192.0),
    };

    let delta_self = c_udl * w * l.powi(4) / (e * i);  // m
    let delta_disk = c_pt  * f_d * l.powi(3) / (e * i); // m
    let delta_tot  = (delta_self + delta_disk).max(1.0e-12);

    // Rayleigh critical speed: ωn = √(g / δ_max).
    let omega_n = (G / delta_tot).sqrt();           // rad/s
    let nc_rpm  = omega_n * 60.0 / TAU;

    let is_sub  = n_op < nc_rpm;
    let ratio   = nc_rpm / n_op;
    let rec_max = nc_rpm * 0.80;

    ShaftCriticalSpeedResult {
        moment_of_inertia_m4: i,
        shaft_mass_kg:        m_s,
        static_deflection_mm: delta_tot * 1000.0,
        critical_speed_rpm:   nc_rpm,
        safety_ratio:         ratio,
        is_subcritical:       is_sub,
        recommended_max_rpm:  rec_max,
    }
}

// ─── Internal helpers ─────────────────────────────────────────────────────────

/// Builds a closed ring of vertices at radius `r` and Y height `y`.
fn build_circular_ring(mesh: &mut Mesh, r: f32, y: f32, segs: usize) -> Vec<VertexKey> {
    (0..segs)
        .map(|i| {
            let a = TAU * i as f32 / segs as f32;
            mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r))
        })
        .collect()
}

/// Builds a solid (no bore) flat disc between y = -half_h and y = +half_h.
fn build_solid_disc(r: f32, half_h: f32, segs: usize) -> Mesh {
    let top_ring:    Vec<(f32, f32)> = (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        (a.cos() * r, a.sin() * r)
    }).collect();
    build_hollow_tube_rings(&top_ring, &[(0.0, 0.0)], half_h)
}

/// Returns a uniform (x, z) circle polygon for `build_hollow_tube_rings`.
fn uniform_circle(r: f32, segs: usize) -> Vec<(f32, f32)> {
    (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        (a.cos() * r, a.sin() * r)
    }).collect()
}

/// Builds a simple axis-aligned box mesh centred at (cx, cy, cz) with
/// half-extents (hx, hy, hz).
fn build_box_mesh(cx: f32, cy: f32, cz: f32, hx: f32, hy: f32, hz: f32) -> Mesh {
    let mut m = Mesh::new();
    let v: [VertexKey; 8] = [
        m.add_vertex(Vec3::new(cx - hx, cy - hy, cz - hz)),
        m.add_vertex(Vec3::new(cx + hx, cy - hy, cz - hz)),
        m.add_vertex(Vec3::new(cx + hx, cy - hy, cz + hz)),
        m.add_vertex(Vec3::new(cx - hx, cy - hy, cz + hz)),
        m.add_vertex(Vec3::new(cx - hx, cy + hy, cz - hz)),
        m.add_vertex(Vec3::new(cx + hx, cy + hy, cz - hz)),
        m.add_vertex(Vec3::new(cx + hx, cy + hy, cz + hz)),
        m.add_vertex(Vec3::new(cx - hx, cy + hy, cz + hz)),
    ];
    let _ = m.add_face(&[v[0], v[3], v[2], v[1]]); // bottom
    let _ = m.add_face(&[v[4], v[5], v[6], v[7]]); // top
    let _ = m.add_face(&[v[0], v[1], v[5], v[4]]); // front
    let _ = m.add_face(&[v[2], v[3], v[7], v[6]]); // back
    let _ = m.add_face(&[v[0], v[4], v[7], v[3]]); // left
    let _ = m.add_face(&[v[1], v[2], v[6], v[5]]); // right
    m.update_normals();
    m
}

/// Builds a tube mesh around a polyline spine with a circular cross-section.
/// Reused from drives_and_springs torsion spring pattern.
fn build_tube_from_spine(spine: &[Vec3], r_wire: f32, wseg: usize) -> Mesh {
    if spine.len() < 2 {
        return Mesh::new();
    }

    let n     = wseg.max(3);
    let nseg  = spine.len();
    let mut all_rings: Vec<Vec<VertexKey>> = Vec::with_capacity(nseg);
    let mut mesh = Mesh::new();

    for (si, &center) in spine.iter().enumerate() {
        // Build a local frame using finite differences.
        let forward = if si + 1 < nseg {
            (spine[si + 1] - center).normalize_or(Vec3::Y)
        } else {
            (center - spine[si - 1]).normalize_or(Vec3::Y)
        };
        let world_up = if forward.dot(Vec3::Y).abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        let right    = forward.cross(world_up).normalize_or(Vec3::X);
        let up       = right.cross(forward).normalize_or(Vec3::Y);

        let ring: Vec<VertexKey> = (0..n)
            .map(|i| {
                let a = TAU * i as f32 / n as f32;
                let p = center + right * (a.cos() * r_wire) + up * (a.sin() * r_wire);
                mesh.add_vertex(p)
            })
            .collect();
        all_rings.push(ring);
    }

    for si in 0..nseg - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[
                all_rings[si][i],
                all_rings[si][j],
                all_rings[si + 1][j],
                all_rings[si + 1][i],
            ]);
        }
    }

    // End caps (simple fan).
    let first = &all_rings[0];
    let last  = &all_rings[nseg - 1];
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[first[0], first[j], first[i]]);
        let _ = mesh.add_face(&[last[0],  last[i],  last[j]]);
    }

    mesh.update_normals();
    mesh
}
