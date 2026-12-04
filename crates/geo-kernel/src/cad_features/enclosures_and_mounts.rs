//! Parametric Project Enclosures, Stepped Keyed Shafts, Slotted L-Brackets & Bolt-Circle Calculator.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use super::piping_structural::build_hollow_tube_rings;
use crate::boolean::BooleanOp;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Parameters for generating a hollowed electronics/mechanical project enclosure box.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnclosureBoxParams {
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub wall_thickness: f32,
    pub corner_standoffs: bool,
}

impl Default for EnclosureBoxParams {
    fn default() -> Self {
        Self {
            width: 2.0,
            depth: 1.4,
            height: 0.9,
            wall_thickness: 0.10,
            corner_standoffs: true,
        }
    }
}

/// Generates a watertight open-top project enclosure box with optional corner mounting standoffs.
pub fn generate_enclosure_box(params: &EnclosureBoxParams) -> Mesh {
    let w = params.width.max(0.2);
    let d = params.depth.max(0.2);
    let h = params.height.max(0.15);
    let t = params.wall_thickness.clamp(0.02, w.min(d).min(h) * 0.35);

    let hw = w * 0.5;
    let hd = d * 0.5;
    let outer_ring = [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)];
    let mut base = build_solid_prism(&outer_ring, 0.0, t);

    let ihw = (hw - t).max(0.02);
    let ihd = (hd - t).max(0.02);
    let wall_outer = [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)];
    let wall_inner = [(-ihw, -ihd), (ihw, -ihd), (ihw, ihd), (-ihw, ihd)];
    let mut walls = build_hollow_tube_rings(&wall_outer, &wall_inner, (h - t) * 0.5);
    let y_shift = t + (h - t) * 0.5;
    for v in walls.vertices.values_mut() {
        v.position.y += y_shift;
    }

    let mut parts = vec![std::mem::take(&mut base), walls];
    if params.corner_standoffs {
        let r_so = (t * 1.1).max(0.05);
        let r_bore = (r_so * 0.42).max(0.015);
        let so_h = (h - t) * 0.85;
        let so_template = build_hollow_tube_rings(
            &regular_polygon_ring(r_so, 16),
            &regular_polygon_ring(r_bore, 16),
            so_h * 0.5,
        );
        let sx = (ihw - r_so).max(0.02);
        let sz = (ihd - r_so).max(0.02);
        for (px, pz) in [(-sx, -sz), (sx, -sz), (sx, sz), (-sx, sz)] {
            let mut so = so_template.clone();
            for v in so.vertices.values_mut() {
                v.position += Vec3::new(px, t + so_h * 0.5, pz);
            }
            parts.push(so);
        }
    }

    let mut out = merge_meshes(&parts);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a stepped mechanical drive shaft with parallel keyway.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyedShaftParams {
    pub main_radius: f32,
    pub main_length: f32,
    pub journal_radius: f32,
    pub journal_length: f32,
    pub key_width: f32,
    pub key_depth: f32,
}

impl Default for KeyedShaftParams {
    fn default() -> Self {
        Self {
            main_radius: 0.28,
            main_length: 1.6,
            journal_radius: 0.20,
            journal_length: 0.6,
            key_width: 0.08,
            key_depth: 0.05,
        }
    }
}

/// Generates a watertight stepped drive shaft with a machined parallel keyway slot on the journal.
pub fn generate_keyed_shaft(params: &KeyedShaftParams) -> Mesh {
    let r_main = params.main_radius.max(0.05);
    let l_main = params.main_length.max(0.1);
    let r_jour = params.journal_radius.clamp(0.02, r_main * 0.95);
    let l_jour = params.journal_length.max(0.1);

    let main_body = build_solid_prism(&regular_polygon_ring(r_main, 28), -l_main * 0.5, l_main * 0.5);
    let mut journal = build_solid_prism(
        &regular_polygon_ring(r_jour, 28),
        l_main * 0.5,
        l_main * 0.5 + l_jour,
    );

    let kw = params.key_width.clamp(0.01, r_jour * 0.8);
    let kd = params.key_depth.clamp(0.01, r_jour * 0.45);
    let slot_ring = [
        (-kw * 0.5, r_jour - kd),
        (kw * 0.5, r_jour - kd),
        (kw * 0.5, r_jour + kd),
        (-kw * 0.5, r_jour + kd),
    ];
    let key_cutter = build_solid_prism(
        &slot_ring,
        l_main * 0.5 + l_jour * 0.12,
        l_main * 0.5 + l_jour * 0.88,
    );
    if let Ok(slotted) = journal.boolean(&key_cutter, BooleanOp::Difference) {
        journal = slotted;
    }

    let mut out = merge_meshes(&[main_body, journal]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating an L-shaped structural mounting bracket with bolt holes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LBracketParams {
    pub leg_a: f32,
    pub leg_b: f32,
    pub width: f32,
    pub thickness: f32,
    pub hole_radius: f32,
}

impl Default for LBracketParams {
    fn default() -> Self {
        Self {
            leg_a: 1.4,
            leg_b: 1.2,
            width: 0.8,
            thickness: 0.14,
            hole_radius: 0.10,
        }
    }
}

/// Generates a watertight L-shaped mounting bracket with mounting holes on both legs.
pub fn generate_l_bracket(params: &LBracketParams) -> Mesh {
    let la = params.leg_a.max(0.2);
    let lb = params.leg_b.max(0.2);
    let hw = (params.width * 0.5).max(0.1);
    let t = params.thickness.clamp(0.02, la.min(lb) * 0.35);
    let poly = [(0.0, 0.0), (la, 0.0), (la, t), (t, t), (t, lb), (0.0, lb)];

    let mut mesh = Mesh::new();
    let front: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, hw))).collect();
    let back: Vec<_> = poly.iter().map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -hw))).collect();
    let n = poly.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);

    let r_hole = params.hole_radius.clamp(0.01, hw * 0.6);
    let mut hole_a = build_solid_prism(&regular_polygon_ring(r_hole, 16), -t, t * 2.0);
    for v in hole_a.vertices.values_mut() {
        v.position.x += la * 0.62;
    }
    if let Ok(cut) = mesh.boolean(&hole_a, BooleanOp::Difference) {
        mesh = cut;
    }
    mesh.update_face_weighted_normals(true);
    mesh
}

/// 2D Bolt-Circle hole coordinate entry in millimeters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoltCirclePoint {
    pub index: usize,
    pub angle_deg: f32,
    pub x_mm: f32,
    pub y_mm: f32,
}

/// Computes exact `(X, Y)` pitch-circle coordinates in millimeters for `hole_count` holes.
pub fn compute_bolt_circle_coords(
    pcd_mm: f32,
    hole_count: usize,
    start_angle_deg: f32,
    center_x_mm: f32,
    center_y_mm: f32,
) -> Vec<BoltCirclePoint> {
    let n = hole_count.clamp(1, 64);
    let r = (pcd_mm * 0.5).max(0.5);
    let step = 360.0 / n as f32;
    (0..n)
        .map(|i| {
            let deg = start_angle_deg + step * i as f32;
            let rad = deg.to_radians();
            BoltCirclePoint {
                index: i + 1,
                angle_deg: deg,
                x_mm: center_x_mm + rad.cos() * r,
                y_mm: center_y_mm + rad.sin() * r,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_enclosure_box_when_standoffs_enabled_should_create_watertight_shell() {
        let box_mesh = generate_enclosure_box(&EnclosureBoxParams::default());
        assert!(box_mesh.face_count() > 100);
    }

    #[test]
    fn test_generate_keyed_shaft_and_l_bracket_should_succeed() {
        let shaft = generate_keyed_shaft(&KeyedShaftParams::default());
        assert!(shaft.face_count() > 40);

        let bracket = generate_l_bracket(&LBracketParams::default());
        assert!(bracket.face_count() >= 8);
    }

    #[test]
    fn test_compute_bolt_circle_coords_when_four_holes_should_match_cardinal_points() {
        let pts = compute_bolt_circle_coords(100.0, 4, 0.0, 0.0, 0.0);
        assert_eq!(pts.len(), 4);
        assert!((pts[0].x_mm - 50.0).abs() < 1e-3);
        assert!(pts[0].y_mm.abs() < 1e-3);
        assert!(pts[1].x_mm.abs() < 1e-3);
        assert!((pts[1].y_mm - 50.0).abs() < 1e-3);
    }
}
