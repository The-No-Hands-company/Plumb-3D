//! Dished end cap, concentric pipe reducer, orifice plate,
//! hydraulic manifold block, and thin-wall pressure vessel calculator (v1.18.0).

use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;
const PI:  f32 = std::f32::consts::PI;

// ─── Dished End Cap (2:1 Ellipsoidal) ─────────────────────────────────────────

/// Parameters for a 2:1 ellipsoidal pressure vessel dished end cap.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DishedEndCapParams {
    /// Shell (bore) radius — sets the crown radius (m).
    pub shell_radius_m:  f32,
    /// Wall thickness of the cap (m).
    pub wall_thickness_m: f32,
    /// Straight flange (skirt) height beyond the knuckle (m).
    pub flange_height_m: f32,
    /// Dome profile resolution (rings between apex and knuckle).
    pub dome_rings:      usize,
    /// Revolution segment count.
    pub segments:        usize,
}

impl Default for DishedEndCapParams {
    fn default() -> Self {
        Self {
            shell_radius_m:   0.100,
            wall_thickness_m: 0.008,
            flange_height_m:  0.030,
            dome_rings:       16,
            segments:         48,
        }
    }
}

/// Generates a 2:1 semi-ellipsoidal end cap (dome height = shell_radius / 2)
/// with a wall thickness and cylindrical flange/skirt.
#[must_use]
pub fn generate_dished_end_cap(params: &DishedEndCapParams) -> Mesh {
    let r  = params.shell_radius_m.clamp(0.010, 5.0);
    let t  = params.wall_thickness_m.clamp(0.001, r * 0.5);
    let hf = params.flange_height_m.max(0.0);
    let nr = params.dome_rings.clamp(4, 64);
    let segs = params.segments.clamp(12, 256);

    // 2:1 ellipse: horizontal semi-axis = r, vertical semi-axis = r/2.
    let b  = r * 0.5; // dome height

    // Build profile as a list of (outer_r, y) pairs for the outer dome surface.
    // Parametric: theta from PI/2 (apex) down to 0 (rim).
    let mut profile_out: Vec<(f32, f32)> = Vec::with_capacity(nr + 3);
    let mut profile_in:  Vec<(f32, f32)> = Vec::with_capacity(nr + 3);

    for ri in 0..=nr {
        let theta = PI * 0.5 * (1.0 - ri as f32 / nr as f32);
        let pr    = r * theta.cos();
        let py    = b * theta.sin();
        profile_out.push((pr, py));
        // Inner surface: offset inward by wall thickness along the normal.
        // Approximate by scaling: for 2:1 ellipse the inward offset is roughly t.
        let r_in  = (pr - t).max(0.0);
        let y_in  = (py - t * 0.5).max(0.0);
        profile_in.push((r_in, y_in));
    }

    // Rim: at y=0, outer = r, inner = r-t → flange starts here.
    // Flange (straight skirt): outer r = r, inner r = r-t, going down -hf.
    profile_out.push((r,   0.0));
    profile_out.push((r,  -hf));
    profile_in.push((r - t, 0.0));
    profile_in.push((r - t, -hf));

    // Build outer and inner revolution rings.
    let mut mesh = Mesh::new();
    let n_rings = profile_out.len();

    let mut outer: Vec<Vec<VertexKey>> = Vec::with_capacity(n_rings);
    let mut inner: Vec<Vec<VertexKey>> = Vec::with_capacity(n_rings);

    for ri in 0..n_rings {
        let (ro, yo) = profile_out[ri];
        let (ri_, yi) = profile_in[ri];
        outer.push(build_ring_at(&mut mesh, ro, yo, segs));
        inner.push(build_ring_at(&mut mesh, ri_.max(0.001), yi, segs));
    }

    // Outer dome/flange surface quads.
    for ri in 0..n_rings - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[outer[ri][i], outer[ri][j], outer[ri+1][j], outer[ri+1][i]]);
        }
    }
    // Inner surface quads (reversed winding).
    for ri in 0..n_rings - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[inner[ri][i], inner[ri+1][i], inner[ri+1][j], inner[ri][j]]);
        }
    }
    // Apex cap: connect outer[0] to inner[0].
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = mesh.add_face(&[outer[0][i], inner[0][i], inner[0][j], outer[0][j]]);
    }
    // Bottom rim: connect outer[last] to inner[last].
    let last = n_rings - 1;
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = mesh.add_face(&[inner[last][i], outer[last][i], outer[last][j], inner[last][j]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Concentric Pipe Reducer ───────────────────────────────────────────────────

/// Parameters for a concentric pipe reducer (frustum-shaped transition).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PipeReducerParams {
    /// Large-end (inlet) outer diameter (m).
    pub large_od_m:       f32,
    /// Large-end wall thickness (m).
    pub large_wall_m:     f32,
    /// Small-end (outlet) outer diameter (m).
    pub small_od_m:       f32,
    /// Small-end wall thickness (m).
    pub small_wall_m:     f32,
    /// Overall reducer length (m).
    pub length_m:         f32,
    /// Revolution segment count.
    pub segments:         usize,
}

impl Default for PipeReducerParams {
    fn default() -> Self {
        Self {
            large_od_m:   0.114,
            large_wall_m: 0.006,
            small_od_m:   0.076,
            small_wall_m: 0.005,
            length_m:     0.150,
            segments:     40,
        }
    }
}

/// Generates a concentric pipe reducer as a hollow frustum with matching wall
/// thicknesses at each end.
#[must_use]
pub fn generate_pipe_reducer(params: &PipeReducerParams) -> Mesh {
    let r_lo  = (params.large_od_m * 0.5).clamp(0.005, 2.0);
    let tw_l  = params.large_wall_m.clamp(0.001, r_lo * 0.5);
    let r_li  = r_lo - tw_l;
    let r_so  = (params.small_od_m * 0.5).clamp(0.003, r_lo);
    let tw_s  = params.small_wall_m.clamp(0.001, r_so * 0.5);
    let r_si  = r_so - tw_s;
    let len   = params.length_m.max(0.005);
    let segs  = params.segments.clamp(8, 256);

    let mut mesh = Mesh::new();

    // Four rings: large outer/inner at y=0, small outer/inner at y=len.
    let lo = build_ring_at(&mut mesh, r_lo, 0.0,  segs);
    let li = build_ring_at(&mut mesh, r_li, 0.0,  segs);
    let so = build_ring_at(&mut mesh, r_so, len,  segs);
    let si = build_ring_at(&mut mesh, r_si, len,  segs);

    for i in 0..segs {
        let j = (i + 1) % segs;
        // Outer frustum surface.
        let _ = mesh.add_face(&[lo[i], lo[j], so[j], so[i]]);
        // Inner frustum surface (reversed winding).
        let _ = mesh.add_face(&[li[i], si[i], si[j], li[j]]);
        // Large-end annular face.
        let _ = mesh.add_face(&[li[i], lo[i], lo[j], li[j]]);
        // Small-end annular face.
        let _ = mesh.add_face(&[so[i], si[i], si[j], so[j]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Orifice Plate ────────────────────────────────────────────────────────────

/// Parameters for a thin orifice plate / restriction disc.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrificePlateParams {
    /// Outer (pipe-flange) diameter (m).
    pub outer_diameter_m:  f32,
    /// Plate thickness (m).
    pub thickness_m:       f32,
    /// Central orifice diameter (m).
    pub orifice_diameter_m: f32,
    /// Circular segment resolution.
    pub segments:          usize,
}

impl Default for OrificePlateParams {
    fn default() -> Self {
        Self {
            outer_diameter_m:  0.114,
            thickness_m:       0.006,
            orifice_diameter_m: 0.060,
            segments:          48,
        }
    }
}

/// Generates a thin circular orifice plate with a central bore.
#[must_use]
pub fn generate_orifice_plate(params: &OrificePlateParams) -> Mesh {
    let r_out = (params.outer_diameter_m * 0.5).clamp(0.005, 5.0);
    let hw    = (params.thickness_m * 0.5).clamp(0.0005, r_out * 0.5);
    let r_orifice = (params.orifice_diameter_m * 0.5).clamp(0.001, r_out * 0.95);
    let segs  = params.segments.clamp(8, 256);

    let outer = uniform_circle(r_out,     segs);
    let bore  = uniform_circle(r_orifice, segs);
    let mut m = build_hollow_tube_rings(&outer, &bore, hw);
    m.update_normals();
    m
}

// ─── Hydraulic Manifold Block ─────────────────────────────────────────────────

/// Parameters for a rectangular hydraulic/pneumatic manifold block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HydraulicManifoldParams {
    /// Block length in X (m).
    pub length_m:         f32,
    /// Block height in Y (m).
    pub height_m:         f32,
    /// Block depth in Z (m).
    pub depth_m:          f32,
    /// Port count on the top face (evenly spaced along X).
    pub top_port_count:   usize,
    /// Port diameter (m).
    pub port_diameter_m:  f32,
    /// Port depth (m) — blind ports indicated as short cylinders.
    pub port_depth_m:     f32,
}

impl Default for HydraulicManifoldParams {
    fn default() -> Self {
        Self {
            length_m:        0.200,
            height_m:        0.080,
            depth_m:         0.080,
            top_port_count:  4,
            port_diameter_m: 0.012,
            port_depth_m:    0.040,
        }
    }
}

/// Generates a hydraulic manifold block with port boss indicators on the top face.
/// Ports are shown as cylindrical bosses; use Boolean in-app to convert to true bores.
#[must_use]
pub fn generate_hydraulic_manifold(params: &HydraulicManifoldParams) -> Mesh {
    let lx  = params.length_m.clamp(0.010, 10.0);
    let ly  = params.height_m.clamp(0.010, 5.0);
    let lz  = params.depth_m.clamp(0.010, 5.0);
    let np  = params.top_port_count.clamp(1, 16);
    let r_p = (params.port_diameter_m * 0.5).clamp(0.001, lz * 0.4);
    let pd  = params.port_depth_m.clamp(0.002, ly * 0.9);

    let block = build_box_mesh(0.0, 0.0, 0.0, lx * 0.5, ly * 0.5, lz * 0.5);

    let mut parts = vec![block];
    let top_y  = ly * 0.5;
    let spacing = lx / (np + 1) as f32;
    let cx_z   = 0.0_f32; // centred in Z
    let segs   = 16_usize;

    for i in 0..np {
        let cx = -lx * 0.5 + spacing * (i + 1) as f32;
        let port = build_port_boss(cx, top_y, cx_z, r_p, pd, segs);
        parts.push(port);
    }

    let mut m = merge_meshes(&parts);
    m.update_normals();
    m
}

// ─── Thin-Wall Pressure Vessel Calculator (ASME Sec VIII Div.1) ───────────────

/// Input parameters for thin-wall pressure vessel analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThinWallVesselParams {
    /// Shell inner diameter (mm).
    pub inner_diameter_mm:  f32,
    /// Shell wall thickness (mm).
    pub wall_thickness_mm:  f32,
    /// Design pressure (MPa, gauge).
    pub design_pressure_mpa: f32,
    /// Allowable stress of material (MPa) — from ASME tables (e.g. SA-516 Gr.70 ≈ 138 MPa at 20°C).
    pub allowable_stress_mpa: f32,
    /// Joint efficiency factor E (1.0 = fully radiographed, 0.85 = spot, 0.70 = none).
    pub joint_efficiency:   f32,
    /// Corrosion allowance (mm).
    pub corrosion_mm:       f32,
}

impl Default for ThinWallVesselParams {
    fn default() -> Self {
        Self {
            inner_diameter_mm:   500.0,
            wall_thickness_mm:   10.0,
            design_pressure_mpa:  1.0,
            allowable_stress_mpa: 138.0,
            joint_efficiency:     1.0,
            corrosion_mm:         3.0,
        }
    }
}

/// Results of ASME Section VIII Div.1 thin-wall pressure vessel analysis.
#[derive(Debug, Clone)]
pub struct ThinWallVesselResult {
    /// Minimum required wall thickness for hoop stress (mm), including corrosion.
    pub required_thickness_mm:    f32,
    /// Actual hoop (circumferential) stress at design pressure (MPa).
    pub hoop_stress_mpa:          f32,
    /// Actual longitudinal (axial) stress (MPa) — half of hoop.
    pub longitudinal_stress_mpa:  f32,
    /// Maximum allowable working pressure (MAWP) for this thickness (MPa).
    pub mawp_mpa:                 f32,
    /// Burst pressure estimate (Barlow's formula, MPa).
    pub burst_pressure_mpa:       f32,
    /// Hoop safety factor (allowable / actual hoop stress).
    pub hoop_safety_factor:       f32,
}

/// Computes thin-wall cylindrical pressure vessel sizing per ASME VIII Div.1 UG-27.
#[must_use]
pub fn compute_thin_wall_vessel(params: &ThinWallVesselParams) -> ThinWallVesselResult {
    let di     = (params.inner_diameter_mm * 0.001).max(0.001);
    let r_i    = di * 0.5;
    let t_act  = (params.wall_thickness_mm * 0.001).max(0.0001);
    let p      = params.design_pressure_mpa.max(0.001) * 1.0e6;  // Pa
    let s      = params.allowable_stress_mpa.max(1.0) * 1.0e6;
    let e      = params.joint_efficiency.clamp(0.1, 1.0);
    let ca     = params.corrosion_mm * 0.001;

    // ASME UG-27(c)(1): t_min = P*R / (S*E - 0.6*P)
    let denom  = (s * e - 0.6 * p).max(1.0);
    let t_req  = p * r_i / denom + ca;

    // Effective thickness (net of corrosion).
    let t_eff  = (t_act - ca).max(0.0001);

    // Actual hoop stress: σ_h = P*R / (t_eff * E)
    let sigma_h = p * r_i / (t_eff * e);
    let sigma_l = sigma_h * 0.5; // thin-wall longitudinal = P*R/(2t)

    // MAWP: rearrange UG-27 for P.
    let mawp = s * e * t_eff / (r_i + 0.6 * t_eff);

    // Burst pressure (Barlow's, ultimate strength ≈ 2 × yield → use 2S as UTS estimate).
    let burst = 2.0 * s * t_eff / r_i;

    ThinWallVesselResult {
        required_thickness_mm:   t_req * 1000.0,
        hoop_stress_mpa:         sigma_h / 1.0e6,
        longitudinal_stress_mpa: sigma_l / 1.0e6,
        mawp_mpa:                mawp / 1.0e6,
        burst_pressure_mpa:      burst / 1.0e6,
        hoop_safety_factor:      s / sigma_h.max(1.0),
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn uniform_circle(r: f32, segs: usize) -> Vec<(f32, f32)> {
    (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        (a.cos() * r, a.sin() * r)
    }).collect()
}

fn build_ring_at(mesh: &mut Mesh, r: f32, y: f32, segs: usize) -> Vec<VertexKey> {
    (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r))
    }).collect()
}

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
    let _ = m.add_face(&[v[0], v[3], v[2], v[1]]);
    let _ = m.add_face(&[v[4], v[5], v[6], v[7]]);
    let _ = m.add_face(&[v[0], v[1], v[5], v[4]]);
    let _ = m.add_face(&[v[2], v[3], v[7], v[6]]);
    let _ = m.add_face(&[v[0], v[4], v[7], v[3]]);
    let _ = m.add_face(&[v[1], v[2], v[6], v[5]]);
    m.update_normals();
    m
}

/// Short cylindrical port indicator protruding downward from (cx, top_y, cz).
fn build_port_boss(cx: f32, top_y: f32, cz: f32, r: f32, depth: f32, segs: usize) -> Mesh {
    let segs = segs.max(4);
    let mut m = Mesh::new();
    let top: Vec<VertexKey> = (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        m.add_vertex(Vec3::new(cx + a.cos() * r, top_y, cz + a.sin() * r))
    }).collect();
    let bot: Vec<VertexKey> = (0..segs).map(|i| {
        let a = TAU * i as f32 / segs as f32;
        m.add_vertex(Vec3::new(cx + a.cos() * r, top_y - depth, cz + a.sin() * r))
    }).collect();
    let floor = m.add_vertex(Vec3::new(cx, top_y - depth, cz));
    for i in 0..segs {
        let j = (i + 1) % segs;
        let _ = m.add_face(&[top[i], top[j], bot[j], bot[i]]);
        let _ = m.add_face(&[bot[i], bot[j], floor]);
    }
    m.update_normals();
    m
}
