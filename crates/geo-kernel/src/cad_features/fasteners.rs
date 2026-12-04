//! ISO Hole Wizard, Standard Fasteners, Alignment Keys, Snap-Fit Hooks & Tap-Drill Reference.

use super::piping_structural::build_hollow_tube_rings;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Shared helper: extrudes a closed 2D `(x, z)` polygon into a prism between `y_bot` and `y_top`.
pub(crate) fn build_solid_prism(ring_xz: &[(f32, f32)], y_bot: f32, y_top: f32) -> Mesh {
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

/// Shared helper: generates a regular N-sided polygon ring in `(x, z)`.
pub(crate) fn regular_polygon_ring(radius: f32, sides: usize) -> Vec<(f32, f32)> {
    (0..sides)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / sides as f32;
            (a.cos() * radius, a.sin() * radius)
        })
        .collect()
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

/// Generates a watertight 3D fastener hole cutter solid aligned along the Y axis.
pub fn generate_hole_cutter(params: &HoleWizardParams) -> Mesh {
    let segs = params.segments.clamp(8, 64);
    let r_shank = (params.shank_diameter * 0.5).max(0.002);
    let r_head = (params.head_diameter * 0.5).max(r_shank + 0.001);
    let total_d = params.total_depth.max(0.01);
    let head_d = params.head_depth.clamp(0.002, total_d * 0.8);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_holes_fasteners_keys_snap_and_tap_drill() {
        for htype in [HoleType::Simple, HoleType::Counterbore, HoleType::Countersink] {
            let cutter = generate_hole_cutter(&HoleWizardParams::from_iso_preset(
                IsoMetricHolePreset::M6,
                htype,
                100.0,
            ));
            assert!(cutter.face_count() > 20);
        }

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

        assert_eq!(generate_alignment_key_solid(&AlignmentKeyParams::default()).face_count(), 6);
        assert_eq!(generate_snap_fit_hook(&SnapFitParams::default()).face_count(), 8);
        assert!(iso_metric_tap_drill_table().len() >= 10);
    }
}
