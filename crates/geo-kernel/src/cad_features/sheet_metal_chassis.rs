//! Sheet-Metal Flanged Bracket, DIN-35 Rail Clip, Slotted C-Channel Strut,
//! Structural Gusset Plate, and Press-Brake Air-Bending Tonnage Calculator (v1.25.0).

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

fn add_prism_extruded_z(mesh: &mut Mesh, poly_xy: &[(f32, f32)], depth_z: f32) {
    if poly_xy.len() < 3 {
        return;
    }
    let hz = depth_z * 0.5;
    let mut front = Vec::with_capacity(poly_xy.len());
    let mut back = Vec::with_capacity(poly_xy.len());
    for &(x, y) in poly_xy {
        back.push(mesh.add_vertex(Vec3::new(x, y, -hz)));
        front.push(mesh.add_vertex(Vec3::new(x, y, hz)));
    }
    let n = poly_xy.len();
    for i in 0..n {
        let next = (i + 1) % n;
        let _ = mesh.add_face(&[back[i], back[next], front[next], front[i]]);
    }
    let back_rev: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_rev);
    let _ = mesh.add_face(&front);
}

/// Parameters for a bent sheet-metal flanged L-bracket with stiffening ribs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlangedBracketParams {
    pub base_length: f32,
    pub vertical_height: f32,
    pub width: f32,
    pub thickness: f32,
    pub rib_depth: f32,
}

impl Default for FlangedBracketParams {
    fn default() -> Self {
        Self {
            base_length: 60.0,
            vertical_height: 55.0,
            width: 40.0,
            thickness: 3.0,
            rib_depth: 18.0,
        }
    }
}

/// Generates a bent sheet-metal 90° flanged bracket with two side stiffening ribs.
#[must_use]
pub fn generate_flanged_bracket(params: &FlangedBracketParams) -> Mesh {
    let mut mesh = Mesh::new();
    let base_l = params.base_length.clamp(10.0, 500.0);
    let vert_h = params.vertical_height.clamp(10.0, 500.0);
    let width = params.width.clamp(8.0, 400.0);
    let t = params.thickness.clamp(0.5, 25.0);
    let rib_d = params.rib_depth.clamp(4.0, base_l * 0.85);

    // Horizontal base leg
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(base_l * 0.5, t * 0.5, 0.0),
        Vec3::new(base_l * 0.5, t * 0.5, width * 0.5),
    );
    // Vertical leg
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(t * 0.5, vert_h * 0.5, 0.0),
        Vec3::new(t * 0.5, vert_h * 0.5, width * 0.5),
    );
    // Two triangular stiffening gusset flanges on +/-Z edges
    let rib_h = (vert_h - t).clamp(4.0, vert_h);
    let poly = [(t, t), (t + rib_d, t), (t, t + rib_h * 0.75)];
    let mut parts = vec![mesh];
    for side in [-1.0_f32, 1.0] {
        let z_off = side * (width * 0.5 - t * 0.5);
        let mut rib = Mesh::new();
        add_prism_extruded_z(&mut rib, &poly, t);
        for v in rib.vertices.values_mut() {
            v.position.z += z_off;
        }
        parts.push(rib);
    }
    crate::merge_meshes(&parts)
}

/// Parameters for a snap-on DIN-35 rail enclosure mounting clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DinRailClipParams {
    pub clip_width: f32,
    pub body_length: f32,
    pub body_height: f32,
    pub rail_slot_width: f32,
    pub wall_thickness: f32,
}

impl Default for DinRailClipParams {
    fn default() -> Self {
        Self {
            clip_width: 18.0,
            body_length: 48.0,
            body_height: 14.0,
            rail_slot_width: 35.4,
            wall_thickness: 3.0,
        }
    }
}

/// Generates a snap-on DIN-35 rail clip with retaining jaws and release tab.
#[must_use]
pub fn generate_din_rail_clip(params: &DinRailClipParams) -> Mesh {
    let mut mesh = Mesh::new();
    let w = params.clip_width.clamp(5.0, 120.0);
    let len = params.body_length.clamp(params.rail_slot_width + 6.0, 200.0);
    let h = params.body_height.clamp(6.0, 60.0);
    let slot_w = params.rail_slot_width.clamp(15.0, len - 4.0);
    let t = params.wall_thickness.clamp(1.0, 10.0);

    // Top spine plate
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, h - t * 0.5, 0.0),
        Vec3::new(len * 0.5, t * 0.5, w * 0.5),
    );
    // Two side legs straddling the 35 mm DIN rail
    let leg_h = (h - t).max(2.0);
    let leg_x = slot_w * 0.5 + t * 0.5;
    for side in [-1.0_f32, 1.0] {
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * leg_x, leg_h * 0.5, 0.0),
            Vec3::new(t * 0.5, leg_h * 0.5, w * 0.5),
        );
        // Inward retaining lip under DIN rail flange
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * (slot_w * 0.5 - t * 0.6), t * 0.5, 0.0),
            Vec3::new(t * 0.8, t * 0.5, w * 0.5),
        );
    }
    // Release pull tab on +X
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(len * 0.5 + t * 1.2, h * 0.45, 0.0),
        Vec3::new(t * 1.2, t * 0.45, w * 0.35),
    );
    mesh
}

/// Parameters for a slotted C-channel / Unistrut framing profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlottedChannelParams {
    pub width: f32,
    pub height: f32,
    pub length: f32,
    pub wall_thickness: f32,
    pub lip_return: f32,
}

impl Default for SlottedChannelParams {
    fn default() -> Self {
        Self {
            width: 41.0,
            height: 41.0,
            length: 160.0,
            wall_thickness: 2.5,
            lip_return: 7.0,
        }
    }
}

/// Generates a slotted C-channel / Unistrut framing strut with inward-turned lips.
#[must_use]
pub fn generate_slotted_channel(params: &SlottedChannelParams) -> Mesh {
    let mut mesh = Mesh::new();
    let w = params.width.clamp(10.0, 200.0);
    let h = params.height.clamp(10.0, 200.0);
    let len = params.length.clamp(10.0, 2000.0);
    let t = params.wall_thickness.clamp(0.8, (w.min(h)) * 0.22);
    let lip = params.lip_return.clamp(1.0, h * 0.35);

    // Bottom web
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, t * 0.5, 0.0),
        Vec3::new(w * 0.5, t * 0.5, len * 0.5),
    );
    // Side walls + inward top flanges + downward return lips
    for side in [-1.0_f32, 1.0] {
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * (w * 0.5 - t * 0.5), h * 0.5, 0.0),
            Vec3::new(t * 0.5, h * 0.5, len * 0.5),
        );
        let top_flange_w = (w * 0.24).max(t * 2.0);
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * (w * 0.5 - top_flange_w * 0.5), h - t * 0.5, 0.0),
            Vec3::new(top_flange_w * 0.5, t * 0.5, len * 0.5),
        );
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * (w * 0.5 - top_flange_w + t * 0.5), h - lip * 0.5, 0.0),
            Vec3::new(t * 0.5, lip * 0.5, len * 0.5),
        );
    }
    mesh
}

/// Parameters for a structural corner gusset plate with bolt bosses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GussetPlateParams {
    pub leg_length: f32,
    pub thickness: f32,
    pub tip_flat: f32,
    pub boss_radius: f32,
}

impl Default for GussetPlateParams {
    fn default() -> Self {
        Self {
            leg_length: 80.0,
            thickness: 5.0,
            tip_flat: 16.0,
            boss_radius: 5.5,
        }
    }
}

/// Generates a chamfered L-corner structural gusset plate with mounting bosses.
#[must_use]
pub fn generate_gusset_plate(params: &GussetPlateParams) -> Mesh {
    let mut mesh = Mesh::new();
    let leg = params.leg_length.clamp(15.0, 500.0);
    let t = params.thickness.clamp(1.0, 40.0);
    let flat = params.tip_flat.clamp(4.0, leg * 0.45);
    let boss_r = params.boss_radius.clamp(1.5, flat * 0.48);

    let poly = [
        (0.0, 0.0),
        (leg, 0.0),
        (leg, flat),
        (flat, leg),
        (0.0, leg),
    ];
    add_prism_extruded_z(&mut mesh, &poly, t);

    // Three raised bolt pad bosses along the corner legs
    let pads = [
        Vec3::new(flat * 0.75, flat * 0.75, 0.0),
        Vec3::new(leg * 0.72, flat * 0.55, 0.0),
        Vec3::new(flat * 0.55, leg * 0.72, 0.0),
    ];
    let mut parts = vec![mesh];
    for p in pads {
        let mut cyl = Mesh::new();
        add_cylinder_y(&mut cyl, Vec3::ZERO, boss_r, t + 1.4, 16);
        // Rotate cylinder axis from Y to Z so it sits normal to the plate face
        for v in cyl.vertices.values_mut() {
            let y = v.position.y;
            let z = v.position.z;
            v.position.y = -z + p.y;
            v.position.z = y + p.z;
            v.position.x += p.x;
        }
        parts.push(cyl);
    }
    crate::merge_meshes(&parts)
}

/// Input parameters for press-brake air-bending tonnage calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PressBrakeTonnageInput {
    /// Sheet thickness (mm).
    pub thickness_mm: f32,
    /// Bend length (mm).
    pub bend_length_mm: f32,
    /// V-die opening width (mm, typically 8 * thickness).
    pub die_opening_mm: f32,
    /// Material ultimate tensile strength (MPa, ~400 MPa for mild steel, ~270 for 5052 Al).
    pub tensile_strength_mpa: f32,
}

impl Default for PressBrakeTonnageInput {
    fn default() -> Self {
        Self {
            thickness_mm: 3.0,
            bend_length_mm: 500.0,
            die_opening_mm: 24.0,
            tensile_strength_mpa: 400.0,
        }
    }
}

/// Output results from press-brake air-bending calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PressBrakeTonnageResult {
    pub force_kn: f32,
    pub force_us_tons: f32,
    pub inside_radius_mm: f32,
    pub min_flange_mm: f32,
}

/// Computes air-bending press-brake force (kN and US tons), inside bend radius, and min flange.
#[must_use]
pub fn compute_press_brake_tonnage(input: &PressBrakeTonnageInput) -> PressBrakeTonnageResult {
    let t = input.thickness_mm.max(0.2);
    let len = input.bend_length_mm.max(1.0);
    let v = input.die_opening_mm.max(t * 4.0);
    let uts = input.tensile_strength_mpa.max(50.0);

    // Standard air-bending formula: F(kN) = 1.42 * UTS(MPa) * L(m) * t^2(mm) / V(mm)
    let len_m = len * 0.001;
    let force_kn = (1.42 * uts * len_m * t * t) / v;
    let force_us_tons = force_kn * 0.112404;
    let inside_radius_mm = v * 0.16;
    let min_flange_mm = v * 0.71;

    PressBrakeTonnageResult {
        force_kn,
        force_us_tons,
        inside_radius_mm,
        min_flange_mm,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flanged_bracket_generates_nonempty_mesh() {
        let mesh = generate_flanged_bracket(&FlangedBracketParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_din_rail_clip_generates_nonempty_mesh() {
        let mesh = generate_din_rail_clip(&DinRailClipParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!(mx.x - mn.x > 40.0);
    }

    #[test]
    fn test_slotted_channel_generates_nonempty_mesh() {
        let mesh = generate_slotted_channel(&SlottedChannelParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.z - mn.z - 160.0).abs() < 1e-3);
    }

    #[test]
    fn test_gusset_plate_generates_nonempty_mesh() {
        let mesh = generate_gusset_plate(&GussetPlateParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_compute_press_brake_tonnage_mild_steel() {
        let res = compute_press_brake_tonnage(&PressBrakeTonnageInput::default());
        assert!(res.force_kn > 100.0 && res.force_kn < 115.0);
        assert!(res.force_us_tons > 11.0 && res.force_us_tons < 14.0);
        assert!((res.inside_radius_mm - 3.84).abs() < 0.05);
        assert!(res.min_flange_mm > 16.0);
    }
}
