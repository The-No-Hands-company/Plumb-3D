//! Pose Library — capture, store, and blend armature poses.
//!
//! A `PoseSnapshot` captures the current transforms of all named bones.
//! `PoseLibrary` stores an ordered list of snapshots with preview tints.
//! `blend_poses` performs per-bone linear interpolation so animators can
//! mix stored reference poses in the inspector.

use std::collections::HashMap;

/// Per-bone transform as stored in a pose snapshot.
#[derive(Debug, Clone)]
pub struct PoseTransform {
    pub location: [f32; 3],
    /// Unit quaternion [x, y, z, w].
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for PoseTransform {
    fn default() -> Self {
        Self {
            location: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl PoseTransform {
    pub fn new(location: [f32; 3], rotation: [f32; 4], scale: [f32; 3]) -> Self {
        Self { location, rotation, scale }
    }

    /// Linear interpolation for location and scale; spherical linear for rotation.
    #[must_use]
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            location: lerp3(self.location, other.location, t),
            rotation: slerp(self.rotation, other.rotation, t),
            scale: lerp3(self.scale, other.scale, t),
        }
    }
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    // Ensure shortest-arc rotation.
    let b = if dot < 0.0 { dot = -dot; [-b[0], -b[1], -b[2], -b[3]] } else { b };
    if dot > 0.9995 {
        // Numerically stable linear blend for nearly parallel quaternions.
        let r = [
            a[0] + t * (b[0] - a[0]),
            a[1] + t * (b[1] - a[1]),
            a[2] + t * (b[2] - a[2]),
            a[3] + t * (b[3] - a[3]),
        ];
        return normalize_quat(r);
    }
    let theta_0 = dot.acos();
    let theta = theta_0 * t;
    let sin_theta = theta.sin();
    let sin_theta_0 = theta_0.sin();
    let s0 = (theta_0 - theta).sin() / sin_theta_0;
    let s1 = sin_theta / sin_theta_0;
    [
        s0 * a[0] + s1 * b[0],
        s0 * a[1] + s1 * b[1],
        s0 * a[2] + s1 * b[2],
        s0 * a[3] + s1 * b[3],
    ]
}

fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-8);
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// A named snapshot of an armature's bone transforms.
#[derive(Debug, Clone)]
pub struct PoseSnapshot {
    pub name: String,
    /// Maps bone name → transform at capture time.
    pub bone_transforms: HashMap<String, PoseTransform>,
    /// A preview tint color shown in the library grid [r, g, b, a].
    pub thumbnail_color: [f32; 4],
}

impl PoseSnapshot {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            bone_transforms: HashMap::new(),
            thumbnail_color: [0.4, 0.6, 1.0, 1.0],
        }
    }

    pub fn set_bone(&mut self, bone: impl Into<String>, transform: PoseTransform) {
        self.bone_transforms.insert(bone.into(), transform);
    }

    pub fn get_bone(&self, bone: &str) -> Option<&PoseTransform> {
        self.bone_transforms.get(bone)
    }

    #[must_use]
    pub fn bone_count(&self) -> usize {
        self.bone_transforms.len()
    }
}

/// Named collection of pose snapshots.
#[derive(Debug, Clone, Default)]
pub struct PoseLibrary {
    pub name: String,
    pub poses: Vec<PoseSnapshot>,
    pub active: Option<usize>,
}

impl PoseLibrary {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), poses: Vec::new(), active: None }
    }

    pub fn add_pose(&mut self, snapshot: PoseSnapshot) -> usize {
        self.poses.push(snapshot);
        let idx = self.poses.len() - 1;
        self.active = Some(idx);
        idx
    }

    pub fn remove_pose(&mut self, idx: usize) {
        if idx < self.poses.len() {
            self.poses.remove(idx);
            self.active = self.active.and_then(|a| {
                if a >= self.poses.len() { self.poses.len().checked_sub(1) } else { Some(a) }
            });
        }
    }

    #[must_use]
    pub fn get_active(&self) -> Option<&PoseSnapshot> {
        self.active.and_then(|i| self.poses.get(i))
    }

    /// Blend two stored poses by name. Returns `None` if either pose is not found.
    #[must_use]
    pub fn blend_poses(&self, name_a: &str, name_b: &str, t: f32) -> Option<PoseSnapshot> {
        let a = self.poses.iter().find(|p| p.name == name_a)?;
        let b = self.poses.iter().find(|p| p.name == name_b)?;
        Some(blend_snapshots(a, b, t))
    }

    /// Blend active pose with any pose at index `other_idx` by factor t.
    #[must_use]
    pub fn blend_active_with(&self, other_idx: usize, t: f32) -> Option<PoseSnapshot> {
        let active = self.get_active()?;
        let other = self.poses.get(other_idx)?;
        Some(blend_snapshots(active, other, t))
    }
}

/// Per-bone lerp/slerp blend between two pose snapshots.
#[must_use]
pub fn blend_snapshots(a: &PoseSnapshot, b: &PoseSnapshot, t: f32) -> PoseSnapshot {
    let t = t.clamp(0.0, 1.0);
    let mut result = PoseSnapshot::new(format!("Blend({}, {}, {:.2})", a.name, b.name, t));
    for (bone, ta) in &a.bone_transforms {
        let blended = if let Some(tb) = b.bone_transforms.get(bone) {
            ta.lerp(tb, t)
        } else {
            ta.clone()
        };
        result.bone_transforms.insert(bone.clone(), blended);
    }
    for (bone, tb) in &b.bone_transforms {
        if !a.bone_transforms.contains_key(bone) {
            result.bone_transforms.insert(bone.clone(), tb.clone());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slerp_identity_at_extremes() {
        let a = [0.0_f32, 0.0, 0.0, 1.0];
        let b = [0.0_f32, 0.707, 0.0, 0.707];
        let r0 = slerp(a, b, 0.0);
        assert!((r0[3] - 1.0).abs() < 1e-4, "t=0 should return a");
        let r1 = slerp(a, b, 1.0);
        assert!((r1[3] - 0.707).abs() < 0.01, "t=1 should return b");
    }

    #[test]
    fn test_blend_snapshots_interpolates_location() {
        let mut a = PoseSnapshot::new("A");
        a.set_bone("Root", PoseTransform { location: [0.0, 0.0, 0.0], ..Default::default() });
        let mut b = PoseSnapshot::new("B");
        b.set_bone("Root", PoseTransform { location: [2.0, 0.0, 0.0], ..Default::default() });
        let mid = blend_snapshots(&a, &b, 0.5);
        let loc = mid.bone_transforms["Root"].location;
        assert!((loc[0] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_pose_library_add_remove() {
        let mut lib = PoseLibrary::new("Test");
        lib.add_pose(PoseSnapshot::new("Idle"));
        lib.add_pose(PoseSnapshot::new("Walk"));
        assert_eq!(lib.poses.len(), 2);
        lib.remove_pose(0);
        assert_eq!(lib.poses.len(), 1);
        assert_eq!(lib.poses[0].name, "Walk");
    }
}
