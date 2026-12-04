//! Parametric CAD Solid Features, Patterns, Structural Profiles, Threads, Holes & BOM.
//!
//! Provides core mechanical engineering solid generators and array/mirror operations
//! for Plumb CAD.

use crate::cad_audit::config::MaterialDensity;
use crate::cad_audit::mass_props::compute_mass_properties;
use crate::loose_parts::merge_meshes;
use crate::mesh::{EdgeKey, FaceKey, Mesh, MeshError};
use crate::sketch::Sketch;
use core_math::{Quat, Vec3};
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

/// Automatically detects sharp CAD edges (dihedral angle >= `min_dihedral_deg`)
/// and applies a mitered chamfer (`segments = 1`) or rounded fillet (`segments >= 2`).
pub fn chamfer_or_fillet_sharp_edges(
    mesh: &Mesh,
    min_dihedral_deg: f32,
    width: f32,
    segments: usize,
) -> Result<Mesh, MeshError> {
    let cos_thresh = min_dihedral_deg.clamp(5.0, 175.0).to_radians().cos();
    let mut sharp_edges: Vec<EdgeKey> = Vec::new();
    for ek in mesh.edges.keys() {
        let faces = mesh.edge_faces(ek);
        if faces.len() == 2 {
            let n0 = mesh.faces[faces[0]].normal;
            let n1 = mesh.faces[faces[1]].normal;
            if n0.is_finite() && n1.is_finite() && n0.dot(n1) <= cos_thresh {
                sharp_edges.push(ek);
            }
        }
    }
    let mut out = mesh.clone();
    if !sharp_edges.is_empty() && width > 1e-5 {
        out.bevel_edges_miter(&sharp_edges, width, segments.max(1))?;
        out.update_face_weighted_normals(true);
    }
    Ok(out)
}

/// Parameters for generating a triangular or tip-chamfered structural gusset rib.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GussetRibParams {
    pub length: f32,
    pub height: f32,
    pub thickness: f32,
    pub tip_flat: f32,
}

impl Default for GussetRibParams {
    fn default() -> Self {
        Self {
            length: 0.6,
            height: 0.6,
            thickness: 0.08,
            tip_flat: 0.06,
        }
    }
}

/// Generates a watertight structural reinforcement rib/gusset in the XY plane
/// extruded symmetrically in Z (`[-thickness/2, +thickness/2]`).
pub fn generate_gusset_rib(params: &GussetRibParams) -> Mesh {
    let len = params.length.max(0.02);
    let h = params.height.max(0.02);
    let half_t = (params.thickness * 0.5).max(0.004);
    let tip = params.tip_flat.clamp(0.0, len.min(h) * 0.45);

    let profile_xy: Vec<(f32, f32)> = if tip > 1e-4 {
        vec![(0.0, 0.0), (len, 0.0), (len, tip), (tip, h), (0.0, h)]
    } else {
        vec![(0.0, 0.0), (len, 0.0), (0.0, h)]
    };

    let mut mesh = Mesh::new();
    let front: Vec<_> = profile_xy
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_t)))
        .collect();
    let back: Vec<_> = profile_xy
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_t)))
        .collect();
    let n = profile_xy.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a hollowed screw mounting boss with optional radial gussets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MountingBossParams {
    pub outer_radius: f32,
    pub inner_radius: f32,
    pub height: f32,
    pub num_ribs: usize,
    pub rib_thickness: f32,
    pub rib_length: f32,
}

impl Default for MountingBossParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.25,
            inner_radius: 0.10,
            height: 0.50,
            num_ribs: 4,
            rib_thickness: 0.05,
            rib_length: 0.22,
        }
    }
}

/// Generates a watertight cylindrical mounting boss with concentric pilot bore
/// and optional radial reinforcement ribs.
pub fn generate_mounting_boss(params: &MountingBossParams) -> Mesh {
    let r_out = params.outer_radius.max(0.02);
    let r_in = params.inner_radius.clamp(0.005, r_out * 0.8);
    let h = params.height.max(0.02);
    let segs = 24usize;
    let outer: Vec<(f32, f32)> = (0..segs)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / segs as f32;
            (a.cos() * r_out, a.sin() * r_out)
        })
        .collect();
    let inner: Vec<(f32, f32)> = (0..segs)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / segs as f32;
            (a.cos() * r_in, a.sin() * r_in)
        })
        .collect();

    let mut parts = vec![build_hollow_tube_rings(&outer, &inner, h * 0.5)];

    let n_ribs = params.num_ribs.min(8);
    if n_ribs > 0 && params.rib_length > 1e-3 {
        let rib_base = generate_gusset_rib(&GussetRibParams {
            length: params.rib_length,
            height: h * 0.75,
            thickness: params.rib_thickness,
            tip_flat: params.rib_thickness * 0.5,
        });
        for i in 0..n_ribs {
            let angle = std::f32::consts::TAU * i as f32 / n_ribs as f32;
            let rot = Quat::from_axis_angle(Vec3::Y, angle);
            let mut rib = rib_base.clone();
            for v in rib.vertices.values_mut() {
                let shifted = Vec3::new(v.position.x + r_out * 0.92, v.position.y - h * 0.5, v.position.z);
                v.position = rot * shifted;
            }
            parts.push(rib);
        }
    }

    let mut out = merge_meshes(&parts);
    out.update_face_weighted_normals(true);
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
        Self::H11c11,
        Self::H8f7,
        Self::H7g6,
        Self::H7h6,
        Self::H7k6,
        Self::H7n6,
        Self::H7p6,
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
    // Standard ISO 286 geometric-mean tolerance unit i = 0.45 * d^(1/3) + 0.001 * d (in µm)
    let i_um = 0.45 * d.cbrt() + 0.001 * d;
    let it6 = 10.0 * i_um;
    let it7 = 16.0 * i_um;
    let it8 = 25.0 * i_um;
    let it11 = 100.0 * i_um;

    let (hole_upper_um, hole_lower_um, shaft_upper_um, shaft_lower_um) = match fit {
        IsoFitClass::H11c11 => {
            let es = -(52.0 + 0.8 * d);
            (it11, 0.0, es, es - it11)
        }
        IsoFitClass::H8f7 => {
            let es = -5.5 * d.powf(0.41);
            (it8, 0.0, es, es - it7)
        }
        IsoFitClass::H7g6 => {
            let es = -2.5 * d.powf(0.34);
            (it7, 0.0, es, es - it6)
        }
        IsoFitClass::H7h6 => (it7, 0.0, 0.0, -it6),
        IsoFitClass::H7k6 => {
            let ei = 0.6 * d.cbrt();
            (it7, 0.0, ei + it6, ei)
        }
        IsoFitClass::H7n6 => {
            let ei = 5.0 * d.powf(0.34);
            (it7, 0.0, ei + it6, ei)
        }
        IsoFitClass::H7p6 => {
            let ei = 8.5 * d.powf(0.34);
            (it7, 0.0, ei + it6, ei)
        }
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

/// Standard ISO metric hardware fastener types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FastenerKind {
    HexBolt,
    SocketCapScrew,
    HexNut,
    FlatWasher,
}

impl FastenerKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::HexBolt => "ISO 4017 Hex Bolt",
            Self::SocketCapScrew => "ISO 4762 Socket Cap Screw",
            Self::HexNut => "ISO 4032 Hex Nut",
            Self::FlatWasher => "ISO 7089 Flat Washer",
        }
    }
}

/// Parameters for generating ISO metric fastener hardware solids.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FastenerParams {
    pub kind: FastenerKind,
    pub size: IsoMetricHolePreset,
    pub shank_length_mm: f32,
    pub scale_factor: f32,
}

impl Default for FastenerParams {
    fn default() -> Self {
        Self {
            kind: FastenerKind::HexBolt,
            size: IsoMetricHolePreset::M8,
            shank_length_mm: 25.0,
            scale_factor: 40.0,
        }
    }
}

fn build_solid_prism(ring_xz: &[(f32, f32)], y_bot: f32, y_top: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let n = ring_xz.len();
    if n < 3 {
        return mesh;
    }
    let bot: Vec<_> = ring_xz
        .iter()
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, y_bot, z)))
        .collect();
    let top: Vec<_> = ring_xz
        .iter()
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, y_top, z)))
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

fn regular_polygon_ring(radius: f32, sides: usize) -> Vec<(f32, f32)> {
    (0..sides)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / sides as f32;
            (a.cos() * radius, a.sin() * radius)
        })
        .collect()
}

/// Generates a watertight ISO metric fastener solid (Hex Bolt, Socket Cap Screw, Hex Nut, or Flat Washer).
pub fn generate_fastener_solid(params: &FastenerParams) -> Mesh {
    let (nominal_mm, head_dia_mm, head_h_mm) = match params.size {
        IsoMetricHolePreset::M3 => (3.0, 5.5, 2.0),
        IsoMetricHolePreset::M4 => (4.0, 7.0, 2.8),
        IsoMetricHolePreset::M5 => (5.0, 8.0, 3.5),
        IsoMetricHolePreset::M6 => (6.0, 10.0, 4.0),
        IsoMetricHolePreset::M8 => (8.0, 13.0, 5.3),
        IsoMetricHolePreset::M10 => (10.0, 16.0, 6.4),
        IsoMetricHolePreset::M12 => (12.0, 18.0, 7.5),
    };
    let s = 0.001 * params.scale_factor.max(1.0);
    let r_shank = (nominal_mm * 0.5 * s).max(0.005);
    let r_head = (head_dia_mm * 0.58 * s).max(r_shank * 1.4);
    let h_head = (head_h_mm * s).max(0.005);
    let l_shank = (params.shank_length_mm.max(4.0) * s).max(0.02);

    match params.kind {
        FastenerKind::HexBolt => {
            let head = build_solid_prism(&regular_polygon_ring(r_head, 6), 0.0, h_head);
            let shank = build_solid_prism(&regular_polygon_ring(r_shank, 20), -l_shank, 0.0);
            let mut out = merge_meshes(&[head, shank]);
            out.update_face_weighted_normals(true);
            out
        }
        FastenerKind::SocketCapScrew => {
            let head = build_solid_prism(&regular_polygon_ring(r_shank * 1.5, 24), 0.0, r_shank * 2.0);
            let shank = build_solid_prism(&regular_polygon_ring(r_shank, 20), -l_shank, 0.0);
            let mut out = merge_meshes(&[head, shank]);
            out.update_face_weighted_normals(true);
            out
        }
        FastenerKind::HexNut => {
            let outer = regular_polygon_ring(r_head, 6);
            let inner = regular_polygon_ring(r_shank * 0.9, 6);
            build_hollow_tube_rings(&outer, &inner, h_head * 0.65)
        }
        FastenerKind::FlatWasher => {
            let outer = regular_polygon_ring(r_head * 1.15, 24);
            let inner = regular_polygon_ring(r_shank * 1.05, 24);
            build_hollow_tube_rings(&outer, &inner, (h_head * 0.16).max(0.004))
        }
    }
}

/// Parameters for generating a hollow curved pipe elbow / bend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipeElbowParams {
    pub outer_radius: f32,
    pub wall_thickness: f32,
    pub bend_radius: f32,
    pub bend_angle_deg: f32,
    pub arc_segments: usize,
    pub ring_segments: usize,
}

impl Default for PipeElbowParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.18,
            wall_thickness: 0.03,
            bend_radius: 0.60,
            bend_angle_deg: 90.0,
            arc_segments: 18,
            ring_segments: 20,
        }
    }
}

/// Generates a watertight hollow pipe elbow swept along a circular bend arc in the XY plane.
pub fn generate_pipe_elbow(params: &PipeElbowParams) -> Mesh {
    let r_out = params.outer_radius.max(0.02);
    let wall = params.wall_thickness.clamp(0.002, r_out * 0.45);
    let r_in = (r_out - wall).max(0.002);
    let r_bend = params.bend_radius.max(r_out * 1.2);
    let angle_rad = params.bend_angle_deg.clamp(10.0, 180.0).to_radians();
    let arc_segs = params.arc_segments.clamp(4, 64);
    let ring_segs = params.ring_segments.clamp(8, 48);

    let mut mesh = Mesh::new();
    let mut outer_rings = Vec::with_capacity(arc_segs + 1);
    let mut inner_rings = Vec::with_capacity(arc_segs + 1);

    for step in 0..=arc_segs {
        let theta = angle_rad * (step as f32 / arc_segs as f32);
        let dir_r = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let center = dir_r * r_bend;
        let mut o_ring = Vec::with_capacity(ring_segs);
        let mut i_ring = Vec::with_capacity(ring_segs);
        for j in 0..ring_segs {
            let phi = std::f32::consts::TAU * (j as f32 / ring_segs as f32);
            let offset_dir = dir_r * phi.cos() + Vec3::Z * phi.sin();
            o_ring.push(mesh.add_vertex(center + offset_dir * r_out));
            i_ring.push(mesh.add_vertex(center + offset_dir * r_in));
        }
        outer_rings.push(o_ring);
        inner_rings.push(i_ring);
    }

    for s in 0..arc_segs {
        for j in 0..ring_segs {
            let jn = (j + 1) % ring_segs;
            let _ = mesh.add_face(&[
                outer_rings[s][j],
                outer_rings[s][jn],
                outer_rings[s + 1][jn],
                outer_rings[s + 1][j],
            ]);
            let _ = mesh.add_face(&[
                inner_rings[s][j],
                inner_rings[s + 1][j],
                inner_rings[s + 1][jn],
                inner_rings[s][jn],
            ]);
        }
    }

    // End annulus caps
    for j in 0..ring_segs {
        let jn = (j + 1) % ring_segs;
        let _ = mesh.add_face(&[
            outer_rings[0][j],
            inner_rings[0][j],
            inner_rings[0][jn],
            outer_rings[0][jn],
        ]);
        let last = arc_segs;
        let _ = mesh.add_face(&[
            outer_rings[last][j],
            outer_rings[last][jn],
            inner_rings[last][jn],
            inner_rings[last][j],
        ]);
    }

    mesh.update_face_weighted_normals(true);
    mesh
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
            a[0] * scale_to_mm,
            a[1] * scale_to_mm,
            b[0] * scale_to_mm,
            b[1] * scale_to_mm,
        );
    }
    out.push_str("0\nENDSEC\n0\nEOF\n");
    out
}

/// Extrudes a 2D `Sketch` along its workplane normal by `depth` and applies a
/// casting/molding draft angle (`draft_angle_deg`: positive tapers inward, negative flares outward).
pub fn extrude_sketch_with_draft(
    sketch: &Sketch,
    depth: f32,
    draft_angle_deg: f32,
) -> Result<Mesh, String> {
    let mut mesh = crate::extrude_sketch(sketch, depth)?;
    if draft_angle_deg.abs() < 1e-3 {
        return Ok(mesh);
    }

    let n = sketch.workplane.normal.normalize_or_zero();
    if n == Vec3::ZERO {
        return Ok(mesh);
    }
    let orig = sketch.workplane.origin;
    let half_d = depth * 0.5;
    let mut top_vks = Vec::new();
    let mut top_centroid = Vec3::ZERO;
    for (vk, v) in &mesh.vertices {
        let proj = (v.position - orig).dot(n);
        if (depth >= 0.0 && proj > half_d) || (depth < 0.0 && proj < half_d) {
            top_vks.push(vk);
            top_centroid += v.position;
        }
    }
    if !top_vks.is_empty() {
        top_centroid /= top_vks.len() as f32;
        let mut avg_r = 0.0f32;
        for &vk in &top_vks {
            let radial = mesh.vertices[vk].position - top_centroid;
            let planar = radial - n * radial.dot(n);
            avg_r += planar.length();
        }
        avg_r = (avg_r / top_vks.len() as f32).max(1e-4);
        let inset = depth.abs() * draft_angle_deg.clamp(-45.0, 45.0).to_radians().tan();
        let scale = ((avg_r - inset) / avg_r).clamp(0.05, 4.0);
        for vk in top_vks {
            let p = mesh.vertices[vk].position;
            let rel = p - top_centroid;
            let axial = n * rel.dot(n);
            let planar = rel - axial;
            mesh.vertices[vk].position = top_centroid + axial + planar * scale;
        }
        mesh.update_face_weighted_normals(true);
    }
    Ok(mesh)
}

/// Parameters for generating a parametric spur gear solid with central bore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpurGearParams {
    pub num_teeth: usize,
    pub module_size: f32,
    pub thickness: f32,
    pub bore_radius: f32,
}

impl Default for SpurGearParams {
    fn default() -> Self {
        Self {
            num_teeth: 20,
            module_size: 0.05,
            thickness: 0.16,
            bore_radius: 0.14,
        }
    }
}

/// Generates a watertight spur gear solid with involute-approximated trapezoidal teeth and a central bore.
pub fn generate_spur_gear_solid(params: &SpurGearParams) -> Mesh {
    let z = params.num_teeth.clamp(6, 96);
    let m = params.module_size.clamp(0.005, 1.0);
    let pitch_r = 0.5 * m * z as f32;
    let addendum = m;
    let dedendum = 1.25 * m;
    let r_out = pitch_r + addendum;
    let r_root = (pitch_r - dedendum).max(0.01);
    let r_bore = params.bore_radius.clamp(0.004, r_root * 0.85);
    let half_t = (params.thickness * 0.5).max(0.005);

    let pts_per_tooth = 4;
    let total_pts = z * pts_per_tooth;
    let mut outer = Vec::with_capacity(total_pts);
    let mut inner = Vec::with_capacity(total_pts);

    for i in 0..z {
        let base_a = std::f32::consts::TAU * i as f32 / z as f32;
        let tooth_step = std::f32::consts::TAU / z as f32;
        let angles_radii = [
            (base_a + tooth_step * 0.00, r_root),
            (base_a + tooth_step * 0.22, r_root),
            (base_a + tooth_step * 0.34, r_out),
            (base_a + tooth_step * 0.66, r_out),
        ];
        for (a, r) in angles_radii {
            outer.push((a.cos() * r, a.sin() * r));
        }
        // Replace with 4 matching bore points per tooth for clean 1-to-1 annulus stitching
        for k in 0..4 {
            let a = base_a + tooth_step * (k as f32 * 0.25);
            inner.push((a.cos() * r_bore, a.sin() * r_bore));
        }
    }

    build_hollow_tube_rings(&outer, &inner, half_t)
}

/// Parameters for generating a finned thermal heatsink solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatsinkParams {
    pub base_width: f32,
    pub base_depth: f32,
    pub base_height: f32,
    pub fin_count: usize,
    pub fin_height: f32,
    pub fin_thickness: f32,
}

impl Default for HeatsinkParams {
    fn default() -> Self {
        Self {
            base_width: 1.6,
            base_depth: 1.2,
            base_height: 0.14,
            fin_count: 9,
            fin_height: 0.45,
            fin_thickness: 0.04,
        }
    }
}

/// Generates a watertight extruded finned heatsink solid.
pub fn generate_heatsink_solid(params: &HeatsinkParams) -> Mesh {
    let w = params.base_width.max(0.1);
    let d = params.base_depth.max(0.1);
    let bh = params.base_height.max(0.02);
    let n_fins = params.fin_count.clamp(2, 32);
    let fh = params.fin_height.max(0.02);
    let max_ft = (w / (n_fins as f32 * 1.35)).max(0.004);
    let ft = params.fin_thickness.clamp(0.004, max_ft);

    let hw = w * 0.5;
    let mut poly = vec![(-hw, 0.0), (hw, 0.0), (hw, bh)];
    let span = (w - ft).max(0.01);
    for i in (0..n_fins).rev() {
        let cx = if n_fins <= 1 {
            0.0
        } else {
            -span * 0.5 + span * (i as f32 / (n_fins - 1) as f32)
        };
        let x_right = (cx + ft * 0.5).min(hw);
        let x_left = (cx - ft * 0.5).max(-hw);
        poly.push((x_right, bh));
        poly.push((x_right, bh + fh));
        poly.push((x_left, bh + fh));
        poly.push((x_left, bh));
    }
    poly.push((-hw, bh));

    // Extrude in Z symmetrically around origin
    let half_d = d * 0.5;
    let mut mesh = Mesh::new();
    let front: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_d)))
        .collect();
    let back: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_d)))
        .collect();
    let n = poly.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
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

/// Computes Sheet Metal Bend Allowance (BA), Outside Setback (OSSB), Bend Deduction (BD),
/// and total Flat Pattern Length from flange outer dimensions `flange_a_mm` and `flange_b_mm`.
pub fn compute_sheet_metal_bend(params: &SheetMetalBendParams) -> SheetMetalBendResult {
    let t = params.thickness_mm.max(0.1);
    let r = params.inside_radius_mm.max(0.05);
    let angle_deg = params.bend_angle_deg.clamp(1.0, 179.0);
    let angle_rad = angle_deg.to_radians();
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

/// Interlocking 3D-print / multi-part assembly alignment key style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignmentKeyKind {
    DovetailKey,
    TaperedPin,
}

/// Parameters for generating an interlocking alignment key or dowel pin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentKeyParams {
    pub kind: AlignmentKeyKind,
    pub width: f32,
    pub height: f32,
    pub length: f32,
    pub clearance: f32,
}

impl Default for AlignmentKeyParams {
    fn default() -> Self {
        Self {
            kind: AlignmentKeyKind::DovetailKey,
            width: 0.30,
            height: 0.16,
            length: 0.50,
            clearance: 0.01,
        }
    }
}

/// Generates a watertight interlocking dovetail key or tapered alignment dowel pin.
pub fn generate_alignment_key_solid(params: &AlignmentKeyParams) -> Mesh {
    let w = (params.width - params.clearance * 2.0).max(0.02);
    let h = (params.height - params.clearance).max(0.02);
    let l = params.length.max(0.02);

    match params.kind {
        AlignmentKeyKind::DovetailKey => {
            let hw_bot = w * 0.36;
            let hw_top = w * 0.50;
            let poly = [
                (-hw_bot, -h * 0.5),
                (hw_bot, -h * 0.5),
                (hw_top, h * 0.5),
                (-hw_top, h * 0.5),
            ];
            let half_l = l * 0.5;
            let mut mesh = Mesh::new();
            let front: Vec<_> = poly
                .iter()
                .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_l)))
                .collect();
            let back: Vec<_> = poly
                .iter()
                .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_l)))
                .collect();
            let n = poly.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
            }
            let _ = mesh.add_face(&front);
            let mut back_cap = back;
            back_cap.reverse();
            let _ = mesh.add_face(&back_cap);
            mesh.update_face_weighted_normals(true);
            mesh
        }
        AlignmentKeyKind::TaperedPin => {
            let r_base = w * 0.5;
            let r_tip = (r_base * 0.72).max(0.005);
            let segs = 20usize;
            let mut mesh = Mesh::new();
            let mut rings = Vec::with_capacity(2);
            for (y, r) in [(-l * 0.5, r_base), (l * 0.5, r_tip)] {
                let mut ring = Vec::with_capacity(segs);
                for i in 0..segs {
                    let a = std::f32::consts::TAU * i as f32 / segs as f32;
                    ring.push(mesh.add_vertex(Vec3::new(a.cos() * r, y, a.sin() * r)));
                }
                rings.push(ring);
            }
            for i in 0..segs {
                let j = (i + 1) % segs;
                let _ = mesh.add_face(&[rings[0][i], rings[0][j], rings[1][j], rings[1][i]]);
            }
            let mut bot = rings[0].clone();
            bot.reverse();
            let _ = mesh.add_face(&bot);
            let _ = mesh.add_face(&rings[1]);
            mesh.update_face_weighted_normals(true);
            mesh
        }
    }
}

/// Parameters for generating a knurled control knob with central shaft bore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnurledKnobParams {
    pub outer_radius: f32,
    pub height: f32,
    pub knurl_count: usize,
    pub knurl_depth: f32,
    pub bore_radius: f32,
}

impl Default for KnurledKnobParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.45,
            height: 0.35,
            knurl_count: 24,
            knurl_depth: 0.035,
            bore_radius: 0.10,
        }
    }
}

/// Generates a watertight straight-knurled cylindrical knob with a central shaft bore.
pub fn generate_knurled_knob_solid(params: &KnurledKnobParams) -> Mesh {
    let r_out = params.outer_radius.max(0.05);
    let depth = params.knurl_depth.clamp(0.002, r_out * 0.25);
    let r_in_knurl = r_out - depth;
    let r_bore = params.bore_radius.clamp(0.005, r_in_knurl * 0.8);
    let half_h = (params.height * 0.5).max(0.02);
    let k_count = params.knurl_count.clamp(8, 64);
    let total_pts = k_count * 2;

    let mut outer = Vec::with_capacity(total_pts);
    let mut inner = Vec::with_capacity(total_pts);
    for i in 0..total_pts {
        let a = std::f32::consts::TAU * i as f32 / total_pts as f32;
        let r = if i % 2 == 0 { r_out } else { r_in_knurl };
        outer.push((a.cos() * r, a.sin() * r));
        inner.push((a.cos() * r_bore, a.sin() * r_bore));
    }

    build_hollow_tube_rings(&outer, &inner, half_h)
}

/// Parameters for generating a bolted circular pipe flange.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoltedFlangeParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub thickness: f32,
    pub bolt_circle_radius: f32,
    pub bolt_hole_radius: f32,
    pub bolt_count: usize,
}

impl Default for BoltedFlangeParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.90,
            bore_radius: 0.32,
            thickness: 0.16,
            bolt_circle_radius: 0.68,
            bolt_hole_radius: 0.07,
            bolt_count: 6,
        }
    }
}

/// Generates a watertight bolted circular pipe flange with `bolt_count` pitch-circle bolt holes.
pub fn generate_bolted_flange_solid(params: &BoltedFlangeParams) -> Mesh {
    let r_out = params.outer_radius.max(0.1);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.75);
    let half_t = (params.thickness * 0.5).max(0.01);
    let segs = 36usize;
    let outer = regular_polygon_ring(r_out, segs);
    let inner = regular_polygon_ring(r_bore, segs);
    let mut flange = build_hollow_tube_rings(&outer, &inner, half_t);

    let n_bolts = params.bolt_count.clamp(0, 16);
    if n_bolts > 0 {
        let r_bc = params
            .bolt_circle_radius
            .clamp(r_bore + 0.05, r_out - 0.05);
        let r_hole = params.bolt_hole_radius.clamp(0.01, (r_out - r_bc) * 0.7);
        let cutter_base = build_solid_prism(
            &regular_polygon_ring(r_hole, 16),
            -half_t * 2.0,
            half_t * 2.0,
        );
        let mut cutters = Vec::with_capacity(n_bolts);
        for i in 0..n_bolts {
            let a = std::f32::consts::TAU * i as f32 / n_bolts as f32;
            let offset = Vec3::new(a.cos() * r_bc, 0.0, a.sin() * r_bc);
            let mut c = cutter_base.clone();
            for v in c.vertices.values_mut() {
                v.position += offset;
            }
            cutters.push(c);
        }
        let merged_cutters = merge_meshes(&cutters);
        if let Ok(cut) = flange.boolean(&merged_cutters, crate::boolean::BooleanOp::Difference) {
            flange = cut;
        }
    }
    flange.update_face_weighted_normals(true);
    flange
}

/// Standard ISO Metric Coarse thread tap-drill & clearance-hole reference entry.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TapDrillEntry {
    pub designation: &'static str,
    pub pitch_mm: f32,
    pub tap_drill_mm: f32,
    pub close_clearance_mm: f32,
    pub normal_clearance_mm: f32,
}

/// Returns the standard ISO Metric Coarse (`M2`..`M20`) tap-drill & clearance-hole table.
pub fn iso_metric_tap_drill_table() -> &'static [TapDrillEntry] {
    &[
        TapDrillEntry { designation: "M2", pitch_mm: 0.40, tap_drill_mm: 1.60, close_clearance_mm: 2.2, normal_clearance_mm: 2.4 },
        TapDrillEntry { designation: "M2.5", pitch_mm: 0.45, tap_drill_mm: 2.05, close_clearance_mm: 2.7, normal_clearance_mm: 2.9 },
        TapDrillEntry { designation: "M3", pitch_mm: 0.50, tap_drill_mm: 2.50, close_clearance_mm: 3.2, normal_clearance_mm: 3.4 },
        TapDrillEntry { designation: "M4", pitch_mm: 0.70, tap_drill_mm: 3.30, close_clearance_mm: 4.3, normal_clearance_mm: 4.5 },
        TapDrillEntry { designation: "M5", pitch_mm: 0.80, tap_drill_mm: 4.20, close_clearance_mm: 5.3, normal_clearance_mm: 5.5 },
        TapDrillEntry { designation: "M6", pitch_mm: 1.00, tap_drill_mm: 5.00, close_clearance_mm: 6.4, normal_clearance_mm: 6.6 },
        TapDrillEntry { designation: "M8", pitch_mm: 1.25, tap_drill_mm: 6.80, close_clearance_mm: 8.4, normal_clearance_mm: 9.0 },
        TapDrillEntry { designation: "M10", pitch_mm: 1.50, tap_drill_mm: 8.50, close_clearance_mm: 10.5, normal_clearance_mm: 11.0 },
        TapDrillEntry { designation: "M12", pitch_mm: 1.75, tap_drill_mm: 10.20, close_clearance_mm: 13.0, normal_clearance_mm: 13.5 },
        TapDrillEntry { designation: "M16", pitch_mm: 2.00, tap_drill_mm: 14.00, close_clearance_mm: 17.0, normal_clearance_mm: 17.5 },
        TapDrillEntry { designation: "M20", pitch_mm: 2.50, tap_drill_mm: 17.50, close_clearance_mm: 21.0, normal_clearance_mm: 22.0 },
    ]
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

/// Parameters for generating a flanged timing/belt pulley solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PulleyParams {
    pub pitch_radius: f32,
    pub bore_radius: f32,
    pub belt_width: f32,
    pub flange_thickness: f32,
    pub flange_overhang: f32,
    pub tooth_count: usize,
}

impl Default for PulleyParams {
    fn default() -> Self {
        Self {
            pitch_radius: 0.45,
            bore_radius: 0.10,
            belt_width: 0.24,
            flange_thickness: 0.04,
            flange_overhang: 0.07,
            tooth_count: 24,
        }
    }
}

/// Generates a watertight flanged timing pulley solid with twin retaining flanges and central bore.
pub fn generate_pulley_solid(params: &PulleyParams) -> Mesh {
    let r_pitch = params.pitch_radius.max(0.08);
    let r_bore = params.bore_radius.clamp(0.01, r_pitch * 0.7);
    let bw = params.belt_width.max(0.04);
    let ft = params.flange_thickness.max(0.01);
    let r_flange = r_pitch + params.flange_overhang.max(0.01);
    let z = params.tooth_count.clamp(8, 64);

    // Build toothed hub across belt width
    let pts = z * 2;
    let r_tooth = r_pitch;
    let r_valley = (r_pitch - 0.025).max(r_bore + 0.02);
    let mut hub_outer = Vec::with_capacity(pts);
    let mut hub_inner = Vec::with_capacity(pts);
    for i in 0..pts {
        let a = std::f32::consts::TAU * i as f32 / pts as f32;
        let r = if i % 2 == 0 { r_tooth } else { r_valley };
        hub_outer.push((a.cos() * r, a.sin() * r));
        hub_inner.push((a.cos() * r_bore, a.sin() * r_bore));
    }
    let hub = build_hollow_tube_rings(&hub_outer, &hub_inner, bw * 0.5);

    // Twin side flanges
    let fl_outer = regular_polygon_ring(r_flange, 32);
    let fl_inner = regular_polygon_ring(r_bore, 32);
    let mut fl_top = build_hollow_tube_rings(&fl_outer, &fl_inner, ft * 0.5);
    let mut fl_bot = fl_top.clone();
    let y_shift = bw * 0.5 + ft * 0.5;
    for v in fl_top.vertices.values_mut() {
        v.position.y += y_shift;
    }
    for v in fl_bot.vertices.values_mut() {
        v.position.y -= y_shift;
    }

    let mut out = merge_meshes(&[hub, fl_top, fl_bot]);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating an ISO deep-groove ball bearing assembly solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BearingParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub width: f32,
    pub ball_count: usize,
}

impl Default for BearingParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.55,
            bore_radius: 0.20,
            width: 0.22,
            ball_count: 8,
        }
    }
}

/// Generates a watertight ball bearing solid with inner race, outer race, and rolling balls.
pub fn generate_bearing_solid(params: &BearingParams) -> Mesh {
    let r_out = params.outer_radius.max(0.1);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.6);
    let w = params.width.max(0.04);
    let span = r_out - r_bore;
    let r_race_mid = (r_out + r_bore) * 0.5;
    let r_inner_out = r_bore + span * 0.28;
    let r_outer_in = r_out - span * 0.28;
    let segs = 32usize;

    let inner_race = build_hollow_tube_rings(
        &regular_polygon_ring(r_inner_out, segs),
        &regular_polygon_ring(r_bore, segs),
        w * 0.5,
    );
    let outer_race = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_outer_in, segs),
        w * 0.5,
    );

    let mut parts = vec![inner_race, outer_race];
    let n_balls = params.ball_count.clamp(4, 24);
    let ball_r = ((r_outer_in - r_inner_out) * 0.52).min(w * 0.42).max(0.01);
    let ball_template = crate::primitives::Primitives::create_uv_sphere(ball_r, 12, 10);
    for i in 0..n_balls {
        let a = std::f32::consts::TAU * i as f32 / n_balls as f32;
        let offset = Vec3::new(a.cos() * r_race_mid, 0.0, a.sin() * r_race_mid);
        let mut b = ball_template.clone();
        for v in b.vertices.values_mut() {
            v.position += offset;
        }
        parts.push(b);
    }

    let mut out = merge_meshes(&parts);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a toroidal O-ring / circular gasket seal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ORingParams {
    pub major_radius: f32,
    pub cord_radius: f32,
    pub major_segments: usize,
    pub minor_segments: usize,
}

impl Default for ORingParams {
    fn default() -> Self {
        Self {
            major_radius: 0.50,
            cord_radius: 0.06,
            major_segments: 36,
            minor_segments: 16,
        }
    }
}

/// Generates a watertight toroidal O-ring seal solid.
pub fn generate_oring_solid(params: &ORingParams) -> Mesh {
    let r_maj = params.major_radius.max(0.04);
    let r_min = params.cord_radius.clamp(0.005, r_maj * 0.45);
    let maj_s = params.major_segments.clamp(12, 72);
    let min_s = params.minor_segments.clamp(8, 32);

    let mut mesh = Mesh::new();
    let mut rings = Vec::with_capacity(maj_s);
    for i in 0..maj_s {
        let theta = std::f32::consts::TAU * i as f32 / maj_s as f32;
        let dir = Vec3::new(theta.cos(), 0.0, theta.sin());
        let center = dir * r_maj;
        let mut ring = Vec::with_capacity(min_s);
        for j in 0..min_s {
            let phi = std::f32::consts::TAU * j as f32 / min_s as f32;
            let pos = center + dir * (phi.cos() * r_min) + Vec3::Y * (phi.sin() * r_min);
            ring.push(mesh.add_vertex(pos));
        }
        rings.push(ring);
    }
    for i in 0..maj_s {
        let inx = (i + 1) % maj_s;
        for j in 0..min_s {
            let jnx = (j + 1) % min_s;
            let _ = mesh.add_face(&[rings[i][j], rings[inx][j], rings[inx][jnx], rings[i][jnx]]);
        }
    }
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a plastic / 3D-print cantilever snap-fit hook.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapFitParams {
    pub arm_length: f32,
    pub arm_thickness: f32,
    pub arm_width: f32,
    pub hook_overhang: f32,
}

impl Default for SnapFitParams {
    fn default() -> Self {
        Self {
            arm_length: 0.65,
            arm_thickness: 0.08,
            arm_width: 0.25,
            hook_overhang: 0.09,
        }
    }
}

/// Generates a watertight cantilever snap-fit retention clip solid.
pub fn generate_snap_fit_hook(params: &SnapFitParams) -> Mesh {
    let l = params.arm_length.max(0.1);
    let t = params.arm_thickness.max(0.01);
    let hw = (params.arm_width * 0.5).max(0.01);
    let oh = params.hook_overhang.max(0.01);
    let tip_len = (oh * 1.4).min(l * 0.4);

    let poly = [
        (0.0, 0.0),
        (t, 0.0),
        (t, l - tip_len),
        (t + oh, l - tip_len),
        (t, l),
        (0.0, l),
    ];

    let mut mesh = Mesh::new();
    let front: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, hw)))
        .collect();
    let back: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -hw)))
        .collect();
    let n = poly.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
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

    #[test]
    fn test_chamfer_fillet_rib_boss_and_iso_fits() {
        let cube = Primitives::create_cube(2.0);
        let chamfered = chamfer_or_fillet_sharp_edges(&cube, 45.0, 0.1, 1).expect("chamfer cube");
        assert!(chamfered.face_count() > cube.face_count());

        let rib = generate_gusset_rib(&GussetRibParams::default());
        assert_eq!(rib.face_count(), 7);

        let boss = generate_mounting_boss(&MountingBossParams::default());
        assert!(boss.face_count() > 50);

        let clearance = compute_iso_fit(25.0, IsoFitClass::H7g6);
        assert_eq!(clearance.category, FitCategory::Clearance);
        assert!(clearance.min_clearance_um > 0.0);

        let press = compute_iso_fit(25.0, IsoFitClass::H7p6);
        assert_eq!(press.category, FitCategory::Interference);
        assert!(press.max_clearance_um < 0.0);
    }

    #[test]
    fn test_fasteners_pipe_elbow_and_section_dxf() {
        for kind in [
            FastenerKind::HexBolt,
            FastenerKind::SocketCapScrew,
            FastenerKind::HexNut,
            FastenerKind::FlatWasher,
        ] {
            let hw = generate_fastener_solid(&FastenerParams {
                kind,
                ..Default::default()
            });
            assert!(hw.face_count() >= 12);
        }

        let elbow = generate_pipe_elbow(&PipeElbowParams::default());
        assert!(elbow.face_count() > 100);

        let cube = Primitives::create_cube(2.0);
        let segs = extract_plane_section_segments(&cube, Vec3::ZERO, Vec3::Y);
        assert!(!segs.is_empty());
        let dxf = export_section_dxf(&segs, 1000.0);
        assert!(dxf.contains("SECTION"));
        assert!(dxf.contains("LINE"));
        assert!(dxf.contains("EOF"));
    }

    #[test]
    fn test_draft_extrude_gear_heatsink_and_sheet_bend() {
        let mut sk = Sketch::new("Square", crate::Workplane::xy());
        sk.add_rectangle(core_math::vec2(-1.0, -1.0), core_math::vec2(1.0, 1.0));
        let drafted = extrude_sketch_with_draft(&sk, 1.0, 15.0).expect("drafted extrude");
        assert!(drafted.face_count() >= 6);
        let (bmin, bmax) = drafted.bounding_box();
        assert!((bmax.x - bmin.x) <= 2.01);

        let gear = generate_spur_gear_solid(&SpurGearParams::default());
        assert!(gear.face_count() > 80);

        let hs = generate_heatsink_solid(&HeatsinkParams::default());
        assert!(hs.face_count() > 20);

        let bend = compute_sheet_metal_bend(&SheetMetalBendParams::default());
        assert!(bend.bend_allowance_mm > 4.0);
        assert!(bend.flat_pattern_length_mm > 65.0 && bend.flat_pattern_length_mm < 70.0);
    }

    #[test]
    fn test_split_key_knob_flange_tap_drill_and_feeds() {
        let key = generate_alignment_key_solid(&AlignmentKeyParams::default());
        assert_eq!(key.face_count(), 6);

        let pin = generate_alignment_key_solid(&AlignmentKeyParams {
            kind: AlignmentKeyKind::TaperedPin,
            ..Default::default()
        });
        assert!(pin.face_count() >= 20);

        let knob = generate_knurled_knob_solid(&KnurledKnobParams::default());
        assert!(knob.face_count() > 100);

        let flange = generate_bolted_flange_solid(&BoltedFlangeParams::default());
        assert!(flange.face_count() > 100);

        let table = iso_metric_tap_drill_table();
        assert!(table.len() >= 10);
        assert_eq!(table[2].designation, "M3");
        assert!((table[2].tap_drill_mm - 2.5).abs() < 0.01);

        let cut = compute_milling_feeds_speeds(&MillingCutParams::default());
        assert!(cut.spindle_rpm > 7000.0);
        assert!(cut.feed_rate_mm_min > 1000.0);
        assert!(cut.mrr_cm3_min > 8.0);
    }

    #[test]
    fn test_pulley_bearing_oring_and_snap_fit() {
        let pulley = generate_pulley_solid(&PulleyParams::default());
        assert!(pulley.face_count() > 200);

        let bearing = generate_bearing_solid(&BearingParams::default());
        assert!(bearing.face_count() > 200);

        let oring = generate_oring_solid(&ORingParams::default());
        assert_eq!(oring.face_count(), 36 * 16);

        let snap = generate_snap_fit_hook(&SnapFitParams::default());
        assert_eq!(snap.face_count(), 8);
    }
}
