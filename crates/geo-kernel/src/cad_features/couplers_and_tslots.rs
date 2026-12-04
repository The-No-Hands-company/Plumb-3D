//! Enclosure Lids, Rigid Shaft Couplers, Aluminum T-Slot Extrusion Rails & Printability Overhang Analysis.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use serde::{Deserialize, Serialize};

/// Parameters for generating a lipped companion lid for `EnclosureBoxParams`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnclosureLidParams {
    pub width: f32,
    pub depth: f32,
    pub lid_thickness: f32,
    pub wall_thickness: f32,
    pub lip_height: f32,
    pub clearance: f32,
}

impl Default for EnclosureLidParams {
    fn default() -> Self {
        Self {
            width: 2.0,
            depth: 1.4,
            lid_thickness: 0.10,
            wall_thickness: 0.10,
            lip_height: 0.12,
            clearance: 0.015,
        }
    }
}

/// Generates a watertight lipped enclosure lid with an interlocking inner alignment rim.
pub fn generate_enclosure_lid(params: &EnclosureLidParams) -> Mesh {
    let w = params.width.max(0.2);
    let d = params.depth.max(0.2);
    let t = params.lid_thickness.max(0.02);
    let wall = params.wall_thickness.clamp(0.02, w.min(d) * 0.35);
    let lip_h = params.lip_height.max(0.02);
    let clr = params.clearance.clamp(0.0, 0.08);

    let hw = w * 0.5;
    let hd = d * 0.5;
    let cap = build_solid_prism(&[(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)], 0.0, t);

    let lip_outer_hw = (hw - wall - clr).max(0.04);
    let lip_outer_hd = (hd - wall - clr).max(0.04);
    let lip_inner_hw = (lip_outer_hw - wall * 0.8).max(0.02);
    let lip_inner_hd = (lip_outer_hd - wall * 0.8).max(0.02);
    let mut lip = build_hollow_tube_rings(
        &[(-lip_outer_hw, -lip_outer_hd), (lip_outer_hw, -lip_outer_hd), (lip_outer_hw, lip_outer_hd), (-lip_outer_hw, lip_outer_hd)],
        &[(-lip_inner_hw, -lip_inner_hd), (lip_inner_hw, -lip_inner_hd), (lip_inner_hw, lip_inner_hd), (-lip_inner_hw, lip_inner_hd)],
        lip_h * 0.5,
    );
    for v in lip.vertices.values_mut() {
        v.position.y -= lip_h * 0.5;
    }

    let mut out = merge_meshes(&[cap, lip]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a rigid stepped shaft coupler sleeve.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShaftCouplerParams {
    pub outer_radius: f32,
    pub bore_a_radius: f32,
    pub bore_b_radius: f32,
    pub length: f32,
}

impl Default for ShaftCouplerParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.35,
            bore_a_radius: 0.14,
            bore_b_radius: 0.18,
            length: 0.90,
        }
    }
}

/// Generates a watertight rigid shaft coupler joining two shaft bore diameters.
pub fn generate_shaft_coupler(params: &ShaftCouplerParams) -> Mesh {
    let r_out = params.outer_radius.max(0.06);
    let r_a = params.bore_a_radius.clamp(0.01, r_out * 0.8);
    let r_b = params.bore_b_radius.clamp(0.01, r_out * 0.8);
    let half_l = (params.length * 0.5).max(0.05);
    let segs = 28usize;

    let mut half_a = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_a, segs),
        half_l * 0.5,
    );
    for v in half_a.vertices.values_mut() {
        v.position.y -= half_l * 0.5;
    }

    let mut half_b = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_b, segs),
        half_l * 0.5,
    );
    for v in half_b.vertices.values_mut() {
        v.position.y += half_l * 0.5;
    }

    let mut out = merge_meshes(&[half_a, half_b]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a 2020/4040-style Aluminum T-Slot extrusion rail.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TSlotRailParams {
    pub profile_size: f32,
    pub length: f32,
    pub slot_width: f32,
    pub slot_depth: f32,
    pub center_bore_radius: f32,
}

impl Default for TSlotRailParams {
    fn default() -> Self {
        Self {
            profile_size: 0.50,
            length: 3.0,
            slot_width: 0.14,
            slot_depth: 0.12,
            center_bore_radius: 0.08,
        }
    }
}

/// Generates a watertight 4-sided Aluminum T-Slot extrusion rail along the Y axis.
pub fn generate_tslot_rail(params: &TSlotRailParams) -> Mesh {
    let s = params.profile_size.max(0.1);
    let hs = s * 0.5;
    let sw = (params.slot_width * 0.5).clamp(0.01, hs * 0.55);
    let sd = params.slot_depth.clamp(0.01, hs * 0.6);
    let r_bore = params.center_bore_radius.clamp(0.01, (hs - sd) * 0.75);
    let half_l = (params.length * 0.5).max(0.05);

    // 4-sided slotted outer contour (24 points, 6 per side)
    let outer = vec![
        (-hs, -hs), (-sw, -hs), (-sw, -hs + sd), (sw, -hs + sd), (sw, -hs), (hs, -hs),
        (hs, -sw), (hs - sd, -sw), (hs - sd, sw), (hs, sw), (hs, hs),
        (sw, hs), (sw, hs - sd), (-sw, hs - sd), (-sw, hs), (-hs, hs),
        (-hs, sw), (-hs + sd, sw), (-hs + sd, -sw), (-hs, -sw),
    ];
    let inner = regular_polygon_ring(r_bore, outer.len());
    build_hollow_tube_rings(&outer, &inner, half_l)
}

/// 3D-Printing DFM overhang analysis summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverhangReport {
    pub total_faces: usize,
    pub overhang_faces: usize,
    pub overhang_pct: f32,
    pub max_overhang_angle_deg: f32,
}

/// Analyzes `mesh` face normals against `-Y` build-plate gravity for overhangs exceeding `threshold_deg`.
pub fn analyze_overhang_faces(mesh: &Mesh, threshold_deg: f32) -> OverhangReport {
    if mesh.faces.is_empty() {
        return OverhangReport {
            total_faces: 0,
            overhang_faces: 0,
            overhang_pct: 0.0,
            max_overhang_angle_deg: 0.0,
        };
    }
    let thresh = threshold_deg.clamp(5.0, 85.0);
    let mut overhang_faces = 0usize;
    let mut max_angle = 0.0f32;

    for face in mesh.faces.values() {
        if !face.normal.is_finite() || face.normal.length_squared() < 1e-10 {
            continue;
        }
        let n = face.normal.normalize();
        // Downward component: -n.y > 0 means face points toward the bed
        if n.y < -1e-4 {
            let angle_from_vertical = (-n.y).clamp(0.0, 1.0).acos().to_degrees();
            let overhang_from_vertical = 90.0 - angle_from_vertical;
            if overhang_from_vertical >= thresh {
                overhang_faces += 1;
            }
            if overhang_from_vertical > max_angle {
                max_angle = overhang_from_vertical;
            }
        }
    }

    let total = mesh.faces.len();
    OverhangReport {
        total_faces: total,
        overhang_faces,
        overhang_pct: (overhang_faces as f32 / total as f32) * 100.0,
        max_overhang_angle_deg: max_angle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_generate_lid_coupler_and_tslot_should_produce_valid_solids() {
        assert!(generate_enclosure_lid(&EnclosureLidParams::default()).face_count() > 20);
        assert!(generate_shaft_coupler(&ShaftCouplerParams::default()).face_count() > 100);
        assert!(generate_tslot_rail(&TSlotRailParams::default()).face_count() >= 80);
    }

    #[test]
    fn test_analyze_overhang_faces_when_cube_should_report_bottom_face() {
        let cube = Primitives::create_cube(2.0);
        let report = analyze_overhang_faces(&cube, 45.0);
        assert_eq!(report.total_faces, 6);
        assert_eq!(report.overhang_faces, 1);
        assert!((report.max_overhang_angle_deg - 90.0).abs() < 1.0);
    }
}
