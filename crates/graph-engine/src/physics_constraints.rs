use core_math::Vec3;
use serde::{Deserialize, Serialize};

// ── Constraint kinds ──────────────────────────────────────────────────────────

/// Joint constraint types for rigid body simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RbConstraintKind {
    /// Ball-and-socket: 3 DOF rotation, 0 DOF translation.
    #[default]
    BallSocket,
    /// Hinge: 1 DOF rotation around a single axis.
    Hinge,
    /// Prismatic slider: 1 DOF translation along a single axis.
    Slider,
    /// Cone twist: limited rotation, 0 DOF translation (shoulder joint).
    ConeTwist,
    /// All 6 DOF frozen — no relative motion.
    Fixed,
    /// Generic 6-DOF spring/motor constraint (most flexible).
    Generic6Dof,
}

impl RbConstraintKind {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::BallSocket  => "Ball & Socket",
            Self::Hinge       => "Hinge",
            Self::Slider      => "Slider",
            Self::ConeTwist   => "Cone Twist",
            Self::Fixed       => "Fixed",
            Self::Generic6Dof => "Generic 6-DOF",
        }
    }
}

// ── Hinge axis ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HingeAxis { #[default] X, Y, Z, Custom }

// ── Limit ranges ─────────────────────────────────────────────────────────────

/// Angular limit in radians [min, max]. `None` = unlimited.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AngularLimit {
    pub min: f32,
    pub max: f32,
    pub softness: f32,
    pub restitution: f32,
}

impl Default for AngularLimit {
    fn default() -> Self {
        Self { min: -std::f32::consts::FRAC_PI_2, max: std::f32::consts::FRAC_PI_2, softness: 0.9, restitution: 0.0 }
    }
}

/// Linear (translation) limit in metres.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LinearLimit {
    pub min: f32,
    pub max: f32,
}

impl Default for LinearLimit {
    fn default() -> Self { Self { min: -1.0, max: 1.0 } }
}

// ── Spring/motor parameters ───────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct SpringParams {
    pub enabled: bool,
    pub stiffness: f32,
    pub damping: f32,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct MotorParams {
    pub enabled: bool,
    pub target_velocity: f32,
    pub max_force: f32,
}

// ── RigidBodyConstraint ───────────────────────────────────────────────────────

/// A joint/constraint between two rigid bodies (or one body and world).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigidBodyConstraint {
    /// Identifier within the physics world.
    pub id: u64,
    pub kind: RbConstraintKind,
    /// NodeId (or object ID) of the first body. None = world anchor.
    pub body_a: Option<u64>,
    /// NodeId of the second body.
    pub body_b: u64,
    /// Pivot point in body-A local space.
    pub pivot_a: Vec3,
    /// Pivot point in body-B local space.
    pub pivot_b: Vec3,
    /// Hinge/slider axis in body-A local space.
    pub axis_a: Vec3,
    /// Whether the bodies' collision should be disabled between the pair.
    pub disable_collision: bool,
    /// Breaking impulse threshold (0 = unbreakable).
    pub breaking_threshold: f32,
    // ── Limits ──────────────────────────────────────────────────────────────
    pub angular_limit_x: Option<AngularLimit>,
    pub angular_limit_y: Option<AngularLimit>,
    pub angular_limit_z: Option<AngularLimit>,
    pub linear_limit_x: Option<LinearLimit>,
    pub linear_limit_y: Option<LinearLimit>,
    pub linear_limit_z: Option<LinearLimit>,
    // ── Springs ─────────────────────────────────────────────────────────────
    pub spring_x: SpringParams,
    pub spring_y: SpringParams,
    pub spring_z: SpringParams,
    // ── Motors ──────────────────────────────────────────────────────────────
    pub motor_x: MotorParams,
    pub motor_y: MotorParams,
    pub motor_z: MotorParams,
}

impl RigidBodyConstraint {
    #[must_use]
    pub fn new_ball_socket(id: u64, body_a: Option<u64>, body_b: u64, pivot: Vec3) -> Self {
        Self {
            id,
            kind: RbConstraintKind::BallSocket,
            body_a,
            body_b,
            pivot_a: pivot,
            pivot_b: pivot,
            axis_a: Vec3::Y,
            disable_collision: true,
            breaking_threshold: 0.0,
            angular_limit_x: None,
            angular_limit_y: None,
            angular_limit_z: None,
            linear_limit_x: None,
            linear_limit_y: None,
            linear_limit_z: None,
            spring_x: SpringParams::default(),
            spring_y: SpringParams::default(),
            spring_z: SpringParams::default(),
            motor_x: MotorParams::default(),
            motor_y: MotorParams::default(),
            motor_z: MotorParams::default(),
        }
    }

    #[must_use]
    pub fn new_hinge(id: u64, body_a: Option<u64>, body_b: u64, pivot: Vec3, axis: Vec3, limit: AngularLimit) -> Self {
        Self {
            id,
            kind: RbConstraintKind::Hinge,
            body_a,
            body_b,
            pivot_a: pivot,
            pivot_b: pivot,
            axis_a: axis,
            angular_limit_z: Some(limit),
            disable_collision: true,
            breaking_threshold: 0.0,
            angular_limit_x: None,
            angular_limit_y: None,
            linear_limit_x: None,
            linear_limit_y: None,
            linear_limit_z: None,
            spring_x: SpringParams::default(),
            spring_y: SpringParams::default(),
            spring_z: SpringParams::default(),
            motor_x: MotorParams::default(),
            motor_y: MotorParams::default(),
            motor_z: MotorParams::default(),
        }
    }

    #[must_use]
    pub fn new_fixed(id: u64, body_a: Option<u64>, body_b: u64, pivot: Vec3) -> Self {
        let mut c = Self::new_ball_socket(id, body_a, body_b, pivot);
        c.kind = RbConstraintKind::Fixed;
        c.angular_limit_x = Some(AngularLimit { min: 0.0, max: 0.0, ..Default::default() });
        c.angular_limit_y = Some(AngularLimit { min: 0.0, max: 0.0, ..Default::default() });
        c.angular_limit_z = Some(AngularLimit { min: 0.0, max: 0.0, ..Default::default() });
        c
    }
}

// ── ConstraintRegistry ────────────────────────────────────────────────────────

/// Stores all constraints for a physics scene.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConstraintRegistry {
    pub constraints: Vec<RigidBodyConstraint>,
    next_id: u64,
}

impl ConstraintRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, mut constraint: RigidBodyConstraint) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        constraint.id = id;
        self.constraints.push(constraint);
        id
    }

    pub fn remove(&mut self, id: u64) {
        self.constraints.retain(|c| c.id != id);
    }

    #[must_use]
    pub fn get(&self, id: u64) -> Option<&RigidBodyConstraint> {
        self.constraints.iter().find(|c| c.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut RigidBodyConstraint> {
        self.constraints.iter_mut().find(|c| c.id == id)
    }

    #[must_use]
    pub fn constraints_for_body(&self, body_id: u64) -> Vec<&RigidBodyConstraint> {
        self.constraints
            .iter()
            .filter(|c| c.body_b == body_id || c.body_a == Some(body_id))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constraint_registry_add_remove() {
        let mut reg = ConstraintRegistry::new();
        let c = RigidBodyConstraint::new_ball_socket(0, None, 42, Vec3::ZERO);
        let id = reg.add(c);
        assert!(reg.get(id).is_some());
        reg.remove(id);
        assert!(reg.get(id).is_none());
    }

    #[test]
    fn test_constraints_for_body() {
        let mut reg = ConstraintRegistry::new();
        reg.add(RigidBodyConstraint::new_fixed(0, Some(1), 2, Vec3::ZERO));
        reg.add(RigidBodyConstraint::new_ball_socket(0, None, 3, Vec3::ZERO));
        let found = reg.constraints_for_body(2);
        assert_eq!(found.len(), 1);
    }
}
