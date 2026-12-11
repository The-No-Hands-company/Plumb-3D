//! Secondary motion simulation for armature bones: critically-damped spring/damper.
//!
//! Each bone with dynamics enabled tracks a simulated "tip" position that lags behind
//! the animated tip using a spring-damper, producing follow-through, overlapping action,
//! and jiggle. The simulation runs in world space and is applied as an additive offset
//! on top of the base pose.

use core_math::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DampingMode {
    Spring,
    Inertia,
    Rubber,
}

/// Per-bone dynamics parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoneDynamicsSettings {
    pub enabled: bool,
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    pub gravity_influence: f32,
    pub radius: f32,
    pub mode: DampingMode,
    pub use_spherical_limit: bool,
    pub angle_limit_deg: f32,
}

impl Default for BoneDynamicsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            stiffness: 0.2,
            damping: 0.8,
            mass: 1.0,
            gravity_influence: 0.0,
            radius: 0.1,
            mode: DampingMode::Spring,
            use_spherical_limit: false,
            angle_limit_deg: 45.0,
        }
    }
}

/// Runtime simulation state for a single bone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoneSpringState {
    pub sim_position: Vec3,
    pub velocity: Vec3,
    pub initialized: bool,
}

impl BoneSpringState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sim_position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            initialized: false,
        }
    }
}

impl Default for BoneSpringState {
    fn default() -> Self {
        Self::new()
    }
}

/// Advance the spring simulation by `dt` seconds.
///
/// `target` is the world-space bone tip from the base pose (driven by keyframes/IK).
/// Returns the simulated world-space tip position.
#[must_use]
pub fn simulate_bone_spring(
    state: &mut BoneSpringState,
    settings: &BoneDynamicsSettings,
    target: Vec3,
    dt: f32,
) -> Vec3 {
    if !settings.enabled || dt <= 0.0 {
        return target;
    }

    if !state.initialized {
        state.sim_position = target;
        state.velocity = Vec3::ZERO;
        state.initialized = true;
        return target;
    }

    let dt = dt.min(0.1);

    let gravity = Vec3::new(0.0, -9.81 * settings.gravity_influence, 0.0);

    // Semi-implicit Euler: spring force toward target, damping on velocity
    let displacement = state.sim_position - target;
    let spring_force = -displacement * settings.stiffness * 100.0;
    let damping_force = -state.velocity * settings.damping * 10.0;
    let total_force = spring_force + damping_force + gravity;
    let acceleration = total_force / settings.mass.max(0.001);

    state.velocity += acceleration * dt;
    state.sim_position += state.velocity * dt;

    // Optional spherical limit: prevent the simulated tip from exceeding angle_limit_deg
    // relative to the target-from-root direction
    if settings.use_spherical_limit {
        let dir_to_sim = (state.sim_position - target).normalize_or_zero();
        let dir_to_target = Vec3::Y;
        let cos_limit = settings.angle_limit_deg.to_radians().cos();
        let cos_actual = dir_to_sim.dot(dir_to_target);
        if cos_actual < cos_limit {
            // Clamp to cone surface
            let tangent = (dir_to_sim - dir_to_target * cos_actual).normalize_or_zero();
            let clamped_dir =
                dir_to_target * cos_limit + tangent * (1.0_f32 - cos_limit * cos_limit).sqrt();
            let dist = (state.sim_position - target).length();
            state.sim_position = target + clamped_dir * dist;
        }
    }

    state.sim_position
}

/// Full dynamics controller for all dynamic bones in a rig.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BoneDynamicsController {
    pub bones: Vec<(String, BoneDynamicsSettings, BoneSpringState)>,
}

impl BoneDynamicsController {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_bone(&mut self, name: impl Into<String>, settings: BoneDynamicsSettings) {
        self.bones
            .push((name.into(), settings, BoneSpringState::new()));
    }

    #[must_use]
    pub fn get_settings(&self, name: &str) -> Option<&BoneDynamicsSettings> {
        self.bones.iter().find(|(n, _, _)| n == name).map(|(_, s, _)| s)
    }

    #[must_use]
    pub fn get_settings_mut(&mut self, name: &str) -> Option<&mut BoneDynamicsSettings> {
        self.bones
            .iter_mut()
            .find(|(n, _, _)| n == name)
            .map(|(_, s, _)| s)
    }

    pub fn step(&mut self, bone_targets: &[(&str, Vec3)], dt: f32) -> Vec<(String, Vec3)> {
        let mut results = Vec::with_capacity(bone_targets.len());
        for (name, target) in bone_targets {
            if let Some((_, settings, state)) =
                self.bones.iter_mut().find(|(n, _, _)| n.as_str() == *name)
            {
                let pos = simulate_bone_spring(state, settings, *target, dt);
                results.push((name.to_string(), pos));
            }
        }
        results
    }

    pub fn reset(&mut self) {
        for (_, _, state) in &mut self.bones {
            state.initialized = false;
            state.velocity = Vec3::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulate_bone_spring_when_at_rest_should_stay_at_target() {
        let mut state = BoneSpringState::new();
        let settings = BoneDynamicsSettings::default();
        let target = Vec3::new(0.0, 1.0, 0.0);
        let result = simulate_bone_spring(&mut state, &settings, target, 1.0 / 60.0);
        assert!((result - target).length() < 0.1, "Should stay near target when at rest");
    }

    #[test]
    fn test_simulate_bone_spring_when_disabled_should_return_target() {
        let mut state = BoneSpringState::new();
        let mut settings = BoneDynamicsSettings::default();
        settings.enabled = false;
        let target = Vec3::new(1.0, 2.0, 3.0);
        let result = simulate_bone_spring(&mut state, &settings, target, 1.0 / 60.0);
        assert_eq!(result, target);
    }

    #[test]
    fn test_bone_dynamics_controller_step_should_return_positions() {
        let mut ctrl = BoneDynamicsController::new();
        ctrl.add_bone("tail", BoneDynamicsSettings::default());
        let targets = [("tail", Vec3::new(0.0, 1.0, 0.0))];
        let results = ctrl.step(&targets, 1.0 / 60.0);
        assert_eq!(results.len(), 1);
    }
}
