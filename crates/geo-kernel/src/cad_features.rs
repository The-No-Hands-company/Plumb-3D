//! Parametric CAD Solid Features, Patterns, Structural Profiles, Threads, Holes & BOM.
//!
//! Provides core mechanical engineering solid generators and array/mirror operations
//! for Plumb CAD.

use crate::cad_audit::config::MaterialDensity;
use crate::cad_audit::mass_props::compute_mass_properties;
use crate::loose_parts::merge_meshes;
use crate::mesh::{FaceKey, Mesh};
use core_math::{Mat3, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Generates a 1D or 2D linear array of `mesh` along `dir_x` and `dir_y`.
pub fn linear_pattern_mesh(
    mesh: &Mesh,
    dir_x: Vec3,
    spacing_x: f32,
    count_x: usize,
    dir_y: Vec3,
    spacing_y: f32,
    count_y: usize,
) -> Mesh {
    let cx = count_x.max(1).min(64);
    let cy = count_y.max(1).min(64);
    let dx = if dir_x.length_squared() > 1e-8 {
        dir_x.normalize()
    } else {
        Vec3::X
    };
    let dy = if dir_y.length_squared() > 1e-8 {
        dir_y.normalize()
    } else {
        Vec3::Y
    };

    let mut instances = Vec::with_capacity(cx * cy);
    for iy in 0..cy {
        for ix in 0..cx {
            let offset = dx * (spacing_x * ix as f32) + dy * (spacing_y * iy as f32);
            let mut inst = mesh.clone();
            if offset.length_squared() > 0.0 {
                for v in inst.vertices.values_mut() {
                    v.position += offset;
                }
            }
            instances.push(inst);
        }
    }
    let mut out = merge_meshes(&instances);
    out.update_face_weighted_normals(true);
    out
}

/// Generates a circular/polar array of `mesh` around `axis` passing through `origin`.
pub fn circular_pattern_mesh(
    mesh: &Mesh,
    origin: Vec3,
    axis: Vec3,
    count: usize,
    total_angle_deg: f32,
    rotate_instances: bool,
) -> Mesh {
    let n = count.max(1).min(128);
    let ax = if axis.length_squared() > 1e-8 {
        axis.normalize()
    } else {
        Vec3::Y
    };
    let full_circle = (total_angle_deg - 360.0).abs() < 1e-3;
    let step_rad = if n <= 1 {
        0.0
    } else if full_circle {
        total_angle_deg.to_radians() / n as f32
    } else {
        total_angle_deg.to_radians() / (n - 1) as f32
    };

    let mut instances = Vec::with_capacity(n);
    for i in 0..n {
        let angle = step_rad * i as f32;
        let rot = Quat::from_axis_angle(ax, angle);
        let mut inst = mesh.clone();
        if angle.abs() > 1e-6 {
            if rotate_instances {
                for v in inst.vertices.values_mut() {
                    v.position = origin + rot * (v.position - origin);
                }
            } else {
                let (bmin, bmax) = mesh.bounding_box();
                let center = (bmin + bmax) * 0.5;
                let new_center = origin + rot * (center - origin);
                let delta = new_center - center;
                for v in inst.vertices.values_mut() {
                    v.position += delta;
                }
            }
        }
        instances.push(inst);
    }
    let mut out = merge_meshes(&instances);
    out.update_face_weighted_normals(true);
    out
}

/// Mirrors `mesh` across the plane defined by `plane_point` and `plane_normal`,
/// reversing face winding so surface normals remain outward-pointing.
pub fn mirror_mesh_plane(mesh: &Mesh, plane_point: Vec3, plane_normal: Vec3) -> Mesh {
    let n = if plane_normal.length_squared() > 1e-8 {
        plane_normal.normalize()
    } else {
        Vec3::X
    };

    let mut mirrored = mesh.clone();
    for v in mirrored.vertices.values_mut() {
        let d = (v.position - plane_point).dot(n);
        v.position -= n * (2.0 * d);
    }

    let all_faces: Vec<FaceKey> = mirrored.faces.keys().collect();
    let _ = mirrored.flip_face_normals(&all_faces);
    mirrored.update_face_weighted_normals(true);
    mirrored
}

/// Cross-section profile for helical springs and screw threads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelixProfile {
    CircularCoil,
    MetricVThread,
    SquareThread,
}

/// Parameters for generating a 3D helical spring or screw thread solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelixParams {
    pub major_radius: f32,
    pub section_radius: f32,
    pub pitch: f32,
    pub turns: f32,
    pub segments_per_turn: usize,
    pub profile: HelixProfile,
    pub left_handed: bool,
}

impl Default for HelixParams {
    fn default() -> Self {
        Self {
            major_radius: 0.4,
            section_radius: 0.06,
            pitch: 0.22,
            turns: 5.0,
            segments_per_turn: 24,
            profile: HelixProfile::CircularCoil,
            left_handed: false,
        }
    }
}

/// Generates a watertight 3D helical coil spring or screw thread solid.
pub fn generate_helix_solid(params: &HelixParams) -> Mesh {
    let major_r = params.major_radius.max(0.02);
    let sec_r = params.section_radius.max(0.005);
    let pitch = params.pitch.max(sec_r * 2.1);
    let turns = params.turns.clamp(0.25, 40.0);
    let seg_per_turn = params.segments_per_turn.clamp(8, 64);
    let total_steps = ((turns * seg_per_turn as f32).round() as usize).max(4);
    let hand_sign = if params.left_handed { -1.0 } else { 1.0 };

    // Build 2D cross-section ring in (radial, axial) plane
    let ring_pts: Vec<(f32, f32)> = match params.profile {
        HelixProfile::CircularCoil => {
            let n = 12;
            (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32) / (n as f32);
                    (a.cos() * sec_r, a.sin() * sec_r)
                })
                .collect()
        }
        HelixProfile::MetricVThread => vec![
            (-sec_r * 0.6, -sec_r * 0.85),
            (sec_r * 0.9, -sec_r * 0.12),
            (sec_r * 0.9, sec_r * 0.12),
            (-sec_r * 0.6, sec_r * 0.85),
        ],
        HelixProfile::SquareThread => vec![
            (-sec_r, -sec_r * 0.75),
            (sec_r, -sec_r * 0.75),
            (sec_r, sec_r * 0.75),
            (-sec_r, sec_r * 0.75),
        ],
    };

    let ring_len = ring_pts.len();
    let mut mesh = Mesh::new();
    let mut rings = Vec::with_capacity(total_steps + 1);

    for step in 0..=total_steps {
        let t = step as f32 / seg_per_turn as f32;
        let theta = hand_sign * t * std::f32::consts::TAU;
        let y = t * pitch;
        let radial = Vec3::new(theta.cos(), 0.0, theta.sin());
        let center = radial * major_r + Vec3::new(0.0, y, 0.0);

        let mut ring_vks = Vec::with_capacity(ring_len);
        for &(dr, dy) in &ring_pts {
            let pos = center + radial * dr + Vec3::new(0.0, dy, 0.0);
            ring_vks.push(mesh.add_vertex(pos));
        }
        rings.push(ring_vks);
    }

    // Stitch quad tube segments
    for s in 0..total_steps {
        let r0 = &rings[s];
        let r1 = &rings[s + 1];
        for i in 0..ring_len {
            let next = (i + 1) % ring_len;
            if params.left_handed {
                let _ = mesh.add_face(&[r0[i], r0[next], r1[next], r1[i]]);
            } else {
                let _ = mesh.add_face(&[r0[i], r1[i], r1[next], r0[next]]);
            }
        }
    }

    // End caps
    if let Some(first) = rings.first() {
        let mut rev = first.clone();
        if !params.left_handed {
            rev.reverse();
        }
        let _ = mesh.add_face(&rev);
    }
    if let Some(last) = rings.last() {
        let mut cap = last.clone();
        if params.left_handed {
            cap.reverse();
        }
        let _ = mesh.add_face(&cap);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

/// Standard structural steel / aluminum weldment cross-section profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructuralProfile {
    CircularPipe,
    SquareTube,
    RectTube,
    IBeam,
    LBeamAngle,
    CChannel,
}

/// Parameters for generating a structural beam or hollow pipe/tube solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralBeamParams {
    pub profile: StructuralProfile,
    pub width: f32,
    pub height: f32,
    pub wall_thickness: f32,
    pub length: f32,
}

impl Default for StructuralBeamParams {
    fn default() -> Self {
        Self {
            profile: StructuralProfile::IBeam,
            width: 0.24,
            height: 0.36,
            wall_thickness: 0.03,
            length: 2.0,
        }
    }
}

/// Generates a watertight extruded structural beam or hollow pipe/tube along the +Y axis.
pub fn generate_structural_beam(params: &StructuralBeamParams) -> Mesh {
    let w = params.width.max(0.02);
    let h = params.height.max(0.02);
    let t = params.wall_thickness.clamp(0.002, (w.min(h)) * 0.42);
    let len = params.length.max(0.02);
    let half_l = len * 0.5;

    match params.profile {
        StructuralProfile::CircularPipe => {
            let r_out = w * 0.5;
            let r_in = (r_out - t).max(0.002);
            build_hollow_tube_rings(
                &(0..24)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / 24.0;
                        (a.cos() * r_out, a.sin() * r_out)
                    })
                    .collect::<Vec<_>>(),
                &(0..24)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / 24.0;
                        (a.cos() * r_in, a.sin() * r_in)
                    })
                    .collect::<Vec<_>>(),
                half_l,
            )
        }
        StructuralProfile::SquareTube | StructuralProfile::RectTube => {
            let hw = w * 0.5;
            let hh = if params.profile == StructuralProfile::SquareTube {
                hw
            } else {
                h * 0.5
            };
            let ihw = (hw - t).max(0.002);
            let ihh = (hh - t).max(0.002);
            let outer = vec![(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let inner = vec![(-ihw, -ihh), (ihw, -ihh), (ihw, ihh), (-ihw, ihh)];
            build_hollow_tube_rings(&outer, &inner, half_l)
        }
        StructuralProfile::IBeam => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let hwt = t * 0.5;
            let poly = vec![
                (-hw, -hh),
                (hw, -hh),
                (hw, -hh + t),
                (hwt, -hh + t),
                (hwt, hh - t),
                (hw, hh - t),
                (hw, hh),
                (-hw, hh),
                (-hw, hh - t),
                (-hwt, hh - t),
                (-hwt, -hh + t),
                (-hw, -hh + t),
            ];
            extrude_polygon_y(&poly, half_l)
        }
        StructuralProfile::LBeamAngle => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let poly = vec![
                (-hw, -hh),
                (hw, -hh),
                (hw, -hh + t),
                (-hw + t, -hh + t),
                (-hw + t, hh),
                (-hw, hh),
            ];
            extrude_polygon_y(&poly, half_l)
        }
        StructuralProfile::CChannel => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let poly = vec![
                (-hw, -hh),
                (hw, -hh),
                (hw, -hh + t),
                (-hw + t, -hh + t),
                (-hw + t, hh - t),
                (hw, hh - t),
                (hw, hh),
                (-hw, hh),
            ];
            extrude_polygon_y(&poly, half_l)
        }
    }
}

fn extrude_polygon_y(poly_xz: &[(f32, f32)], half_len: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let n = poly_xz.len();
    if n < 3 {
        return mesh;
    }
    let bot: Vec<_> = poly_xz
        .iter()
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, -half_len, z)))
        .collect();
    let top: Vec<_> = poly_xz
        .iter()
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, half_len, z)))
        .collect();

    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[bot[i], bot[j], top[j], top[i]]);
    }
    let mut bot_cap = bot;
    bot_cap.reverse();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top);
    mesh.update_face_weighted_normals(true);
    mesh
}

fn build_hollow_tube_rings(
    outer: &[(f32, f32)],
    inner: &[(f32, f32)],
    half_len: f32,
) -> Mesh {
    let mut mesh = Mesh::new();
    let n = outer.len().min(inner.len());
    if n < 3 {
        return mesh;
    }

    let ob: Vec<_> = outer
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, -half_len, z)))
        .collect();
    let ot: Vec<_> = outer
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, half_len, z)))
        .collect();
    let ib: Vec<_> = inner
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, -half_len, z)))
        .collect();
    let it: Vec<_> = inner
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, half_len, z)))
        .collect();

    for i in 0..n {
        let j = (i + 1) % n;
        // Outer wall
        let _ = mesh.add_face(&[ob[i], ob[j], ot[j], ot[i]]);
        // Inner bore wall (reversed winding)
        let _ = mesh.add_face(&[ib[i], it[i], it[j], ib[j]]);
        // Top annulus
        let _ = mesh.add_face(&[ot[i], ot[j], it[j], it[i]]);
        // Bottom annulus
        let _ = mesh.add_face(&[ob[i], ib[i], ib[j], ob[j]]);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

/// ISO Metric fastener hole preset sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsoMetricHolePreset {
    M3,
    M4,
    M5,
    M6,
    M8,
    M10,
    M12,
}

impl IsoMetricHolePreset {
    pub fn label(&self) -> &'static str {
        match self {
            Self::M3 => "M3 (Ø3.4 / CB Ø6.0)",
            Self::M4 => "M4 (Ø4.5 / CB Ø8.0)",
            Self::M5 => "M5 (Ø5.5 / CB Ø9.5)",
            Self::M6 => "M6 (Ø6.6 / CB Ø11.0)",
            Self::M8 => "M8 (Ø9.0 / CB Ø14.5)",
            Self::M10 => "M10 (Ø11.0 / CB Ø17.5)",
            Self::M12 => "M12 (Ø13.5 / CB Ø20.0)",
        }
    }

    /// Returns `(clearance_dia_mm, head_dia_mm, head_depth_mm)` in millimeters.
    pub fn dimensions_mm(&self) -> (f32, f32, f32) {
        match self {
            Self::M3 => (3.4, 6.0, 3.2),
            Self::M4 => (4.5, 8.0, 4.2),
            Self::M5 => (5.5, 9.5, 5.2),
            Self::M6 => (6.6, 11.0, 6.2),
            Self::M8 => (9.0, 14.5, 8.2),
            Self::M10 => (11.0, 17.5, 10.2),
            Self::M12 => (13.5, 20.0, 12.2),
        }
    }
}

/// Hole geometry style for Hole Wizard cutter generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoleType {
    Simple,
    Counterbore,
    Countersink,
}

/// Parameters for generating a Hole Wizard boolean cutter solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoleWizardParams {
    pub hole_type: HoleType,
    pub shank_diameter: f32,
    pub head_diameter: f32,
    pub head_depth: f32,
    pub total_depth: f32,
    pub segments: usize,
}

impl HoleWizardParams {
    /// Creates parameters in scene meters from an ISO metric preset (scaled for visibility).
    pub fn from_iso_preset(preset: IsoMetricHolePreset, hole_type: HoleType, unit_scale_m: f32) -> Self {
        let (d, hd, hdepth) = preset.dimensions_mm();
        Self {
            hole_type,
            shank_diameter: (d * 0.001 * unit_scale_m).max(0.01),
            head_diameter: (hd * 0.001 * unit_scale_m).max(0.02),
            head_depth: (hdepth * 0.001 * unit_scale_m).max(0.01),
            total_depth: (d * 0.004 * unit_scale_m).max(0.2),
            segments: 24,
        }
    }
}

/// Generates a watertight 3D fastener hole cutter solid aligned along the Y axis
/// (head at +Y, shank extending toward -Y), ready for Boolean Subtract.
pub fn generate_hole_cutter(params: &HoleWizardParams) -> Mesh {
    let segs = params.segments.clamp(8, 64);
    let r_shank = (params.shank_diameter * 0.5).max(0.002);
    let r_head = (params.head_diameter * 0.5).max(r_shank + 0.001);
    let total_d = params.total_depth.max(0.01);
    let head_d = params.head_depth.clamp(0.002, total_d * 0.8);

    // Profile rings from top (+Y) to bottom (-Y): (y, radius)
    let profile_rings: Vec<(f32, f32)> = match params.hole_type {
        HoleType::Simple => vec![(total_d * 0.5, r_shank), (-total_d * 0.5, r_shank)],
        HoleType::Counterbore => vec![
            (total_d * 0.5, r_head),
            (total_d * 0.5 - head_d, r_head),
            (total_d * 0.5 - head_d, r_shank),
            (-total_d * 0.5, r_shank),
        ],
        HoleType::Countersink => vec![
            (total_d * 0.5, r_head),
            (total_d * 0.5 - head_d, r_shank),
            (-total_d * 0.5, r_shank),
        ],
    };

    let mut mesh = Mesh::new();
    let mut rings = Vec::with_capacity(profile_rings.len());
    for &(y, r) in &profile_rings {
        let mut ring = Vec::with_capacity(segs);
        for i in 0..segs {
            let a = std::f32::consts::TAU * (i as f32) / (segs as f32);
            ring.push(mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r)));
        }
        rings.push(ring);
    }

    for w in rings.windows(2) {
        let top = &w[0];
        let bot = &w[1];
        for i in 0..segs {
            let j = (i + 1) % segs;
            let _ = mesh.add_face(&[top[i], top[j], bot[j], bot[i]]);
        }
    }

    if let Some(first) = rings.first() {
        let mut top_cap = first.clone();
        top_cap.reverse();
        let _ = mesh.add_face(&top_cap);
    }
    if let Some(last) = rings.last() {
        let _ = mesh.add_face(last);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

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
            safe_name,
            e.quantity,
            e.bbox_mm[0],
            e.bbox_mm[1],
            e.bbox_mm[2],
            e.volume_cm3,
            e.surface_area_cm2,
            e.unit_mass_g,
            e.total_mass_g
        );
    }
    out
}

/// Computes a 3x3 orthonormal frame matrix (unused helper reserved for future path sweeps).
#[allow(dead_code)]
fn _frame_from_tangent(t: Vec3) -> Mat3 {
    let fwd = if t.length_squared() > 1e-8 {
        t.normalize()
    } else {
        Vec3::Y
    };
    let ref_v = if fwd.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let right = fwd.cross(ref_v).normalize();
    let up = right.cross(fwd);
    Mat3::from_cols(right, fwd, up)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_linear_and_circular_patterns() {
        let cube = Primitives::create_cube(0.5);
        let lin = linear_pattern_mesh(&cube, Vec3::X, 1.0, 3, Vec3::Z, 1.0, 2);
        assert_eq!(lin.face_count(), cube.face_count() * 6);

        let circ = circular_pattern_mesh(&cube, Vec3::ZERO, Vec3::Y, 6, 360.0, true);
        assert_eq!(circ.face_count(), cube.face_count() * 6);
    }

    #[test]
    fn test_mirror_mesh_plane() {
        let cube = Primitives::create_cube(1.0);
        let mirrored = mirror_mesh_plane(&cube, Vec3::new(2.0, 0.0, 0.0), Vec3::X);
        assert_eq!(mirrored.face_count(), cube.face_count());
        let (bmin, bmax) = mirrored.bounding_box();
        assert!(bmin.x >= 3.49 && bmax.x <= 4.51);
    }

    #[test]
    fn test_helix_structural_and_hole_generators() {
        let helix = generate_helix_solid(&HelixParams::default());
        assert!(helix.face_count() > 50);

        for profile in [
            StructuralProfile::CircularPipe,
            StructuralProfile::SquareTube,
            StructuralProfile::RectTube,
            StructuralProfile::IBeam,
            StructuralProfile::LBeamAngle,
            StructuralProfile::CChannel,
        ] {
            let beam = generate_structural_beam(&StructuralBeamParams {
                profile,
                ..Default::default()
            });
            assert!(beam.face_count() >= 8);
        }

        for htype in [HoleType::Simple, HoleType::Counterbore, HoleType::Countersink] {
            let cutter = generate_hole_cutter(&HoleWizardParams::from_iso_preset(
                IsoMetricHolePreset::M6,
                htype,
                100.0,
            ));
            assert!(cutter.face_count() > 20);
        }
    }

    #[test]
    fn test_bom_generation_and_csv() {
        let bolt = Primitives::create_cylinder(0.05, 0.2, 12);
        let plate = Primitives::create_cube(1.0);
        let parts = vec![("M10_Bolt", &bolt), ("M10_Bolt", &bolt), ("Base_Plate", &plate)];
        let bom = generate_bom_entries(parts.into_iter(), MaterialDensity::StructuralSteel);
        assert_eq!(bom.len(), 2);
        assert_eq!(bom[1].part_name, "M10_Bolt");
        assert_eq!(bom[1].quantity, 2);
        let csv = format_bom_csv(&bom);
        assert!(csv.contains("\"M10_Bolt\",2,"));
        assert!(csv.contains("\"Base_Plate\",1,"));
    }
}
