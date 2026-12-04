//! Rack Segment, Worm Body, Bevel Gear Blank, and Gear Train Ratio Calculator (v1.12.0).

use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

// ─── Gear Rack ────────────────────────────────────────────────────────────────

/// Parameters for a linear gear rack segment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RackParams {
    /// Total rack length (m).
    pub length: f32,
    /// Gear module = pitch / π; also the tooth height above base.
    pub module_size: f32,
    /// Number of teeth along the rack.
    pub tooth_count: usize,
    /// Height of the rectangular rack body below the tooth base (m).
    pub height: f32,
    /// Axial depth (thickness) of the rack (m).
    pub thickness: f32,
}

impl Default for RackParams {
    fn default() -> Self {
        Self { length: 1.0, module_size: 0.04, tooth_count: 12, height: 0.12, thickness: 0.08 }
    }
}

/// Generates a linear gear rack with rectangular tooth profile, extruded in Y.
pub fn generate_rack(params: &RackParams) -> Mesh {
    let mut mesh = Mesh::new();
    let l = params.length.max(0.05_f32);
    let h = params.height.max(0.01_f32);
    let t = params.thickness.max(0.01_f32);
    let n = params.tooth_count.max(1);
    let pitch = l / n as f32;
    let tooth_w = pitch * 0.6_f32;
    let gap_w = (pitch - tooth_w) * 0.5_f32;
    let th = params.module_size.max(0.004_f32);

    // 2D profile as (x, z): bottom-left → bottom-right → right edge up
    // → top profile R→L with teeth → left edge down
    let mut xz: Vec<(f32, f32)> = Vec::new();
    xz.push((0.0_f32, 0.0_f32));
    xz.push((l, 0.0_f32));
    xz.push((l, h));
    for i in (0..n).rev() {
        let xr = i as f32 * pitch + gap_w + tooth_w;
        let xl = i as f32 * pitch + gap_w;
        xz.push((xr, h));
        xz.push((xr, h + th));
        xz.push((xl, h + th));
        xz.push((xl, h));
    }
    xz.push((0.0_f32, h));

    let m = xz.len();
    let front: Vec<VertexKey> =
        xz.iter().map(|&(x, z)| mesh.add_vertex(Vec3::new(x, 0.0_f32, z))).collect();
    let back: Vec<VertexKey> =
        xz.iter().map(|&(x, z)| mesh.add_vertex(Vec3::new(x, t, z))).collect();

    // Front face (-Y outward): unreversed profile gives correct -Y normal.
    let _ = mesh.add_face(&front);
    // Back face (+Y outward): reversed profile.
    let back_rev: Vec<VertexKey> = back.iter().copied().rev().collect();
    let _ = mesh.add_face(&back_rev);
    // Side quads.
    for i in 0..m {
        let j = (i + 1) % m;
        let _ = mesh.add_face(&[front[i], back[i], back[j], front[j]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Worm Body ────────────────────────────────────────────────────────────────

/// Parameters for a worm gear body with helical threads.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WormParams {
    /// Outer tip radius of the worm (m).
    pub lead_radius: f32,
    /// Central bore radius (m).
    pub bore_radius: f32,
    /// Axial length of the worm (m).
    pub length: f32,
    /// Gear module controlling thread depth.
    pub module_size: f32,
    /// Number of thread starts (1, 2, or 4).
    pub starts: usize,
    /// Circumferential and axial ring segment count.
    pub ring_segments: u32,
}

impl Default for WormParams {
    fn default() -> Self {
        Self {
            lead_radius: 0.25,
            bore_radius: 0.07,
            length: 0.6,
            module_size: 0.04,
            starts: 1,
            ring_segments: 24,
        }
    }
}

/// Generates a hollow worm body with a helically varying outer surface profile.
pub fn generate_worm(params: &WormParams) -> Mesh {
    let segs = params.ring_segments.max(8) as usize;
    let axial = segs;
    let r_tip = params.lead_radius.max(0.05_f32);
    let thread_h = params.module_size.min((r_tip - params.bore_radius) * 0.4_f32);
    let r_root = (r_tip - thread_h).max(params.bore_radius + 0.001_f32);
    let r_bore = params.bore_radius.max(0.005_f32);
    let len = params.length.max(0.05_f32);
    let starts = params.starts.max(1) as f32;
    let axial_pitch = std::f32::consts::PI * params.module_size.max(0.005_f32);

    let mut mesh = Mesh::new();

    // Outer rings: radius varies helically to create thread profile.
    let mut outer: Vec<Vec<VertexKey>> = Vec::with_capacity(axial + 1);
    for i in 0..=axial {
        let z = -len * 0.5_f32 + len * i as f32 / axial as f32;
        let phase = z * TAU / axial_pitch;
        let mut ring = Vec::with_capacity(segs);
        for j in 0..segs {
            let theta = TAU * j as f32 / segs as f32;
            let wave = 0.5_f32 * (1.0_f32 + (starts * theta - phase).cos());
            let r = r_root + (r_tip - r_root) * wave;
            ring.push(mesh.add_vertex(Vec3::new(r * theta.cos(), r * theta.sin(), z)));
        }
        outer.push(ring);
    }

    // Bore rings: constant inner radius.
    let mut bore: Vec<Vec<VertexKey>> = Vec::with_capacity(axial + 1);
    for i in 0..=axial {
        let z = -len * 0.5_f32 + len * i as f32 / axial as f32;
        let mut ring = Vec::with_capacity(segs);
        for j in 0..segs {
            let theta = TAU * j as f32 / segs as f32;
            ring.push(mesh.add_vertex(Vec3::new(r_bore * theta.cos(), r_bore * theta.sin(), z)));
        }
        bore.push(ring);
    }

    // Outer surface quads (outward normals).
    for i in 0..axial {
        for j in 0..segs {
            let k = (j + 1) % segs;
            let _ = mesh.add_face(&[outer[i][j], outer[i][k], outer[i + 1][k], outer[i + 1][j]]);
        }
    }

    // Bore surface quads (inward normals, reversed winding).
    for i in 0..axial {
        for j in 0..segs {
            let k = (j + 1) % segs;
            let _ = mesh.add_face(&[bore[i][j], bore[i + 1][j], bore[i + 1][k], bore[i][k]]);
        }
    }

    // End caps (washer quads connecting outer ring to bore ring).
    for j in 0..segs {
        let k = (j + 1) % segs;
        // -Z end cap.
        let _ = mesh.add_face(&[outer[0][j], bore[0][j], bore[0][k], outer[0][k]]);
        // +Z end cap.
        let _ = mesh.add_face(&[outer[axial][j], outer[axial][k], bore[axial][k], bore[axial][j]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Bevel Gear Blank ─────────────────────────────────────────────────────────

/// Parameters for a hollow bevel gear blank (truncated cone).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BevelGearBlankParams {
    /// Number of teeth (determines pitch radius).
    pub num_teeth: usize,
    /// Gear module (m).
    pub module_size: f32,
    /// Pitch cone half-angle in degrees (45° = miter gear).
    pub pitch_cone_angle_deg: f32,
    /// Face width along the cone slant (m).
    pub face_width: f32,
    /// Central bore radius (m).
    pub bore_radius: f32,
}

impl Default for BevelGearBlankParams {
    fn default() -> Self {
        Self {
            num_teeth: 20,
            module_size: 0.04,
            pitch_cone_angle_deg: 45.0,
            face_width: 0.2,
            bore_radius: 0.07,
        }
    }
}

/// Generates a hollow truncated-cone bevel gear blank.
pub fn generate_bevel_gear_blank(params: &BevelGearBlankParams) -> Mesh {
    let segs = 32_usize;
    let r_back = (params.num_teeth as f32 * params.module_size / 2.0_f32).max(0.05_f32);
    let cone_sin = params.pitch_cone_angle_deg.to_radians().sin().max(0.01_f32);
    let cone_cos = params.pitch_cone_angle_deg.to_radians().cos().max(0.01_f32);
    let r_front = (r_back - params.face_width * cone_sin).max(params.bore_radius + 0.001_f32);
    let axial_len = (params.face_width * cone_cos).max(0.005_f32);
    let r_bore = params.bore_radius.max(0.005_f32);

    let mut mesh = Mesh::new();
    let mut ob: Vec<VertexKey> = Vec::with_capacity(segs); // outer back
    let mut of_: Vec<VertexKey> = Vec::with_capacity(segs); // outer front
    let mut ib: Vec<VertexKey> = Vec::with_capacity(segs); // bore back
    let mut if_: Vec<VertexKey> = Vec::with_capacity(segs); // bore front

    for j in 0..segs {
        let theta = TAU * j as f32 / segs as f32;
        let (cs, sn) = (theta.cos(), theta.sin());
        ob.push(mesh.add_vertex(Vec3::new(r_back * cs, r_back * sn, 0.0_f32)));
        of_.push(mesh.add_vertex(Vec3::new(r_front * cs, r_front * sn, axial_len)));
        ib.push(mesh.add_vertex(Vec3::new(r_bore * cs, r_bore * sn, 0.0_f32)));
        if_.push(mesh.add_vertex(Vec3::new(r_bore * cs, r_bore * sn, axial_len)));
    }

    for j in 0..segs {
        let k = (j + 1) % segs;
        // Outer cone surface (outward).
        let _ = mesh.add_face(&[ob[j], ob[k], of_[k], of_[j]]);
        // Bore cylinder (inward, reversed).
        let _ = mesh.add_face(&[ib[j], if_[j], if_[k], ib[k]]);
        // Back face washer (-Z normal).
        let _ = mesh.add_face(&[ob[j], ib[j], ib[k], ob[k]]);
        // Front face washer (+Z normal).
        let _ = mesh.add_face(&[of_[j], of_[k], if_[k], if_[j]]);
    }

    mesh.update_normals();
    mesh
}

// ─── Gear Train Calculator ────────────────────────────────────────────────────

/// One stage in a compound gear train (driver drives driven).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GearStage {
    pub driver_teeth: usize,
    pub driven_teeth: usize,
    /// Speed ratio for this stage: driven / driver (> 1 = reduction).
    pub ratio: f32,
}

/// Result of a multi-stage compound gear train analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GearTrainResult {
    pub stages: Vec<GearStage>,
    /// Product of all stage ratios.
    pub overall_ratio: f32,
    /// Output shaft speed = input_rpm / overall_ratio.
    pub output_rpm: f32,
    /// Output torque multiplier (ignoring losses) = overall_ratio.
    pub torque_factor: f32,
}

/// Analyses a compound gear train given input RPM and per-stage tooth counts.
///
/// Each entry in `stages` is `(driver_teeth, driven_teeth)`.
/// A ratio > 1 is a speed reduction / torque increase.
pub fn compute_gear_train_ratio(input_rpm: f32, stages: &[(usize, usize)]) -> GearTrainResult {
    let mut overall = 1.0_f32;
    let stage_results: Vec<GearStage> = stages
        .iter()
        .map(|&(driver, driven)| {
            let ratio = driven as f32 / driver.max(1) as f32;
            overall *= ratio;
            GearStage { driver_teeth: driver, driven_teeth: driven, ratio }
        })
        .collect();

    GearTrainResult {
        stages: stage_results,
        overall_ratio: overall,
        output_rpm: input_rpm / overall.max(0.001_f32),
        torque_factor: overall,
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rack_has_faces_and_vertices() {
        let mesh = generate_rack(&RackParams::default());
        assert!(mesh.vertices.len() > 8, "rack should have many vertices");
        assert!(mesh.faces.len() > 6, "rack should have many faces");
    }

    #[test]
    fn test_worm_has_closed_surface() {
        let mesh = generate_worm(&WormParams::default());
        assert!(mesh.vertices.len() > 32, "worm needs outer + bore rings");
        assert!(mesh.faces.len() > 32, "worm needs side + cap faces");
    }

    #[test]
    fn test_bevel_blank_is_valid() {
        let mesh = generate_bevel_gear_blank(&BevelGearBlankParams::default());
        assert_eq!(mesh.faces.len(), 32 * 4, "4 face groups × segs");
    }

    #[test]
    fn test_gear_train_single_stage_reduction() {
        let result = compute_gear_train_ratio(1000.0, &[(20, 40)]);
        assert_eq!(result.stages.len(), 1);
        assert!((result.overall_ratio - 2.0).abs() < 1e-5);
        assert!((result.output_rpm - 500.0).abs() < 0.1);
        assert!((result.torque_factor - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_gear_train_compound() {
        // 20:40 × 15:60 = 2 × 4 = 8:1 reduction
        let result = compute_gear_train_ratio(800.0, &[(20, 40), (15, 60)]);
        assert!((result.overall_ratio - 8.0).abs() < 1e-4);
        assert!((result.output_rpm - 100.0).abs() < 0.1);
    }
}
