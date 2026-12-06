//! Slotted Angle Gusset, 2U Rack-Mount Ear, T-Slot Hammer Nut, Split Tube Clamp,
//! and Press-Brake Sheet-Metal Bending Allowance & Tonnage Calculator (v1.21.0).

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

fn add_extruded_prism_z(mesh: &mut Mesh, profile: &[(f32, f32)], half_z: f32) {
    let n = profile.len();
    if n < 3 {
        return;
    }
    let mut front = Vec::with_capacity(n);
    let mut back = Vec::with_capacity(n);
    for &(x, y) in profile {
        front.push(mesh.add_vertex(Vec3::new(x, y, half_z)));
        back.push(mesh.add_vertex(Vec3::new(x, y, -half_z)));
    }
    for i in 0..n {
        let next = (i + 1) % n;
        let _ = mesh.add_face(&[back[i], back[next], front[next], front[i]]);
    }
    let back_cap: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_cap);
    let _ = mesh.add_face(&front);
}

// ─── Structural Angle Gusset Bracket ──────────────────────────────────────────

/// Parameters for a 90° structural corner bracket with dual triangular stiffening ribs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AngleGussetParams {
    pub leg_length: f32,
    pub width: f32,
    pub plate_thickness: f32,
    pub rib_thickness: f32,
}

impl Default for AngleGussetParams {
    fn default() -> Self {
        Self {
            leg_length: 0.45,
            width: 0.30,
            plate_thickness: 0.04,
            rib_thickness: 0.03,
        }
    }
}

/// Generates a 90° L-shaped corner gusset bracket with twin triangular stiffening webs.
#[must_use]
pub fn generate_angle_gusset(params: &AngleGussetParams) -> Mesh {
    let mut mesh = Mesh::new();
    let leg = params.leg_length.max(0.08);
    let hw = (params.width * 0.5).max(0.04);
    let t = params.plate_thickness.clamp(0.006, leg * 0.35);
    let rt = params.rib_thickness.clamp(0.005, hw * 0.6);

    // Base horizontal leg and vertical leg
    add_box_to_mesh(&mut mesh, Vec3::new(leg * 0.5, t * 0.5, 0.0), Vec3::new(leg * 0.5, t * 0.5, hw));
    add_box_to_mesh(&mut mesh, Vec3::new(t * 0.5, leg * 0.5, 0.0), Vec3::new(t * 0.5, leg * 0.5, hw));

    // Twin triangular stiffening ribs along +/- Z edges
    let rib_profile = [(t, t), (leg * 0.88, t), (t, leg * 0.88)];
    let rib_z_offset = (hw - rt * 0.5).max(0.0);
    for sign in [-1.0_f32, 1.0_f32] {
        let zc = sign * rib_z_offset;
        let mut front = Vec::with_capacity(3);
        let mut back = Vec::with_capacity(3);
        for &(x, y) in &rib_profile {
            front.push(mesh.add_vertex(Vec3::new(x, y, zc + rt * 0.5)));
            back.push(mesh.add_vertex(Vec3::new(x, y, zc - rt * 0.5)));
        }
        for i in 0..3 {
            let next = (i + 1) % 3;
            let _ = mesh.add_face(&[back[i], back[next], front[next], front[i]]);
        }
        let _ = mesh.add_face(&[back[2], back[1], back[0]]);
        let _ = mesh.add_face(&front);
    }

    mesh.update_normals();
    mesh
}

// ─── Folded Sheet-Metal 2U Rack-Mount Ear ─────────────────────────────────────

/// Parameters for a folded 90° sheet-metal rack-mount ear bracket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RackEarParams {
    pub height: f32,
    pub front_flange_width: f32,
    pub side_depth: f32,
    pub thickness: f32,
}

impl Default for RackEarParams {
    fn default() -> Self {
        Self {
            height: 0.60,
            front_flange_width: 0.22,
            side_depth: 0.34,
            thickness: 0.025,
        }
    }
}

/// Generates a folded 90° rack-mount ear with side stiffening return bend and mount bosses.
#[must_use]
pub fn generate_rack_ear(params: &RackEarParams) -> Mesh {
    let mut mesh = Mesh::new();
    let h = params.height.max(0.10);
    let fw = params.front_flange_width.max(0.05);
    let sd = params.side_depth.max(0.05);
    let t = params.thickness.clamp(0.004, fw.min(sd) * 0.35);

    // Front face plate, side chassis plate, and top stiffening lip
    add_box_to_mesh(&mut mesh, Vec3::new(-fw * 0.5, 0.0, t * 0.5), Vec3::new(fw * 0.5, h * 0.5, t * 0.5));
    add_box_to_mesh(&mut mesh, Vec3::new(-t * 0.5, 0.0, -sd * 0.5), Vec3::new(t * 0.5, h * 0.5, sd * 0.5));
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(-fw * 0.25, h * 0.5 - t * 0.5, -sd * 0.5),
        Vec3::new(fw * 0.25, t * 0.5, sd * 0.5),
    );

    // Three rack-bolt bosses on front flange
    let boss_r = (fw * 0.14).max(0.012);
    for frac in [-0.34_f32, 0.0, 0.34] {
        add_cylinder_y(&mut mesh, Vec3::new(-fw * 0.55, frac * h, t * 1.15), boss_r, t * 0.6, 12);
    }

    mesh.update_normals();
    mesh
}

// ─── T-Slot Hammer-Head Anchor Nut ────────────────────────────────────────────

/// Parameters for a drop-in T-slot hammer-head nut for aluminum extrusions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TSlotNutParams {
    pub base_width: f32,
    pub base_length: f32,
    pub base_height: f32,
    pub neck_width: f32,
    pub total_height: f32,
}

impl Default for TSlotNutParams {
    fn default() -> Self {
        Self {
            base_width: 0.24,
            base_length: 0.42,
            base_height: 0.08,
            neck_width: 0.12,
            total_height: 0.16,
        }
    }
}

/// Generates a T-slot hammer-head anchor nut with central threaded boss collar.
#[must_use]
pub fn generate_tslot_nut(params: &TSlotNutParams) -> Mesh {
    let mut mesh = Mesh::new();
    let bw = params.base_width.max(0.04);
    let bl = params.base_length.max(bw);
    let bh = params.base_height.max(0.015);
    let nw = params.neck_width.clamp(0.015, bw * 0.85);
    let th = params.total_height.max(bh + 0.015);

    let profile = [
        (-bw * 0.5, 0.0),
        (bw * 0.5, 0.0),
        (bw * 0.5, bh),
        (nw * 0.5, bh),
        (nw * 0.5, th),
        (-nw * 0.5, th),
        (-nw * 0.5, bh),
        (-bw * 0.5, bh),
    ];
    add_extruded_prism_z(&mut mesh, &profile, bl * 0.5);
    add_cylinder_y(&mut mesh, Vec3::new(0.0, th + 0.01, 0.0), nw * 0.42, 0.025, 16);

    mesh.update_normals();
    mesh
}

// ─── 2-Piece Split Tube Clamping Collar ───────────────────────────────────────

/// Parameters for a 2-piece split clamping tube collar with side bolt ears.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitTubeClampParams {
    pub bore_diameter: f32,
    pub outer_diameter: f32,
    pub width: f32,
    pub split_gap: f32,
    pub segments: usize,
}

impl Default for SplitTubeClampParams {
    fn default() -> Self {
        Self {
            bore_diameter: 0.30,
            outer_diameter: 0.48,
            width: 0.18,
            split_gap: 0.025,
            segments: 32,
        }
    }
}

/// Generates a 2-half split clamping collar with side bolt-ear lugs and clamping gap.
#[must_use]
pub fn generate_split_tube_clamp(params: &SplitTubeClampParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_in = (params.bore_diameter * 0.5).max(0.03);
    let r_out = (params.outer_diameter * 0.5).max(r_in + 0.02);
    let half_w = (params.width * 0.5).max(0.015);
    let gap = params.split_gap.clamp(0.004, r_in * 0.4);
    let segs = (params.segments / 2).clamp(8, 36);

    // Two C-halves separated by `gap` along X
    for side in [-1.0_f32, 1.0_f32] {
        let x_shift = side * gap * 0.5;
        let start_a = if side > 0.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
        let span = std::f32::consts::PI;

        let mut b_in = Vec::with_capacity(segs + 1);
        let mut b_out = Vec::with_capacity(segs + 1);
        let mut t_in = Vec::with_capacity(segs + 1);
        let mut t_out = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let a = start_a + (i as f32 / segs as f32) * span;
            let (ca, sa) = (a.cos(), a.sin());
            b_in.push(mesh.add_vertex(Vec3::new(x_shift + r_in * ca, -half_w, r_in * sa)));
            b_out.push(mesh.add_vertex(Vec3::new(x_shift + r_out * ca, -half_w, r_out * sa)));
            t_in.push(mesh.add_vertex(Vec3::new(x_shift + r_in * ca, half_w, r_in * sa)));
            t_out.push(mesh.add_vertex(Vec3::new(x_shift + r_out * ca, half_w, r_out * sa)));
        }
        for i in 0..segs {
            let _ = mesh.add_face(&[t_in[i], t_out[i], t_out[i + 1], t_in[i + 1]]);
            let _ = mesh.add_face(&[b_in[i], b_in[i + 1], b_out[i + 1], b_out[i]]);
            let _ = mesh.add_face(&[b_in[i], t_in[i], t_in[i + 1], b_in[i + 1]]);
            let _ = mesh.add_face(&[b_out[i], b_out[i + 1], t_out[i + 1], t_out[i]]);
        }
        let _ = mesh.add_face(&[b_in[0], b_out[0], t_out[0], t_in[0]]);
        let _ = mesh.add_face(&[b_in[segs], t_in[segs], t_out[segs], b_out[segs]]);
    }

    // Clamping bolt-ear lugs on +Z and -Z split planes
    let lug_w = (r_out - r_in).max(0.03) * 1.1;
    for sz in [-1.0_f32, 1.0_f32] {
        for sx in [-1.0_f32, 1.0_f32] {
            add_box_to_mesh(
                &mut mesh,
                Vec3::new(sx * (gap * 0.5 + lug_w * 0.5), 0.0, sz * (r_out + lug_w * 0.45)),
                Vec3::new(lug_w * 0.5, half_w * 0.9, lug_w * 0.5),
            );
        }
    }

    mesh.update_normals();
    mesh
}

// ─── Press-Brake Sheet-Metal Bending & Tonnage Calculator ─────────────────────

/// Engineering input for V-die air-bending allowance and press-brake tonnage.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetBendingCalcInput {
    pub thickness_mm: f32,
    pub inside_radius_mm: f32,
    pub bend_angle_deg: f32,
    pub k_factor: f32,
    pub leg_a_mm: f32,
    pub leg_b_mm: f32,
    pub bend_length_mm: f32,
    pub v_die_opening_mm: f32,
    pub uts_mpa: f32,
}

impl Default for SheetBendingCalcInput {
    fn default() -> Self {
        Self {
            thickness_mm: 2.0,
            inside_radius_mm: 2.0,
            bend_angle_deg: 90.0,
            k_factor: 0.42,
            leg_a_mm: 50.0,
            leg_b_mm: 40.0,
            bend_length_mm: 300.0,
            v_die_opening_mm: 16.0,
            uts_mpa: 420.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetBendingCalcResult {
    pub bend_allowance_mm: f32,
    pub bend_deduction_mm: f32,
    pub flat_blank_length_mm: f32,
    pub tonnage_per_meter_kn: f32,
    pub total_tonnage_kn: f32,
}

/// Computes bend allowance, bend deduction, flat blank length, and air-bending press tonnage.
#[must_use]
pub fn compute_sheet_bending(input: &SheetBendingCalcInput) -> SheetBendingCalcResult {
    let t = input.thickness_mm.max(0.2);
    let r = input.inside_radius_mm.max(0.1);
    let angle_deg = input.bend_angle_deg.clamp(5.0, 175.0);
    let k = input.k_factor.clamp(0.1, 0.5);
    let len_m = (input.bend_length_mm * 0.001).max(0.01);
    let v_die = input.v_die_opening_mm.max(t * 4.0);
    let uts = input.uts_mpa.max(50.0);

    let angle_rad = angle_deg.to_radians();
    let ba = angle_rad * (r + k * t);
    let outside_setback = (r + t) * (angle_rad * 0.5).tan();
    let bd = 2.0 * outside_setback - ba;
    let flat = (input.leg_a_mm + input.leg_b_mm - bd).max(0.0);

    // Air bending force (kN/m): P = (1.42 * UTS * t^2) / V_die
    let kn_per_m = (1.42 * uts * t * t) / v_die;
    let total_kn = kn_per_m * len_m;

    SheetBendingCalcResult {
        bend_allowance_mm: ba,
        bend_deduction_mm: bd,
        flat_blank_length_mm: flat,
        tonnage_per_meter_kn: kn_per_m,
        total_tonnage_kn: total_kn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_angle_gusset_when_default_should_be_finite() {
        let mesh = generate_angle_gusset(&AngleGussetParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_rack_ear_when_default_should_be_non_empty() {
        let mesh = generate_rack_ear(&RackEarParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_tslot_nut_when_default_should_be_finite() {
        let mesh = generate_tslot_nut(&TSlotNutParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_split_tube_clamp_when_default_should_be_finite() {
        let mesh = generate_split_tube_clamp(&SplitTubeClampParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_compute_sheet_bending_when_90deg_steel_should_match_formula() {
        let res = compute_sheet_bending(&SheetBendingCalcInput::default());
        // BA = (pi/2) * (2.0 + 0.42 * 2.0) = 4.461 mm
        assert!((res.bend_allowance_mm - 4.461).abs() < 0.05);
        // P/m = 1.42 * 420 * 4 / 16 = 149.1 kN/m
        assert!((res.tonnage_per_meter_kn - 149.1).abs() < 0.5);
        assert!(res.flat_blank_length_mm < 90.0);
    }
}
