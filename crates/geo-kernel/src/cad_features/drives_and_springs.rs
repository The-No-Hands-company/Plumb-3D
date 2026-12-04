//! GT2 Timing Belt Pulley, ANSI Chain Sprocket, Torsion Spring, Worm Gear (Wheel)
//! and Bearing L10 Life Calculator (v1.14.0).

use super::fasteners::regular_polygon_ring;
use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

// ─── GT2 Timing Belt Pulley ───────────────────────────────────────────────────

/// Parameters for a GT2/GT3/GT5 timing belt pulley with toothed outer profile,
/// central bore, and optional hub extension.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingPulleyParams {
    /// Number of teeth (8..=80).
    pub tooth_count: usize,
    /// Belt pitch in mm: 2.0 = GT2, 3.0 = GT3, 5.0 = GT5.
    pub pitch_mm: f32,
    /// Belt face width (m).
    pub belt_width_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Hub outer diameter (m).
    pub hub_diameter_m: f32,
    /// Extra hub height on each side of the belt face (m); 0 = flush hub.
    pub hub_extension_m: f32,
}

impl Default for TimingPulleyParams {
    fn default() -> Self {
        Self {
            tooth_count: 20,
            pitch_mm: 2.0,
            belt_width_m: 0.006,
            bore_diameter_m: 0.005,
            hub_diameter_m: 0.012,
            hub_extension_m: 0.004,
        }
    }
}

/// Generates a GT-series timing belt pulley with trapezoidal tooth profile, central bore, and hub.
#[must_use]
pub fn generate_timing_pulley(params: &TimingPulleyParams) -> Mesh {
    let n       = params.tooth_count.clamp(8, 80);
    let pitch_m = params.pitch_mm.clamp(1.0, 10.0) / 1000.0;
    let r_pitch = (n as f32 * pitch_m) / TAU;
    let r_outer = r_pitch + 0.127 * pitch_m;
    let r_root  = (r_pitch - 0.248 * pitch_m).max(0.001);
    let r_bore  = (params.bore_diameter_m * 0.5).clamp(0.001, r_root * 0.80);
    let r_hub   = (params.hub_diameter_m * 0.5).clamp(r_bore * 1.5, r_root * 0.90);
    let hw      = (params.belt_width_m * 0.5).max(0.001);
    let hext    = params.hub_extension_m.max(0.0);

    let total_pts  = n * 4;
    let tooth_step = TAU / n as f32;
    let mut outer = Vec::with_capacity(total_pts);
    let mut bore  = Vec::with_capacity(total_pts);

    for i in 0..n {
        let base_a = tooth_step * i as f32;
        // GT2 trapezoidal approximation: wider root gap (60% of cycle) than spur gear
        for (frac, r) in [(0.00_f32, r_root), (0.28, r_root), (0.42, r_outer), (0.72, r_outer)] {
            let a = base_a + frac * tooth_step;
            outer.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            bore.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    let tooth_disc = build_hollow_tube_rings(&outer, &bore, hw);

    if hext < 0.0001 {
        return tooth_disc;
    }
    let hub_outer = regular_polygon_ring(r_hub, total_pts);
    let hub_bore  = regular_polygon_ring(r_bore, total_pts);
    let hub_disc  = build_hollow_tube_rings(&hub_outer, &hub_bore, hw + hext);
    merge_meshes(&[tooth_disc, hub_disc])
}

// ─── ANSI Roller Chain Sprocket ───────────────────────────────────────────────

/// Parameters for an ANSI/ISO roller chain sprocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainSprocketParams {
    /// Number of teeth (6..=80).
    pub tooth_count: usize,
    /// Roller chain pitch in mm: 6.35 (#25), 9.525 (#35), 12.7 (#40), 15.875 (#50).
    pub pitch_mm: f32,
    /// Plate (disc) thickness (m).
    pub plate_thickness_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Hub outer diameter (m).
    pub hub_diameter_m: f32,
    /// Hub height on each side of the plate (m).
    pub hub_height_m: f32,
}

impl Default for ChainSprocketParams {
    fn default() -> Self {
        Self {
            tooth_count: 18,
            pitch_mm: 12.7,
            plate_thickness_m: 0.008,
            bore_diameter_m: 0.012,
            hub_diameter_m: 0.030,
            hub_height_m: 0.008,
        }
    }
}

/// Generates an ANSI roller chain sprocket with ISO 606 pitch-circle geometry and central hub.
#[must_use]
pub fn generate_chain_sprocket(params: &ChainSprocketParams) -> Mesh {
    let n       = params.tooth_count.clamp(6, 80);
    let pitch_m = params.pitch_mm.clamp(3.0, 50.0) / 1000.0;
    // ISO 606 pitch circle radius: r_p = pitch / (2 × sin(π/N))
    let r_pitch  = pitch_m / (2.0 * (std::f32::consts::PI / n as f32).sin());
    let r_roller = pitch_m * 0.3125; // roller radius ≈ 0.625 × pitch / 2 (approximate ANSI)
    let r_root   = (r_pitch - r_roller - 0.0005).max(0.001);
    let r_tip    = r_pitch + r_roller * 0.5;
    let r_bore   = (params.bore_diameter_m * 0.5).clamp(0.001, r_root * 0.75);
    let r_hub    = (params.hub_diameter_m * 0.5).clamp(r_bore * 1.5, r_root * 0.90);
    let hw       = (params.plate_thickness_m * 0.5).max(0.001);
    let hext     = params.hub_height_m.max(0.0);

    let total_pts  = n * 4;
    let tooth_step = TAU / n as f32;
    let mut outer = Vec::with_capacity(total_pts);
    let mut bore  = Vec::with_capacity(total_pts);

    for i in 0..n {
        let base_a = tooth_step * i as f32;
        for (frac, r) in [(0.00_f32, r_root), (0.32, r_root), (0.44, r_tip), (0.68, r_tip)] {
            let a = base_a + frac * tooth_step;
            outer.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            bore.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    let disc = build_hollow_tube_rings(&outer, &bore, hw);

    if hext < 0.0001 {
        return disc;
    }
    let hub_outer = regular_polygon_ring(r_hub, total_pts);
    let hub_bore  = regular_polygon_ring(r_bore, total_pts);
    let hub_disc  = build_hollow_tube_rings(&hub_outer, &hub_bore, hw + hext);
    merge_meshes(&[disc, hub_disc])
}

// ─── Coil Torsion Spring ──────────────────────────────────────────────────────

/// Parameters for a coil torsion spring with two radial straight legs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorsionSpringParams {
    /// Mean coil diameter (m): (outer coil dia − wire dia).
    pub mean_coil_diameter_m: f32,
    /// Wire diameter (m).
    pub wire_diameter_m: f32,
    /// Number of active coils.
    pub active_coils: f32,
    /// Length of each straight leg (m).
    pub leg_length_m: f32,
    /// Angle between the two legs in degrees (0 = same side, 90 = right angle).
    pub leg_angle_between_deg: f32,
    /// Circumferential segments per coil.
    pub coil_segments: usize,
    /// Radial segments around the wire cross-section.
    pub wire_segments: usize,
}

impl Default for TorsionSpringParams {
    fn default() -> Self {
        Self {
            mean_coil_diameter_m: 0.25,
            wire_diameter_m: 0.030,
            active_coils: 5.0,
            leg_length_m: 0.30,
            leg_angle_between_deg: 90.0,
            coil_segments: 20,
            wire_segments: 10,
        }
    }
}

/// Generates a coil torsion spring with two radial legs extending from each end of the helix.
#[must_use]
pub fn generate_torsion_spring(params: &TorsionSpringParams) -> Mesh {
    let mut mesh = Mesh::new();

    let mean_r     = (params.mean_coil_diameter_m * 0.5).max(0.01);
    let wire_r     = params.wire_diameter_m.clamp(0.001, mean_r * 0.45) * 0.5;
    let coils      = params.active_coils.clamp(1.0, 24.0);
    let coil_pitch = wire_r * 2.2;
    let total_h    = coils * coil_pitch;
    let leg_len    = params.leg_length_m.max(0.01);
    let leg_ang    = params.leg_angle_between_deg.to_radians();
    let segs       = params.coil_segments.clamp(8, 48);
    let wire_segs  = params.wire_segments.clamp(6, 24);
    let leg_steps  = 5usize;
    let leg_step   = leg_len / leg_steps as f32;

    // Leg 2 (bottom): outer-end → coil-bottom, direction rotated by leg_ang from leg 1
    let leg2_dir = Vec3::new(leg_ang.cos(), 0.0, leg_ang.sin());
    let coil_bot = Vec3::new(mean_r, -total_h * 0.5, 0.0); // theta=0 at bottom
    let mut spine: Vec<Vec3> = Vec::with_capacity(leg_steps + (coils * segs as f32) as usize + leg_steps + 4);
    for i in (1..=leg_steps).rev() {
        spine.push(coil_bot + leg2_dir * (i as f32 * leg_step));
    }

    // Coil helix (bottom to top, no pitch flattening — torsion springs are uniformly wound)
    let total_steps = (coils * segs as f32).round() as usize;
    for i in 0..=total_steps {
        let u     = i as f32 / total_steps as f32;
        let theta = u * coils * TAU;
        let y     = (u - 0.5) * total_h;
        spine.push(Vec3::new(mean_r * theta.cos(), y, mean_r * theta.sin()));
    }

    // Leg 1 (top): coil-top → outer-end, direction at theta_end (mod TAU)
    let theta_end = coils * TAU;
    let leg1_dir  = Vec3::new(theta_end.cos(), 0.0, theta_end.sin());
    let coil_top  = spine.last().copied().unwrap_or(coil_bot);
    for i in 1..=leg_steps {
        spine.push(coil_top + leg1_dir * (i as f32 * leg_step));
    }

    // Build tube along spine
    let mut rings: Vec<Vec<VertexKey>> = Vec::with_capacity(spine.len());
    for (i, &p) in spine.iter().enumerate() {
        let tan = if i == 0 {
            (spine[1] - spine[0]).normalize_or_zero()
        } else if i + 1 == spine.len() {
            (spine[i] - spine[i - 1]).normalize_or_zero()
        } else {
            (spine[i + 1] - spine[i - 1]).normalize_or_zero()
        };
        let up_ref  = if tan.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let normal  = tan.cross(up_ref).normalize_or_zero();
        let binorm  = tan.cross(normal).normalize_or_zero();
        let ring: Vec<VertexKey> = (0..wire_segs)
            .map(|w| {
                let phi    = (w as f32 / wire_segs as f32) * TAU;
                let offset = (normal * phi.cos() + binorm * phi.sin()) * wire_r;
                mesh.add_vertex(p + offset)
            })
            .collect();
        rings.push(ring);
    }

    for i in 0..(rings.len() - 1) {
        let r0 = &rings[i];
        let r1 = &rings[i + 1];
        for w in 0..wire_segs {
            let wn = (w + 1) % wire_segs;
            let _ = mesh.add_face(&[r0[w], r1[w], r1[wn], r0[wn]]);
        }
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        let _ = mesh.add_face(&first.iter().copied().rev().collect::<Vec<_>>());
        let _ = mesh.add_face(last);
    }
    mesh.update_normals();
    mesh
}

// ─── Worm Gear (Worm Wheel) ───────────────────────────────────────────────────

/// Parameters for a worm wheel (the driven gear that pairs with the worm shaft).
/// Set `module_size` to match the paired `WormParams::module_size`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WormGearParams {
    /// Gear module (m); must match the paired worm shaft's module_size.
    pub module_size: f32,
    /// Number of wheel teeth (20..=120).
    pub tooth_count: usize,
    /// Face width (m); rule of thumb: ~2.5 × module.
    pub face_width_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Hub outer diameter (m).
    pub hub_diameter_m: f32,
    /// Hub height on each side of the face (m).
    pub hub_height_m: f32,
}

impl Default for WormGearParams {
    fn default() -> Self {
        Self {
            module_size:      0.04,  // matches WormParams::module_size default
            tooth_count:      20,
            face_width_m:     0.10,
            bore_diameter_m:  0.07,
            hub_diameter_m:   0.18,
            hub_height_m:     0.03,
        }
    }
}

/// Generates a worm wheel (spur-approximated) that pairs with `generate_worm`.
/// Uses identical tooth geometry to `generate_spur_gear_solid` scaled to module + tooth count.
#[must_use]
pub fn generate_worm_gear(params: &WormGearParams) -> Mesh {
    let m       = params.module_size.clamp(0.002, 0.5);
    let z       = params.tooth_count.clamp(20, 120);
    let r_pitch = 0.5 * m * z as f32;
    let r_tip   = r_pitch + m;
    let r_root  = (r_pitch - 1.25 * m).max(0.001);
    let r_bore  = (params.bore_diameter_m * 0.5).clamp(0.001, r_root * 0.75);
    let r_hub   = (params.hub_diameter_m * 0.5).clamp(r_bore * 1.5, r_root * 0.90);
    let hw      = (params.face_width_m * 0.5).max(0.001);
    let hext    = params.hub_height_m.max(0.0);

    let total_pts  = z * 4;
    let tooth_step = TAU / z as f32;
    let mut outer = Vec::with_capacity(total_pts);
    let mut bore  = Vec::with_capacity(total_pts);

    for i in 0..z {
        let base_a = tooth_step * i as f32;
        for (frac, r) in [(0.00_f32, r_root), (0.22, r_root), (0.34, r_tip), (0.66, r_tip)] {
            let a = base_a + frac * tooth_step;
            outer.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            bore.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    let disc = build_hollow_tube_rings(&outer, &bore, hw);

    if hext < 0.0001 {
        return disc;
    }
    let hub_outer = regular_polygon_ring(r_hub, total_pts);
    let hub_bore  = regular_polygon_ring(r_bore, total_pts);
    let hub_disc  = build_hollow_tube_rings(&hub_outer, &hub_bore, hw + hext);
    merge_meshes(&[disc, hub_disc])
}

// ─── ISO 281 Bearing L10 Life Calculator ─────────────────────────────────────

/// Input parameters for the ISO 281 L10 bearing life calculation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BearingLifeParams {
    /// Dynamic load rating C (kN) — from the bearing manufacturer catalog.
    pub dynamic_rating_kn: f32,
    /// Equivalent dynamic bearing load P (kN).
    pub applied_load_kn: f32,
    /// Operating speed (RPM).
    pub speed_rpm: f32,
    /// true = roller bearing (p = 10/3); false = ball bearing (p = 3).
    pub is_roller: bool,
    /// Target operating life (hours) — used to compute the required C rating.
    pub desired_life_hours: f32,
}

impl Default for BearingLifeParams {
    fn default() -> Self {
        Self {
            dynamic_rating_kn:  25.0,
            applied_load_kn:    5.0,
            speed_rpm:          1500.0,
            is_roller:          false,
            desired_life_hours: 10_000.0,
        }
    }
}

/// Results of the ISO 281 L10 bearing life calculation.
#[derive(Debug, Clone)]
pub struct BearingLifeResult {
    /// C/P ratio (dimensionless).
    pub c_p_ratio: f32,
    /// L10 life in millions of revolutions.
    pub l10_millions_rev: f32,
    /// L10 life in operating hours.
    pub l10_hours: f32,
    /// Required dynamic rating C (kN) to achieve `desired_life_hours`.
    pub required_c_for_target_kn: f32,
    /// Life exponent used: 3.0 (ball) or 3.333 (roller).
    pub exponent_p: f32,
}

/// Computes ISO 281 L10 bearing life given load rating, applied load, and speed.
#[must_use]
pub fn compute_bearing_life(params: &BearingLifeParams) -> BearingLifeResult {
    let c    = params.dynamic_rating_kn.max(0.001);
    let p    = params.applied_load_kn.max(0.001);
    let n    = params.speed_rpm.max(0.1);
    let exp  = if params.is_roller { 10.0_f32 / 3.0 } else { 3.0_f32 };

    let c_p_ratio      = c / p;
    let l10_mil        = c_p_ratio.powf(exp);
    let l10_hours      = l10_mil * 1_000_000.0 / (60.0 * n);
    // Required C: target_L10_mil = desired_hours × 60n / 10^6; C_req = P × target^(1/p)
    let target_l10_mil = (params.desired_life_hours.max(1.0) * 60.0 * n) / 1_000_000.0;
    let required_c     = p * target_l10_mil.powf(1.0 / exp);

    BearingLifeResult { c_p_ratio, l10_millions_rev: l10_mil, l10_hours, required_c_for_target_kn: required_c, exponent_p: exp }
}
