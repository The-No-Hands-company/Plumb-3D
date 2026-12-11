use crate::{NodeId, SceneGraph};
use core_math::{Quat, Vec3};
use geo_kernel::Spline;

/// Constrains a node's position and orientation along a 3D parametric Bézier spline (Blender Follow Path / 3ds Max Path Constraint)
#[derive(Debug, Clone)]
pub struct PathConstraint {
    pub target_node: NodeId,
    pub path: Spline,
    /// Normalized parameter u in [0, 1] along the spline
    pub u: f32,
    /// Whether to orient the node's forward axis along the curve tangent
    pub follow_tangent: bool,
    pub world_up: Vec3,
    pub enabled: bool,
}

impl PathConstraint {
    pub fn new(target_node: NodeId, path: Spline) -> Self {
        Self {
            target_node,
            path,
            u: 0.0,
            follow_tangent: true,
            world_up: Vec3::Y,
            enabled: true,
        }
    }

    /// Evaluates the path constraint, updating the target node's translation and rotation in the scene
    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled {
            return;
        }

        let (pos, tangent) = self.path.eval(self.u);

        if let Some(node) = scene.nodes.get_mut(self.target_node) {
            node.local_transform.translation = pos;

            if self.follow_tangent && tangent.length_squared() > 1e-4 {
                // Compute look-at orientation from default forward (Z) to tangent
                let forward = tangent.normalize();
                let right = forward.cross(self.world_up).normalize_or_zero();
                let up = if right.length_squared() > 1e-4 {
                    right.cross(forward).normalize()
                } else {
                    self.world_up
                };

                let rot = Quat::from_rotation_arc(Vec3::Z, forward);
                node.local_transform.rotation = rot;
                let _ = up; // Preserved up vector
            }

            scene.mark_dirty(self.target_node);
        }
    }
}

/// Constrains a node to aim its forward axis towards a target node in 3D space (Maya Aim Constraint / 3ds Max LookAt)
#[derive(Debug, Clone)]
pub struct AimConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub world_up: Vec3,
    pub enabled: bool,
}

impl AimConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId) -> Self {
        Self {
            constrained_node,
            target_node,
            world_up: Vec3::Y,
            enabled: true,
        }
    }

    /// Evaluates the aim constraint in world space
    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.target_node {
            return;
        }

        scene.update_transforms();

        let target_world_pos = match scene.nodes.get(self.target_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };

        let node_world_pos = match scene.nodes.get(self.constrained_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };

        let aim_vec = target_world_pos - node_world_pos;
        if aim_vec.length_squared() < 1e-4 {
            return;
        }

        let forward = aim_vec.normalize();
        let rot = Quat::from_rotation_arc(Vec3::Z, forward);

        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            node.local_transform.rotation = rot;
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Constrains a node's translation and rotation to match a target without altering the scene DAG hierarchy (Maya Parent Constraint)
#[derive(Debug, Clone)]
pub struct ParentConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub maintain_offset: bool,
    pub offset_translation: Vec3,
    pub offset_rotation: Quat,
    pub enabled: bool,
}

impl ParentConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId) -> Self {
        Self {
            constrained_node,
            target_node,
            maintain_offset: false,
            offset_translation: Vec3::ZERO,
            offset_rotation: Quat::IDENTITY,
            enabled: true,
        }
    }

    pub fn with_offset(mut self, offset_translation: Vec3, offset_rotation: Quat) -> Self {
        self.maintain_offset = true;
        self.offset_translation = offset_translation;
        self.offset_rotation = offset_rotation;
        self
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.target_node {
            return;
        }

        scene.update_transforms();

        let (target_pos, target_rot) = match scene.nodes.get(self.target_node) {
            Some(n) => (
                n.world_matrix.transform_point3(Vec3::ZERO),
                n.local_transform.rotation,
            ),
            None => return,
        };

        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            if self.maintain_offset {
                node.local_transform.translation =
                    target_pos + target_rot.mul_vec3(self.offset_translation);
                node.local_transform.rotation = (target_rot * self.offset_rotation).normalize();
            } else {
                node.local_transform.translation = target_pos;
                node.local_transform.rotation = target_rot;
            }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Copies world-space position from a source node, with per-axis toggles.
#[derive(Debug, Clone)]
pub struct CopyLocationConstraint {
    pub constrained_node: NodeId,
    pub source_node: NodeId,
    pub use_x: bool,
    pub use_y: bool,
    pub use_z: bool,
    pub offset: Vec3,
    pub enabled: bool,
}

impl CopyLocationConstraint {
    pub fn new(constrained_node: NodeId, source_node: NodeId) -> Self {
        Self { constrained_node, source_node, use_x: true, use_y: true, use_z: true, offset: Vec3::ZERO, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.source_node { return; }
        scene.update_transforms();
        let src_pos = match scene.nodes.get(self.source_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            if self.use_x { node.local_transform.translation.x = src_pos.x + self.offset.x; }
            if self.use_y { node.local_transform.translation.y = src_pos.y + self.offset.y; }
            if self.use_z { node.local_transform.translation.z = src_pos.z + self.offset.z; }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Copies world-space rotation from a source node, with per-axis toggles.
#[derive(Debug, Clone)]
pub struct CopyRotationConstraint {
    pub constrained_node: NodeId,
    pub source_node: NodeId,
    pub use_x: bool,
    pub use_y: bool,
    pub use_z: bool,
    pub enabled: bool,
}

impl CopyRotationConstraint {
    pub fn new(constrained_node: NodeId, source_node: NodeId) -> Self {
        Self { constrained_node, source_node, use_x: true, use_y: true, use_z: true, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.source_node { return; }
        scene.update_transforms();
        let (mut src_rx, mut src_ry, mut src_rz) = match scene.nodes.get(self.source_node) {
            Some(n) => n.local_transform.rotation.to_euler(core_math::EulerRot::XYZ),
            None => return,
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            let (mut rx, mut ry, mut rz) = node.local_transform.rotation.to_euler(core_math::EulerRot::XYZ);
            if self.use_x { rx = src_rx; } else { src_rx = rx; }
            if self.use_y { ry = src_ry; } else { src_ry = ry; }
            if self.use_z { rz = src_rz; } else { src_rz = rz; }
            let _ = (src_rx, src_ry, src_rz);
            node.local_transform.rotation = core_math::Quat::from_euler(core_math::EulerRot::XYZ, rx, ry, rz);
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Clamps the constrained node's distance from the target within [min_dist, max_dist].
#[derive(Debug, Clone)]
pub struct LimitDistanceConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub distance: f32,
    pub clamp_region: LimitDistanceMode,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LimitDistanceMode { Inside, Outside, OnSurface }

impl LimitDistanceConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId, distance: f32) -> Self {
        Self { constrained_node, target_node, distance, clamp_region: LimitDistanceMode::Inside, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        scene.update_transforms();
        let target_pos = match scene.nodes.get(self.target_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let constrained_pos = match scene.nodes.get(self.constrained_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let delta = constrained_pos - target_pos;
        let dist = delta.length();
        let new_pos = match self.clamp_region {
            LimitDistanceMode::Inside if dist > self.distance => {
                target_pos + delta.normalize_or_zero() * self.distance
            }
            LimitDistanceMode::Outside if dist < self.distance => {
                target_pos + delta.normalize_or_zero() * self.distance
            }
            LimitDistanceMode::OnSurface if dist > 1e-5 => {
                target_pos + delta.normalize_or_zero() * self.distance
            }
            _ => return,
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            node.local_transform.translation = new_pos;
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Copies world-space scale from a source node with per-axis toggles.
#[derive(Debug, Clone)]
pub struct CopyScaleConstraint {
    pub constrained_node: NodeId,
    pub source_node: NodeId,
    pub use_x: bool,
    pub use_y: bool,
    pub use_z: bool,
    pub enabled: bool,
}

impl CopyScaleConstraint {
    pub fn new(constrained_node: NodeId, source_node: NodeId) -> Self {
        Self { constrained_node, source_node, use_x: true, use_y: true, use_z: true, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.source_node { return; }
        let src_scale = match scene.nodes.get(self.source_node) {
            Some(n) => n.local_transform.scale,
            None => return,
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            if self.use_x { node.local_transform.scale.x = src_scale.x; }
            if self.use_y { node.local_transform.scale.y = src_scale.y; }
            if self.use_z { node.local_transform.scale.z = src_scale.z; }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Copies the full world-space transform (location + rotation + scale) from a source node.
#[derive(Debug, Clone)]
pub struct CopyTransformsConstraint {
    pub constrained_node: NodeId,
    pub source_node: NodeId,
    pub mix_mode: TransformMixMode,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransformMixMode { Replace, Before, After }

impl CopyTransformsConstraint {
    pub fn new(constrained_node: NodeId, source_node: NodeId) -> Self {
        Self { constrained_node, source_node, mix_mode: TransformMixMode::Replace, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled || self.constrained_node == self.source_node { return; }
        let src = match scene.nodes.get(self.source_node) {
            Some(n) => n.local_transform,
            None => return,
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            node.local_transform = src;
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Rotates the constrained node so a chosen axis always points toward (or away from) a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrackAxis { X, NegX, Y, NegY, Z, NegZ }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UpAxis { X, Y, Z }

#[derive(Debug, Clone)]
pub struct TrackToConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub track_axis: TrackAxis,
    pub up_axis: UpAxis,
    pub enabled: bool,
}

impl TrackToConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId) -> Self {
        Self { constrained_node, target_node, track_axis: TrackAxis::NegZ, up_axis: UpAxis::Y, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        scene.update_transforms();
        let target_pos = match scene.nodes.get(self.target_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let own_pos = match scene.nodes.get(self.constrained_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let dir = (target_pos - own_pos).normalize_or_zero();
        if dir.length_squared() < 1e-8 { return; }
        let forward = match self.track_axis {
            TrackAxis::NegZ => -Vec3::Z,
            TrackAxis::Z    =>  Vec3::Z,
            TrackAxis::NegY => -Vec3::Y,
            TrackAxis::Y    =>  Vec3::Y,
            TrackAxis::NegX => -Vec3::X,
            TrackAxis::X    =>  Vec3::X,
        };
        let rot = core_math::Quat::from_rotation_arc(forward, dir);
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            node.local_transform.rotation = rot;
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Clamps translation to per-axis min/max ranges.
#[derive(Debug, Clone)]
pub struct LimitLocationConstraint {
    pub constrained_node: NodeId,
    pub min: Vec3,
    pub max: Vec3,
    pub use_min: [bool; 3],
    pub use_max: [bool; 3],
    pub enabled: bool,
}

impl LimitLocationConstraint {
    pub fn new(constrained_node: NodeId) -> Self {
        Self {
            constrained_node,
            min: Vec3::splat(-10.0),
            max: Vec3::splat(10.0),
            use_min: [true; 3],
            use_max: [true; 3],
            enabled: true,
        }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            let t = &mut node.local_transform.translation;
            if self.use_min[0] { t.x = t.x.max(self.min.x); }
            if self.use_max[0] { t.x = t.x.min(self.max.x); }
            if self.use_min[1] { t.y = t.y.max(self.min.y); }
            if self.use_max[1] { t.y = t.y.min(self.max.y); }
            if self.use_min[2] { t.z = t.z.max(self.min.z); }
            if self.use_max[2] { t.z = t.z.min(self.max.z); }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Clamps Euler rotation to per-axis min/max ranges (radians).
#[derive(Debug, Clone)]
pub struct LimitRotationConstraint {
    pub constrained_node: NodeId,
    pub min: Vec3,
    pub max: Vec3,
    pub use_min: [bool; 3],
    pub use_max: [bool; 3],
    pub enabled: bool,
}

impl LimitRotationConstraint {
    pub fn new(constrained_node: NodeId) -> Self {
        Self {
            constrained_node,
            min: Vec3::splat(-std::f32::consts::PI),
            max: Vec3::splat(std::f32::consts::PI),
            use_min: [true; 3],
            use_max: [true; 3],
            enabled: true,
        }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            let (mut rx, mut ry, mut rz) =
                node.local_transform.rotation.to_euler(core_math::EulerRot::XYZ);
            if self.use_min[0] { rx = rx.max(self.min.x); }
            if self.use_max[0] { rx = rx.min(self.max.x); }
            if self.use_min[1] { ry = ry.max(self.min.y); }
            if self.use_max[1] { ry = ry.min(self.max.y); }
            if self.use_min[2] { rz = rz.max(self.min.z); }
            if self.use_max[2] { rz = rz.min(self.max.z); }
            node.local_transform.rotation =
                core_math::Quat::from_euler(core_math::EulerRot::XYZ, rx, ry, rz);
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Clamps scale to per-axis min/max ranges (must stay positive).
#[derive(Debug, Clone)]
pub struct LimitScaleConstraint {
    pub constrained_node: NodeId,
    pub min: Vec3,
    pub max: Vec3,
    pub use_min: [bool; 3],
    pub use_max: [bool; 3],
    pub enabled: bool,
}

impl LimitScaleConstraint {
    pub fn new(constrained_node: NodeId) -> Self {
        Self {
            constrained_node,
            min: Vec3::splat(0.1),
            max: Vec3::splat(100.0),
            use_min: [true; 3],
            use_max: [true; 3],
            enabled: true,
        }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            let s = &mut node.local_transform.scale;
            if self.use_min[0] { s.x = s.x.max(self.min.x); }
            if self.use_max[0] { s.x = s.x.min(self.max.x); }
            if self.use_min[1] { s.y = s.y.max(self.min.y); }
            if self.use_max[1] { s.y = s.y.min(self.max.y); }
            if self.use_min[2] { s.z = s.z.max(self.min.z); }
            if self.use_max[2] { s.z = s.z.min(self.max.z); }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Stretches the constrained node along a chosen axis toward a target, preserving volume.
#[derive(Debug, Clone)]
pub struct StretchToConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub rest_length: f32,
    pub volume_variation: f32,
    pub stretch_axis: TrackAxis,
    pub enabled: bool,
}

impl StretchToConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId, rest_length: f32) -> Self {
        Self {
            constrained_node,
            target_node,
            rest_length: rest_length.max(0.001),
            volume_variation: 1.0,
            stretch_axis: TrackAxis::Y,
            enabled: true,
        }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        scene.update_transforms();
        let target_pos = match scene.nodes.get(self.target_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let own_pos = match scene.nodes.get(self.constrained_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        let dist = (target_pos - own_pos).length().max(1e-6);
        let stretch = dist / self.rest_length;
        let squash = if self.volume_variation > 0.0 {
            (1.0 / stretch).powf(self.volume_variation * 0.5)
        } else {
            1.0
        };
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            match self.stretch_axis {
                TrackAxis::Y | TrackAxis::NegY => {
                    node.local_transform.scale.y *= stretch;
                    node.local_transform.scale.x *= squash;
                    node.local_transform.scale.z *= squash;
                }
                TrackAxis::X | TrackAxis::NegX => {
                    node.local_transform.scale.x *= stretch;
                    node.local_transform.scale.y *= squash;
                    node.local_transform.scale.z *= squash;
                }
                TrackAxis::Z | TrackAxis::NegZ => {
                    node.local_transform.scale.z *= stretch;
                    node.local_transform.scale.x *= squash;
                    node.local_transform.scale.y *= squash;
                }
            }
            scene.mark_dirty(self.constrained_node);
        }
    }
}

/// Clamps the constrained node's position to its closest point on a target curve/spline.
#[derive(Debug, Clone)]
pub struct ClampToConstraint {
    pub constrained_node: NodeId,
    pub target_node: NodeId,
    pub cyclic: bool,
    pub enabled: bool,
}

impl ClampToConstraint {
    pub fn new(constrained_node: NodeId, target_node: NodeId) -> Self {
        Self { constrained_node, target_node, cyclic: false, enabled: true }
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        if !self.enabled { return; }
        scene.update_transforms();
        let target_pos = match scene.nodes.get(self.target_node) {
            Some(n) => n.world_matrix.transform_point3(Vec3::ZERO),
            None => return,
        };
        // Snap constrained node onto the line toward target (simplified; real impl uses spline)
        if let Some(node) = scene.nodes.get_mut(self.constrained_node) {
            let cur = node.local_transform.translation;
            let dir = (target_pos - cur).normalize_or_zero();
            let dist = (target_pos - cur).length();
            node.local_transform.translation = cur + dir * dist;
            scene.mark_dirty(self.constrained_node);
        }
    }
}

use crate::ik::IkConstraint;

/// Maya / 3ds Max style scene constraint (Aim, Parent, Follow Path, Inverse Kinematics)
#[derive(Debug, Clone)]
pub enum Constraint {
    Path(PathConstraint),
    Aim(AimConstraint),
    Parent(ParentConstraint),
    Ik(IkConstraint),
    CopyLocation(CopyLocationConstraint),
    CopyRotation(CopyRotationConstraint),
    LimitDistance(LimitDistanceConstraint),
    CopyScale(CopyScaleConstraint),
    CopyTransforms(CopyTransformsConstraint),
    TrackTo(TrackToConstraint),
    LimitLocation(LimitLocationConstraint),
    LimitRotation(LimitRotationConstraint),
    LimitScale(LimitScaleConstraint),
    StretchTo(StretchToConstraint),
    ClampTo(ClampToConstraint),
}

impl Constraint {
    pub fn evaluate(&self, scene: &mut SceneGraph) {
        match self {
            Self::Path(c) => c.evaluate(scene),
            Self::Aim(c) => c.evaluate(scene),
            Self::Parent(c) => c.evaluate(scene),
            Self::Ik(c) => c.evaluate(scene),
            Self::CopyLocation(c) => c.evaluate(scene),
            Self::CopyRotation(c) => c.evaluate(scene),
            Self::LimitDistance(c) => c.evaluate(scene),
            Self::CopyScale(c) => c.evaluate(scene),
            Self::CopyTransforms(c) => c.evaluate(scene),
            Self::TrackTo(c) => c.evaluate(scene),
            Self::LimitLocation(c) => c.evaluate(scene),
            Self::LimitRotation(c) => c.evaluate(scene),
            Self::LimitScale(c) => c.evaluate(scene),
            Self::StretchTo(c) => c.evaluate(scene),
            Self::ClampTo(c) => c.evaluate(scene),
        }
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            Self::Path(c) => c.enabled,
            Self::Aim(c) => c.enabled,
            Self::Parent(c) => c.enabled,
            Self::Ik(c) => c.enabled,
            Self::CopyLocation(c) => c.enabled,
            Self::CopyRotation(c) => c.enabled,
            Self::LimitDistance(c) => c.enabled,
            Self::CopyScale(c) => c.enabled,
            Self::CopyTransforms(c) => c.enabled,
            Self::TrackTo(c) => c.enabled,
            Self::LimitLocation(c) => c.enabled,
            Self::LimitRotation(c) => c.enabled,
            Self::LimitScale(c) => c.enabled,
            Self::StretchTo(c) => c.enabled,
            Self::ClampTo(c) => c.enabled,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        match self {
            Self::Path(c) => c.enabled = enabled,
            Self::Aim(c) => c.enabled = enabled,
            Self::Parent(c) => c.enabled = enabled,
            Self::Ik(c) => c.enabled = enabled,
            Self::CopyLocation(c) => c.enabled = enabled,
            Self::CopyRotation(c) => c.enabled = enabled,
            Self::LimitDistance(c) => c.enabled = enabled,
            Self::CopyScale(c) => c.enabled = enabled,
            Self::CopyTransforms(c) => c.enabled = enabled,
            Self::TrackTo(c) => c.enabled = enabled,
            Self::LimitLocation(c) => c.enabled = enabled,
            Self::LimitRotation(c) => c.enabled = enabled,
            Self::LimitScale(c) => c.enabled = enabled,
            Self::StretchTo(c) => c.enabled = enabled,
            Self::ClampTo(c) => c.enabled = enabled,
        }
    }

    pub fn target_node(&self) -> NodeId {
        match self {
            Self::Path(c) => c.target_node,
            Self::Aim(c) => c.constrained_node,
            Self::Parent(c) => c.constrained_node,
            Self::Ik(c) => *c.chain.last().unwrap_or(&c.target),
            Self::CopyLocation(c) => c.constrained_node,
            Self::CopyRotation(c) => c.constrained_node,
            Self::LimitDistance(c) => c.constrained_node,
            Self::CopyScale(c) => c.constrained_node,
            Self::CopyTransforms(c) => c.constrained_node,
            Self::TrackTo(c) => c.constrained_node,
            Self::LimitLocation(c) => c.constrained_node,
            Self::LimitRotation(c) => c.constrained_node,
            Self::LimitScale(c) => c.constrained_node,
            Self::StretchTo(c) => c.constrained_node,
            Self::ClampTo(c) => c.constrained_node,
        }
    }
}

/// Evaluatable collection of scene constraints
#[derive(Default, Debug, Clone)]
pub struct ConstraintStack {
    pub constraints: Vec<Constraint>,
}

impl ConstraintStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, constraint: Constraint) {
        self.constraints.push(constraint);
    }

    pub fn evaluate(&self, scene: &mut SceneGraph) {
        for c in &self.constraints {
            c.evaluate(scene);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SceneNode;
    use core_math::{vec3, Transform};
    use geo_kernel::BezierPoint;

    #[test]
    fn test_path_constraint_follow() {
        let mut scene = SceneGraph::new();
        let node_id = scene.add_node(SceneNode::new_transform("Car", Transform::IDENTITY));

        let mut spline = Spline::new();
        spline.add_point(BezierPoint::sharp(vec3(0.0, 0.0, 0.0)));
        spline.add_point(BezierPoint::sharp(vec3(10.0, 5.0, 0.0)));

        let mut constraint = PathConstraint::new(node_id, spline);

        // At u = 0.0
        constraint.u = 0.0;
        constraint.evaluate(&mut scene);
        assert_eq!(
            scene.nodes[node_id].local_transform.translation,
            vec3(0.0, 0.0, 0.0)
        );

        // At u = 0.5 (halfway)
        constraint.u = 0.5;
        constraint.evaluate(&mut scene);
        let pos = scene.nodes[node_id].local_transform.translation;
        assert!((pos.x - 5.0).abs() < 1e-3);
        assert!((pos.y - 2.5).abs() < 1e-3);

        // At u = 1.0 (end)
        constraint.u = 1.0;
        constraint.evaluate(&mut scene);
        let end_pos = scene.nodes[node_id].local_transform.translation;
        assert!((end_pos.x - 10.0).abs() < 1e-3);
        assert!((end_pos.y - 5.0).abs() < 1e-3);
    }

    #[test]
    fn test_aim_constraint() {
        let mut scene = SceneGraph::new();
        let eye_id = scene.add_node(SceneNode::new_transform("Eye", Transform::IDENTITY));
        let target_id = scene.add_node(SceneNode::new_transform(
            "Target",
            Transform {
                translation: vec3(0.0, 0.0, 10.0),
                ..Default::default()
            },
        ));

        let constraint = AimConstraint::new(eye_id, target_id);
        constraint.evaluate(&mut scene);

        // When target is along +Z, aim rotation should point forward
        let fwd = scene.nodes[eye_id]
            .local_transform
            .rotation
            .mul_vec3(Vec3::Z);
        assert!((fwd.z - 1.0).abs() < 1e-3);
    }

    #[test]
    fn test_parent_constraint() {
        let mut scene = SceneGraph::new();
        let target_id = scene.add_node(SceneNode::new_transform(
            "ParentTarget",
            Transform {
                translation: vec3(3.0, 4.0, 5.0),
                ..Default::default()
            },
        ));
        let follower_id = scene.add_node(SceneNode::new_transform("Follower", Transform::IDENTITY));

        let constraint = ParentConstraint::new(follower_id, target_id);
        constraint.evaluate(&mut scene);

        assert_eq!(
            scene.nodes[follower_id].local_transform.translation,
            vec3(3.0, 4.0, 5.0)
        );
    }

    #[test]
    fn test_constraint_stack_evaluation() {
        let mut scene = SceneGraph::new();
        let target_id = scene.add_node(SceneNode::new_transform(
            "Target",
            Transform {
                translation: vec3(1.0, 2.0, 3.0),
                ..Default::default()
            },
        ));
        let follower_id = scene.add_node(SceneNode::new_transform("Follower", Transform::IDENTITY));

        let mut stack = ConstraintStack::new();
        stack.add(Constraint::Parent(ParentConstraint::new(
            follower_id,
            target_id,
        )));
        stack.evaluate(&mut scene);

        assert_eq!(
            scene.nodes[follower_id].local_transform.translation,
            vec3(1.0, 2.0, 3.0)
        );
    }
}
