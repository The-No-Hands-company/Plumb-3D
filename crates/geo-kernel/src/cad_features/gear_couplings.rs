//! Internal ring gear, ratchet wheel, jaw coupling half, 3-step pulley,
//! and involute gear mesh calculator (v1.15.0).

use super::fasteners::regular_polygon_ring;
use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

// ─── Internal (Annular) Ring Gear ─────────────────────────────────────────────

/// Parameters for an internal (annular/ring) gear as used in planetary gearsets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalRingGearParams {
    /// Gear module (m); must match the paired planet/sun gear module.
    pub module_size: f32,
    /// Number of internal teeth (40..=200).
    pub tooth_count: usize,
    /// Gear face width (m).
    pub face_width_m: f32,
    /// Structural wall thickness beyond the tooth root (m).
    pub wall_thickness_m: f32,
}

impl Default for InternalRingGearParams {
    fn default() -> Self {
        Self {
            module_size:      0.03,
            tooth_count:      60,
            face_width_m:     0.06,
            wall_thickness_m: 0.015,
        }
    }
}

/// Generates an internal (annular) ring gear with teeth pointing inward.
/// The outer profile is a smooth housing ring; the inner profile carries the toothed bore.
#[must_use]
pub fn generate_internal_ring_gear(params: &InternalRingGearParams) -> Mesh {
    let m       = params.module_size.clamp(0.002, 0.3);
    let z       = params.tooth_count.clamp(12, 200);
    let r_pitch = 0.5 * m * z as f32;
    // Internal gear: tips point inward (smaller r), roots at larger r
    let r_tip   = (r_pitch - m).max(0.005);
    let r_root  = r_pitch + 1.25 * m;
    let r_outer = r_root + params.wall_thickness_m.max(0.002);
    let hw      = (params.face_width_m * 0.5).max(0.001);

    let total_pts  = z * 4;
    let tooth_step = TAU / z as f32;
    let mut inner = Vec::with_capacity(total_pts); // toothed bore
    let mut outer = Vec::with_capacity(total_pts); // smooth housing

    for i in 0..z {
        let base_a = tooth_step * i as f32;
        // Tooth tip points INWARD (r_tip < r_root): same profile fractions as spur gear
        for (frac, r) in [(0.00_f32, r_root), (0.22, r_root), (0.34, r_tip), (0.66, r_tip)] {
            let a = base_a + frac * tooth_step;
            inner.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            outer.push((a.cos() * r_outer, a.sin() * r_outer));
        }
    }

    build_hollow_tube_rings(&outer, &inner, hw)
}

// ─── Ratchet Wheel ────────────────────────────────────────────────────────────

/// Parameters for a ratchet gear with asymmetric sawtooth teeth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatchetWheelParams {
    /// Gear module (m) — determines tooth size relative to pitch radius.
    pub module_size: f32,
    /// Number of ratchet teeth (8..=72).
    pub tooth_count: usize,
    /// Gear face width (m).
    pub face_width_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Hub outer diameter (m).
    pub hub_diameter_m: f32,
    /// Hub height on each side of the face (m).
    pub hub_height_m: f32,
}

impl Default for RatchetWheelParams {
    fn default() -> Self {
        Self {
            module_size:      0.04,
            tooth_count:      18,
            face_width_m:     0.025,
            bore_diameter_m:  0.016,
            hub_diameter_m:   0.040,
            hub_height_m:     0.010,
        }
    }
}

/// Generates a ratchet wheel with steep advance faces (≈2% of tooth pitch) and gradual
/// release ramps (≈45% of tooth pitch), giving one-way mechanical advantage.
#[must_use]
pub fn generate_ratchet_wheel(params: &RatchetWheelParams) -> Mesh {
    let m       = params.module_size.clamp(0.002, 0.3);
    let z       = params.tooth_count.clamp(8, 72);
    let r_pitch = 0.5 * m * z as f32;
    let r_tip   = r_pitch + m;
    let r_root  = (r_pitch - 1.0 * m).max(0.001);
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
        // Asymmetric sawtooth: near-vertical advance face (0→2%), flat tip (2→55%), gradual ramp (55→100%)
        for (frac, r) in [(0.00_f32, r_root), (0.02, r_tip), (0.55, r_tip), (0.99, r_root)] {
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

// ─── Jaw (Spider) Coupling Half ───────────────────────────────────────────────

/// Parameters for one half of a jaw/spider coupling.
/// Generate two of these at opposite ends of the spider elastomer to form a full coupling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JawCouplingParams {
    /// Number of jaws (lobes): 3 or 6.
    pub jaw_count: usize,
    /// Outer radius of the jaws (m).
    pub jaw_radius_m: f32,
    /// Hub outer radius — jaws project from this (m).
    pub hub_radius_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Jaw height (axial length of the jaw portion) (m).
    pub jaw_height_m: f32,
    /// Hub body height behind the jaws (m).
    pub hub_height_m: f32,
}

impl Default for JawCouplingParams {
    fn default() -> Self {
        Self {
            jaw_count:        3,
            jaw_radius_m:     0.040,
            hub_radius_m:     0.025,
            bore_diameter_m:  0.012,
            jaw_height_m:     0.020,
            hub_height_m:     0.030,
        }
    }
}

/// Generates one half of a jaw/spider coupling with N lobes projecting from a hub body.
/// Jaws occupy ≈42% of each angular sector; gaps between jaws receive the spider elastomer lobes.
#[must_use]
pub fn generate_jaw_coupling_half(params: &JawCouplingParams) -> Mesh {
    let n       = params.jaw_count.clamp(3, 6);
    let r_jaw   = params.jaw_radius_m.max(0.005);
    let r_hub   = params.hub_radius_m.clamp(0.002, r_jaw * 0.90);
    let r_bore  = (params.bore_diameter_m * 0.5).clamp(0.001, r_hub * 0.80);
    let hw_jaw  = (params.jaw_height_m * 0.5).max(0.001);
    let hw_hub  = (params.hub_height_m * 0.5).max(0.001);

    let total_pts  = n * 4;
    let lobe_step  = TAU / n as f32;
    let mut outer_jaw  = Vec::with_capacity(total_pts);
    let mut bore_jaw   = Vec::with_capacity(total_pts);
    let mut outer_hub  = Vec::with_capacity(total_pts);
    let mut bore_hub   = Vec::with_capacity(total_pts);

    for i in 0..n {
        let base_a = lobe_step * i as f32;
        // Jaw lobe: 0.00→0.42 = jaw face, 0.47→0.99 = gap at hub radius
        for (frac, r) in [(0.00_f32, r_jaw), (0.42, r_jaw), (0.47, r_hub), (0.99, r_hub)] {
            let a = base_a + frac * lobe_step;
            outer_jaw.push((a.cos() * r, a.sin() * r));
        }
        for k in 0..4 {
            let a = base_a + lobe_step * (k as f32 * 0.25);
            bore_jaw.push((a.cos() * r_bore, a.sin() * r_bore));
            outer_hub.push((a.cos() * r_hub, a.sin() * r_hub));
            bore_hub.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    let jaw_disc = build_hollow_tube_rings(&outer_jaw, &bore_jaw, hw_jaw);
    let hub_disc = build_hollow_tube_rings(&outer_hub, &bore_hub, hw_hub + hw_jaw);
    merge_meshes(&[jaw_disc, hub_disc])
}

// ─── 3-Step Flat Belt Pulley ──────────────────────────────────────────────────

/// Parameters for a 3-step (3-diameter) flat belt or rope pulley.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepPulleyParams {
    /// Outer radius of step 1 (largest, m).
    pub step1_radius_m: f32,
    /// Axial width of step 1 (m).
    pub step1_width_m: f32,
    /// Outer radius of step 2 (m).
    pub step2_radius_m: f32,
    /// Axial width of step 2 (m).
    pub step2_width_m: f32,
    /// Outer radius of step 3 (smallest, m).
    pub step3_radius_m: f32,
    /// Axial width of step 3 (m).
    pub step3_width_m: f32,
    /// Central bore diameter (m).
    pub bore_diameter_m: f32,
    /// Circumferential segments.
    pub segments: usize,
}

impl Default for StepPulleyParams {
    fn default() -> Self {
        Self {
            step1_radius_m: 0.075,
            step1_width_m:  0.020,
            step2_radius_m: 0.055,
            step2_width_m:  0.020,
            step3_radius_m: 0.040,
            step3_width_m:  0.020,
            bore_diameter_m: 0.016,
            segments:        48,
        }
    }
}

/// Generates a 3-step flat belt pulley as a closed solid of revolution.
/// Steps descend in radius from left to right; share a common bore throughout.
#[must_use]
pub fn generate_step_pulley(params: &StepPulleyParams) -> Mesh {
    let mut mesh = Mesh::new();

    let n   = params.segments.clamp(12, 64);
    let r1  = params.step1_radius_m.max(0.005);
    let r2  = params.step2_radius_m.clamp(0.003, r1);
    let r3  = params.step3_radius_m.clamp(0.002, r2);
    let rb  = (params.bore_diameter_m * 0.5).clamp(0.001, r3 * 0.80);
    let w1  = params.step1_width_m.max(0.001);
    let w2  = params.step2_width_m.max(0.001);
    let w3  = params.step3_width_m.max(0.001);
    let half = (w1 + w2 + w3) * 0.5;

    // Closed revolution profile: (y, r) pairs from left-bore-edge clockwise around cross-section.
    // Pairs at same Y form flat caps; pairs at same R form cylindrical walls.
    // Ring 0 and ring 7 (both at rb) connect as the bore wall.
    let profile: [(f32, f32); 8] = [
        (-half,           rb), // 0: bore left
        (-half,           r1), // 1: outer left
        (-half + w1,      r1), // 2: outer step1 right
        (-half + w1,      r2), // 3: outer step2 left
        (-half + w1 + w2, r2), // 4: outer step2 right
        (-half + w1 + w2, r3), // 5: outer step3 left
        (half,            r3), // 6: outer right
        (half,            rb), // 7: bore right
    ];

    let rings: Vec<Vec<VertexKey>> = profile.iter().map(|&(y, r)| {
        (0..n).map(|i| {
            let phi = (i as f32 / n as f32) * TAU;
            mesh.add_vertex(Vec3::new(r * phi.cos(), y, r * phi.sin()))
        }).collect()
    }).collect();

    // Connect adjacent rings (0→1, 1→2, … 6→7) with quads
    for idx in 0..7usize {
        let r0 = &rings[idx];
        let r1 = &rings[idx + 1];
        for w in 0..n {
            let wn = (w + 1) % n;
            let _ = mesh.add_face(&[r0[w], r1[w], r1[wn], r0[wn]]);
        }
    }

    // Close the bore wall: ring 7 (right bore edge) → ring 0 (left bore edge), inward-facing
    let r7 = &rings[7];
    let r0 = &rings[0];
    for w in 0..n {
        let wn = (w + 1) % n;
        let _ = mesh.add_face(&[r7[w], r0[w], r0[wn], r7[wn]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Involute Spur Gear Mesh Calculator ───────────────────────────────────────

/// Parameters for an involute spur gear mesh analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoluteGearMeshParams {
    /// Gear module m (mm).
    pub module_mm: f32,
    /// Pressure angle φ (degrees). Standard: 20°.
    pub pressure_angle_deg: f32,
    /// Number of teeth on gear 1 (driver).
    pub teeth_1: usize,
    /// Number of teeth on gear 2 (driven).
    pub teeth_2: usize,
    /// Profile shift coefficient x1 for gear 1 (0 = standard).
    pub profile_shift_1: f32,
    /// Profile shift coefficient x2 for gear 2 (0 = standard).
    pub profile_shift_2: f32,
}

impl Default for InvoluteGearMeshParams {
    fn default() -> Self {
        Self {
            module_mm:          3.0,
            pressure_angle_deg: 20.0,
            teeth_1:            20,
            teeth_2:            40,
            profile_shift_1:    0.0,
            profile_shift_2:    0.0,
        }
    }
}

/// Results of the involute spur gear mesh analysis.
#[derive(Debug, Clone)]
pub struct InvoluteGearMeshResult {
    /// Standard (theoretical) center distance (mm).
    pub standard_center_distance_mm: f32,
    /// Working center distance accounting for profile shift (mm).
    pub working_center_distance_mm: f32,
    /// Gear ratio (z2 / z1).
    pub gear_ratio: f32,
    /// Pitch diameter of gear 1 (mm).
    pub pitch_diameter_1_mm: f32,
    /// Pitch diameter of gear 2 (mm).
    pub pitch_diameter_2_mm: f32,
    /// Addendum of gear 1 (mm).
    pub addendum_1_mm: f32,
    /// Addendum of gear 2 (mm).
    pub addendum_2_mm: f32,
    /// Transverse contact ratio εα; must be > 1.2 for smooth meshing.
    pub contact_ratio: f32,
    /// Undercutting risk on gear 1: true if z1 < z_min for the given pressure angle.
    pub undercut_risk_1: bool,
    /// Undercutting risk on gear 2: true if z2 < z_min.
    pub undercut_risk_2: bool,
    /// Minimum tooth count to avoid undercutting at this pressure angle.
    pub z_min_no_undercut: f32,
}

/// Computes involute spur gear mesh geometry per ISO 21771 / DIN 3960.
/// Profile-shifted gears are supported (x ≠ 0).
#[must_use]
pub fn compute_involute_gear_mesh(params: &InvoluteGearMeshParams) -> InvoluteGearMeshResult {
    let m   = params.module_mm.max(0.1);
    let phi = params.pressure_angle_deg.clamp(10.0, 30.0).to_radians();
    let z1  = params.teeth_1.clamp(5, 500) as f32;
    let z2  = params.teeth_2.clamp(5, 500) as f32;
    let x1  = params.profile_shift_1;
    let x2  = params.profile_shift_2;

    let d1 = m * z1; // pitch diameter
    let d2 = m * z2;
    let r1 = d1 * 0.5;
    let r2 = d2 * 0.5;

    let a_std  = (r1 + r2).abs(); // standard center distance
    let inv_phi = phi.tan() - phi; // involute function at phi

    // Involute function: inv(x) = tan(x) - x
    fn involute(angle: f32) -> f32 { angle.tan() - angle }

    // Working pressure angle from profile shift: inv(φ_w) = inv(φ) + 2(x1+x2)tan(φ)/(z1+z2)
    let inv_phi_w = inv_phi + 2.0 * (x1 + x2) * phi.tan() / (z1 + z2);
    // Newton-Raphson to solve inv(phi_w) = inv_phi_w
    let mut phi_w = phi;
    for _ in 0..20 {
        let f   = involute(phi_w) - inv_phi_w;
        let df  = phi_w.tan().powi(2); // d(inv)/dphi = tan²(phi)
        if df.abs() < 1e-10 { break; }
        phi_w -= f / df;
        phi_w = phi_w.clamp(0.01, 1.4);
    }
    let a_w = a_std * phi.cos() / phi_w.cos();

    // Addenda with profile shift
    let ha1 = m * (1.0 + x1);
    let ha2 = m * (1.0 + x2);

    // Tip radii and contact ratio (εα)
    let ra1 = r1 + ha1;
    let ra2 = r2 + ha2;
    let rb1 = r1 * phi.cos();
    let rb2 = r2 * phi.cos();
    // Length of path of contact
    let g_a = (ra1 * ra1 - rb1 * rb1).max(0.0).sqrt() - a_w * phi_w.sin();
    let g_f = (ra2 * ra2 - rb2 * rb2).max(0.0).sqrt() - a_w * phi_w.sin();
    let contact_ratio = (g_a + g_f).abs() / (m * std::f32::consts::PI * phi.cos());

    // Minimum teeth to avoid undercutting: z_min = 2/(sin²(φ)) for no profile shift
    let z_min = 2.0 / (phi.sin() * phi.sin());

    InvoluteGearMeshResult {
        standard_center_distance_mm: a_std,
        working_center_distance_mm: a_w,
        gear_ratio: z2 / z1,
        pitch_diameter_1_mm: d1,
        pitch_diameter_2_mm: d2,
        addendum_1_mm: ha1,
        addendum_2_mm: ha2,
        contact_ratio,
        undercut_risk_1: z1 < z_min,
        undercut_risk_2: z2 < z_min,
        z_min_no_undercut: z_min,
    }
}
