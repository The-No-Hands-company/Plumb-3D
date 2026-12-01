//! Pose Space Deformation (PSD) (v2.26.0).
//!
//! Corrective blend shapes that activate automatically based on a pose
//! description — fixing the skin pinching and collapsing that happens at
//! elbows, shoulders, and knees in a simple linear-blend rig.
//!
//! # How it works
//! 1. Artist sculpts corrective shapes (as `SculptMorphTarget`s) while the
//!    skeleton is in specific poses (the "drive poses").
//! 2. At runtime, the current pose is compared against every drive pose using
//!    a pose distance metric (rotation-angle difference).
//! 3. The closest drive poses blend their corrective shapes into the mesh,
//!    weighted by a Gaussian falloff of the distance.
//!
//! This module is self-contained — it stores poses as simple joint-rotation
//! lists and doesn't require a full skeleton system.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Joint pose ───────────────────────────────────────────────────────────────

/// A named joint with an angular orientation (Euler XYZ, degrees).
#[derive(Clone, Debug)]
pub struct JointPose {
    pub name: String,
    pub rotation_deg: Vec3,
}

impl JointPose {
    pub fn new(name: impl Into<String>, rx: f32, ry: f32, rz: f32) -> Self {
        Self { name: name.into(), rotation_deg: Vec3::new(rx, ry, rz) }
    }

    /// Angular distance in degrees between two joints with the same name.
    pub fn angle_distance(&self, other: &JointPose) -> f32 {
        let diff = self.rotation_deg - other.rotation_deg;
        // Approximate distance as magnitude of the angle delta, wrapped to [-180,180].
        let wrap = |a: f32| {
            let a = a % 360.0;
            if a > 180.0 { a - 360.0 } else if a < -180.0 { a + 360.0 } else { a }
        };
        let dx = wrap(diff.x);
        let dy = wrap(diff.y);
        let dz = wrap(diff.z);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

// ─── Drive pose ───────────────────────────────────────────────────────────────

/// A recorded drive pose and its associated corrective delta per vertex.
#[derive(Clone, Debug)]
pub struct DrivePose {
    /// Human label (e.g. "left_elbow_90deg").
    pub name: String,
    /// The joints and their angles that define this pose.
    pub joints: Vec<JointPose>,
    /// Activation radius in degrees — how close the current pose must be.
    pub radius_deg: f32,
    /// Per-vertex position deltas (corrective shape).
    pub deltas: Vec<VertexDelta>,
}

#[derive(Clone, Debug)]
pub struct VertexDelta {
    pub vertex: VertexKey,
    pub delta: Vec3,
}

impl DrivePose {
    pub fn new(name: impl Into<String>, joints: Vec<JointPose>, radius_deg: f32) -> Self {
        Self { name: name.into(), joints, radius_deg, deltas: Vec::new() }
    }

    /// Set corrective deltas by diffing current mesh from a reference.
    pub fn record_corrective(&mut self, current: &Mesh, reference: &Mesh) {
        self.deltas.clear();
        for (vk, v) in &current.vertices {
            if let Some(ref_v) = reference.vertices.get(vk) {
                let d = v.position - ref_v.position;
                if d.length() > 1e-9 {
                    self.deltas.push(VertexDelta { vertex: vk, delta: d });
                }
            }
        }
    }

    /// Gaussian weight for a given total joint-angle distance.
    pub fn weight(&self, angle_dist: f32) -> f32 {
        let r = self.radius_deg.max(1.0);
        (-(angle_dist * angle_dist) / (r * r)).exp()
    }
}

// ─── PSD solver ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct PsdSolver {
    pub drive_poses: Vec<DrivePose>,
    /// Master blend strength [0, 1].
    pub strength: f32,
}

impl PsdSolver {
    pub fn new(strength: f32) -> Self {
        Self { drive_poses: Vec::new(), strength }
    }

    pub fn add_drive_pose(&mut self, pose: DrivePose) {
        self.drive_poses.push(pose);
    }

    pub fn drive_pose_count(&self) -> usize { self.drive_poses.len() }

    /// Evaluate the PSD and apply corrective deltas to `mesh`.
    /// `current_pose` is the list of joints at the current frame.
    pub fn apply(&self, mesh: &mut Mesh, current_pose: &[JointPose]) {
        if self.drive_poses.is_empty() || self.strength < 1e-9 { return; }

        // Accumulate weighted deltas per vertex.
        let mut accum: std::collections::HashMap<VertexKey, Vec3> =
            std::collections::HashMap::new();
        let mut total_weights: std::collections::HashMap<VertexKey, f32> =
            std::collections::HashMap::new();

        for drive in &self.drive_poses {
            let dist = pose_distance(current_pose, &drive.joints);
            let w = drive.weight(dist);
            if w < 1e-9 { continue; }
            for vd in &drive.deltas {
                *accum.entry(vd.vertex).or_insert(Vec3::ZERO) += vd.delta * w;
                *total_weights.entry(vd.vertex).or_insert(0.0) += w;
            }
        }

        for (vk, weighted_delta) in accum {
            let total_w = total_weights.get(&vk).copied().unwrap_or(0.0);
            if total_w < 1e-9 { continue; }
            let delta = weighted_delta / total_w * self.strength;
            if let Some(v) = mesh.vertices.get_mut(vk) {
                v.position += delta;
            }
        }
        mesh.update_normals();
    }

    /// How many drive poses are within their activation radius for `current_pose`.
    pub fn active_pose_count(&self, current_pose: &[JointPose]) -> usize {
        self.drive_poses.iter().filter(|d| {
            let dist = pose_distance(current_pose, &d.joints);
            d.weight(dist) > 0.01
        }).count()
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Total angular distance between two poses (summed over matching joints).
fn pose_distance(a: &[JointPose], b: &[JointPose]) -> f32 {
    let mut total = 0.0_f32;
    for ja in a {
        if let Some(jb) = b.iter().find(|j| j.name == ja.name) {
            total += ja.angle_distance(jb);
        }
    }
    total
}

impl Mesh {
    /// Shortcut: apply a PSD solver to this mesh for a given pose.
    pub fn apply_psd(&mut self, solver: &PsdSolver, pose: &[JointPose]) {
        solver.apply(self, pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::mesh::VertexKey;

    fn dummy_vk() -> VertexKey {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.vertices.keys().next().unwrap()
    }

    #[test]
    fn test_psd_zero_strength_no_change() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let mut solver = PsdSolver::new(0.0);
        let vk = mesh.vertices.keys().next().unwrap();
        let mut drive = DrivePose::new("test", vec![JointPose::new("elbow", 90.0, 0.0, 0.0)], 45.0);
        drive.deltas.push(VertexDelta { vertex: vk, delta: Vec3::Y * 0.5 });
        solver.add_drive_pose(drive);
        let pose = vec![JointPose::new("elbow", 90.0, 0.0, 0.0)];
        mesh.apply_psd(&solver, &pose);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let max_move = orig.iter().zip(new.iter())
            .map(|(a, b)| (*a - *b).length()).fold(0.0_f32, f32::max);
        assert!(max_move < 1e-6, "zero strength should not move anything");
    }

    #[test]
    fn test_psd_full_strength_at_exact_pose() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let vk = mesh.vertices.keys().next().unwrap();
        let orig_pos = mesh.vertices.get(vk).unwrap().position;
        let correction = Vec3::new(0.1, 0.2, 0.0);
        let mut drive = DrivePose::new("test", vec![JointPose::new("elbow", 90.0, 0.0, 0.0)], 45.0);
        drive.deltas.push(VertexDelta { vertex: vk, delta: correction });
        let mut solver = PsdSolver::new(1.0);
        solver.add_drive_pose(drive);
        let pose = vec![JointPose::new("elbow", 90.0, 0.0, 0.0)];
        mesh.apply_psd(&solver, &pose);
        let new_pos = mesh.vertices.get(vk).unwrap().position;
        // At exact pose, weight = exp(0) = 1.0, so full correction applied.
        assert!((new_pos - orig_pos - correction).length() < 1e-5,
            "exact pose should apply full correction");
    }

    #[test]
    fn test_pose_distance_zero_for_identical() {
        let a = vec![JointPose::new("elbow", 90.0, 0.0, 0.0)];
        let b = vec![JointPose::new("elbow", 90.0, 0.0, 0.0)];
        assert!(pose_distance(&a, &b) < 1e-5, "identical poses should have zero distance");
    }

    #[test]
    fn test_active_pose_count() {
        let vk = dummy_vk();
        let mut solver = PsdSolver::new(1.0);
        let mut d = DrivePose::new("near", vec![JointPose::new("j", 90.0, 0.0, 0.0)], 30.0);
        d.deltas.push(VertexDelta { vertex: vk, delta: Vec3::Y });
        solver.add_drive_pose(d);
        let near_pose = vec![JointPose::new("j", 90.0, 0.0, 0.0)];
        let far_pose = vec![JointPose::new("j", 0.0, 0.0, 0.0)];
        assert_eq!(solver.active_pose_count(&near_pose), 1);
        assert_eq!(solver.active_pose_count(&far_pose), 0);
    }
}
