//! Engineering Calculators & Data Export: BOM/CSV, ISO 286 Fits, Sheet Bend, Milling Feeds & 2D Section DXF.

use crate::cad_audit::config::MaterialDensity;
use crate::cad_audit::mass_props::compute_mass_properties;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Aggregated Bill of Materials (BOM) row for an assembly or part list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomEntry {
    pub part_name: String,
    pub quantity: usize,
    pub bbox_mm: [f32; 3],
    pub volume_cm3: f32,
    pub surface_area_cm2: f32,
    pub unit_mass_g: f32,
    pub total_mass_g: f32,
}

/// Computes an aggregated Bill of Materials (BOM) grouped by `part_name`.
pub fn generate_bom_entries<'a>(
    parts: impl Iterator<Item = (&'a str, &'a Mesh)>,
    material: MaterialDensity,
) -> Vec<BomEntry> {
    let mut grouped: BTreeMap<String, BomEntry> = BTreeMap::new();
    for (name, mesh) in parts {
        let props = compute_mass_properties(mesh, material);
        let size_m = (props.aabb_max - props.aabb_min).max(Vec3::ZERO);
        let bbox_mm = [
            if size_m.x.is_finite() { size_m.x * 1000.0 } else { 0.0 },
            if size_m.y.is_finite() { size_m.y * 1000.0 } else { 0.0 },
            if size_m.z.is_finite() { size_m.z * 1000.0 } else { 0.0 },
        ];
        let vol_cm3 = props.volume_m3.abs() * 1_000_000.0;
        let area_cm2 = props.surface_area_m2.abs() * 10_000.0;
        let unit_mass_g = props.mass_kg.abs() * 1000.0;

        let entry = grouped.entry(name.to_string()).or_insert_with(|| BomEntry {
            part_name: name.to_string(),
            quantity: 0,
            bbox_mm,
            volume_cm3: vol_cm3,
            surface_area_cm2: area_cm2,
            unit_mass_g,
            total_mass_g: 0.0,
        });
        entry.quantity += 1;
        entry.total_mass_g += unit_mass_g;
    }
    grouped.into_values().collect()
}

/// Formats BOM entries as a standard RFC-4180 CSV spreadsheet string.
pub fn format_bom_csv(entries: &[BomEntry]) -> String {
    let mut out = String::with_capacity(entries.len() * 96 + 96);
    out.push_str("Part Name,Qty,Length (mm),Width (mm),Height (mm),Volume (cm3),Area (cm2),Unit Mass (g),Total Mass (g)\n");
    for e in entries {
        let safe_name = e.part_name.replace('"', "\"\"");
        let _ = writeln!(
            out,
            "\"{}\",{},{:.2},{:.2},{:.2},{:.3},{:.3},{:.2},{:.2}",
            safe_name, e.quantity, e.bbox_mm[0], e.bbox_mm[1], e.bbox_mm[2],
            e.volume_cm3, e.surface_area_cm2, e.unit_mass_g, e.total_mass_g
        );
    }
    out
}

/// Standard ISO 286 hole-basis shaft/bore engineering fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsoFitClass {
    H11c11,
    H8f7,
    H7g6,
    H7h6,
    H7k6,
    H7n6,
    H7p6,
}

impl IsoFitClass {
    pub const ALL: [Self; 7] = [
        Self::H11c11, Self::H8f7, Self::H7g6, Self::H7h6,
        Self::H7k6, Self::H7n6, Self::H7p6,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::H11c11 => "H11/c11 (Loose Running)",
            Self::H8f7 => "H8/f7 (Close Running)",
            Self::H7g6 => "H7/g6 (Sliding / Precision)",
            Self::H7h6 => "H7/h6 (Locational Clearance)",
            Self::H7k6 => "H7/k6 (Transition / Keyed)",
            Self::H7n6 => "H7/n6 (Tight Transition)",
            Self::H7p6 => "H7/p6 (Press / Interference)",
        }
    }
}

/// Resulting mechanical fit category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FitCategory {
    Clearance,
    Transition,
    Interference,
}

/// Computed ISO 286 limits and fits breakdown in micrometers (µm) and millimeters (mm).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsoFitResult {
    pub nominal_mm: f32,
    pub hole_upper_um: f32,
    pub hole_lower_um: f32,
    pub shaft_upper_um: f32,
    pub shaft_lower_um: f32,
    pub min_clearance_um: f32,
    pub max_clearance_um: f32,
    pub category: FitCategory,
}

/// Computes ISO 286 tolerance limits and min/max clearance for `nominal_mm` (1..=500 mm).
pub fn compute_iso_fit(nominal_mm: f32, fit: IsoFitClass) -> IsoFitResult {
    let d = nominal_mm.clamp(1.0, 500.0);
    let i_um = 0.45 * d.cbrt() + 0.001 * d;
    let it6 = 10.0 * i_um;
    let it7 = 16.0 * i_um;
    let it8 = 25.0 * i_um;
    let it11 = 100.0 * i_um;

    let (hole_upper_um, hole_lower_um, shaft_upper_um, shaft_lower_um) = match fit {
        IsoFitClass::H11c11 => { let es = -(52.0 + 0.8 * d); (it11, 0.0, es, es - it11) }
        IsoFitClass::H8f7 => { let es = -5.5 * d.powf(0.41); (it8, 0.0, es, es - it7) }
        IsoFitClass::H7g6 => { let es = -2.5 * d.powf(0.34); (it7, 0.0, es, es - it6) }
        IsoFitClass::H7h6 => (it7, 0.0, 0.0, -it6),
        IsoFitClass::H7k6 => { let ei = 0.6 * d.cbrt(); (it7, 0.0, ei + it6, ei) }
        IsoFitClass::H7n6 => { let ei = 5.0 * d.powf(0.34); (it7, 0.0, ei + it6, ei) }
        IsoFitClass::H7p6 => { let ei = 8.5 * d.powf(0.34); (it7, 0.0, ei + it6, ei) }
    };

    let min_clearance_um = hole_lower_um - shaft_upper_um;
    let max_clearance_um = hole_upper_um - shaft_lower_um;
    let category = if min_clearance_um >= 0.0 {
        FitCategory::Clearance
    } else if max_clearance_um <= 0.0 {
        FitCategory::Interference
    } else {
        FitCategory::Transition
    };

    IsoFitResult {
        nominal_mm: d,
        hole_upper_um,
        hole_lower_um,
        shaft_upper_um,
        shaft_lower_um,
        min_clearance_um,
        max_clearance_um,
        category,
    }
}

/// Parameters for Sheet Metal Bend Allowance, Bend Deduction, and Flat Pattern calculation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetMetalBendParams {
    pub thickness_mm: f32,
    pub inside_radius_mm: f32,
    pub bend_angle_deg: f32,
    pub k_factor: f32,
    pub flange_a_mm: f32,
    pub flange_b_mm: f32,
}

impl Default for SheetMetalBendParams {
    fn default() -> Self {
        Self {
            thickness_mm: 2.0,
            inside_radius_mm: 2.0,
            bend_angle_deg: 90.0,
            k_factor: 0.44,
            flange_a_mm: 40.0,
            flange_b_mm: 30.0,
        }
    }
}

/// Computed sheet metal bend engineering values in millimeters (mm).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetMetalBendResult {
    pub bend_allowance_mm: f32,
    pub outside_setback_mm: f32,
    pub bend_deduction_mm: f32,
    pub flat_pattern_length_mm: f32,
}

/// Computes Sheet Metal Bend Allowance (BA), Outside Setback (OSSB), Bend Deduction (BD), and Flat Pattern Length.
pub fn compute_sheet_metal_bend(params: &SheetMetalBendParams) -> SheetMetalBendResult {
    let t = params.thickness_mm.max(0.1);
    let r = params.inside_radius_mm.max(0.05);
    let angle_rad = params.bend_angle_deg.clamp(1.0, 179.0).to_radians();
    let k = params.k_factor.clamp(0.1, 0.9);

    let ba = angle_rad * (r + k * t);
    let ossb = (angle_rad * 0.5).tan() * (r + t);
    let bd = 2.0 * ossb - ba;
    let flat = (params.flange_a_mm.max(0.0) + params.flange_b_mm.max(0.0) - bd).max(0.0);

    SheetMetalBendResult {
        bend_allowance_mm: ba,
        outside_setback_mm: ossb,
        bend_deduction_mm: bd,
        flat_pattern_length_mm: flat,
    }
}

/// CNC milling feeds & speeds input parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MillingCutParams {
    pub tool_diameter_mm: f32,
    pub flutes: usize,
    pub surface_speed_m_min: f32,
    pub chip_load_mm_tooth: f32,
    pub axial_depth_mm: f32,
    pub radial_width_mm: f32,
}

impl Default for MillingCutParams {
    fn default() -> Self {
        Self {
            tool_diameter_mm: 8.0,
            flutes: 3,
            surface_speed_m_min: 180.0,
            chip_load_mm_tooth: 0.05,
            axial_depth_mm: 2.0,
            radial_width_mm: 4.0,
        }
    }
}

/// Computed CNC milling spindle RPM, feed rate, and Material Removal Rate (MRR).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MillingCutResult {
    pub spindle_rpm: f32,
    pub feed_rate_mm_min: f32,
    pub mrr_cm3_min: f32,
}

/// Computes CNC milling spindle RPM, feed rate (mm/min), and MRR (cm³/min).
pub fn compute_milling_feeds_speeds(params: &MillingCutParams) -> MillingCutResult {
    let d = params.tool_diameter_mm.max(0.2);
    let flutes = params.flutes.max(1) as f32;
    let vc = params.surface_speed_m_min.max(5.0);
    let fz = params.chip_load_mm_tooth.max(0.002);

    let rpm = (vc * 1000.0) / (std::f32::consts::PI * d);
    let feed = rpm * flutes * fz;
    let mrr = (params.axial_depth_mm.max(0.05) * params.radial_width_mm.max(0.05) * feed) / 1000.0;

    MillingCutResult {
        spindle_rpm: rpm,
        feed_rate_mm_min: feed,
        mrr_cm3_min: mrr,
    }
}

/// Extracts 2D `(u, v)` cross-section line segments where `mesh` intersects the plane `(origin, normal)`.
pub fn extract_plane_section_segments(
    mesh: &Mesh,
    origin: Vec3,
    normal: Vec3,
) -> Vec<([f32; 2], [f32; 2])> {
    let n = if normal.length_squared() > 1e-8 {
        normal.normalize()
    } else {
        Vec3::Y
    };
    let ref_v = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u_axis = ref_v.cross(n).normalize();
    let v_axis = n.cross(u_axis).normalize();

    let mut segments = Vec::new();
    for fk in mesh.faces.keys() {
        let vks = mesh.face_vertices(fk);
        if vks.len() < 3 {
            continue;
        }
        let p0 = mesh.vertices[vks[0]].position;
        for i in 1..(vks.len() - 1) {
            let tri = [p0, mesh.vertices[vks[i]].position, mesh.vertices[vks[i + 1]].position];
            let d = [
                (tri[0] - origin).dot(n),
                (tri[1] - origin).dot(n),
                (tri[2] - origin).dot(n),
            ];
            let mut hits = Vec::with_capacity(2);
            for e in 0..3 {
                let a = e;
                let b = (e + 1) % 3;
                if (d[a] >= 0.0 && d[b] < 0.0) || (d[a] < 0.0 && d[b] >= 0.0) {
                    let denom = d[a] - d[b];
                    if denom.abs() > 1e-9 {
                        let t = d[a] / denom;
                        let p = tri[a] + (tri[b] - tri[a]) * t;
                        let rel = p - origin;
                        hits.push([rel.dot(u_axis), rel.dot(v_axis)]);
                    }
                }
            }
            if hits.len() == 2 {
                let dx = hits[1][0] - hits[0][0];
                let dy = hits[1][1] - hits[0][1];
                if dx * dx + dy * dy > 1e-10 {
                    segments.push((hits[0], hits[1]));
                }
            }
        }
    }
    segments
}

/// Formats 2D section segments as an AutoCAD R12/R2000 ASCII DXF string (scaled to millimeters).
pub fn export_section_dxf(segments: &[([f32; 2], [f32; 2])], scale_to_mm: f32) -> String {
    let mut out = String::with_capacity(segments.len() * 96 + 128);
    out.push_str("0\nSECTION\n2\nENTITIES\n");
    for &(a, b) in segments {
        let _ = write!(
            out,
            "0\nLINE\n8\nSECTION\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n11\n{:.4}\n21\n{:.4}\n31\n0.0\n",
            a[0] * scale_to_mm, a[1] * scale_to_mm, b[0] * scale_to_mm, b[1] * scale_to_mm,
        );
    }
    out.push_str("0\nENDSEC\n0\nEOF\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_bom_fits_bend_feeds_and_dxf() {
        let bolt = Primitives::create_cylinder(0.05, 0.2, 12);
        let bom = generate_bom_entries([("M10", &bolt), ("M10", &bolt)].into_iter(), MaterialDensity::StructuralSteel);
        assert_eq!(bom[0].quantity, 2);
        assert!(format_bom_csv(&bom).contains("\"M10\",2,"));

        assert_eq!(compute_iso_fit(25.0, IsoFitClass::H7g6).category, FitCategory::Clearance);
        assert_eq!(compute_iso_fit(25.0, IsoFitClass::H7p6).category, FitCategory::Interference);

        let bend = compute_sheet_metal_bend(&SheetMetalBendParams::default());
        assert!(bend.flat_pattern_length_mm > 65.0);

        let cut = compute_milling_feeds_speeds(&MillingCutParams::default());
        assert!(cut.spindle_rpm > 7000.0);

        let cube = Primitives::create_cube(2.0);
        let segs = extract_plane_section_segments(&cube, Vec3::ZERO, Vec3::Y);
        assert!(export_section_dxf(&segs, 1000.0).contains("LINE"));
    }
}
