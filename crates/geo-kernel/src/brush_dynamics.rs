//! Brush Stroke Dynamics System.
//!
//! Implements ZBrush / Blender-style stroke dynamics: spacing controls the minimum
//! arc-length distance between consecutive brush deposits; jitter adds random
//! positional scatter; fade-in/out soft-starts and soft-ends each stroke;
//! velocity-based dynamics scales brush radius with stroke speed.

/// Controls how brush radius scales with instantaneous stroke velocity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VelocityDynamics {
    pub enabled: bool,
    /// Velocity threshold below which scaling has no effect (world units/sec).
    pub dead_zone: f32,
    /// Radius scale factor at maximum velocity (e.g., 1.8 = 80% larger at speed).
    pub max_scale: f32,
    /// Velocity response curve exponent (1.0 = linear, 2.0 = quadratic ease-in).
    pub curve_exp: f32,
}

impl Default for VelocityDynamics {
    fn default() -> Self {
        Self { enabled: false, dead_zone: 0.01, max_scale: 1.8, curve_exp: 1.0 }
    }
}

impl VelocityDynamics {
    /// Returns the radius multiplier for the given instantaneous stroke velocity.
    pub fn radius_scale(&self, velocity: f32) -> f32 {
        if !self.enabled {
            return 1.0;
        }
        let v = (velocity - self.dead_zone).max(0.0);
        let n = (v / (self.dead_zone + 1.0)).clamp(0.0, 1.0);
        1.0 + (self.max_scale - 1.0) * n.powf(self.curve_exp)
    }
}

/// Stroke accumulation behavior per deposition step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccumulateMode {
    /// Each pass adds displacement incrementally (standard brush behavior).
    #[default]
    Incremental,
    /// Ratchets to max displacement per stroke; lifting the brush resets.
    Max,
    /// Smooth blend accumulates toward a displacement ceiling.
    Smooth,
}

/// Fade-in and fade-out at stroke start and end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeFade {
    /// Normalized stroke length fraction over which deposition fades in [0.0..=1.0].
    pub fade_in: f32,
    /// Normalized stroke length fraction over which deposition fades out [0.0..=1.0].
    pub fade_out: f32,
}

impl Default for StrokeFade {
    fn default() -> Self {
        Self { fade_in: 0.08, fade_out: 0.08 }
    }
}

impl StrokeFade {
    /// Returns the deposition scale at normalized position `t` along the stroke (0.0..=1.0).
    pub fn scale(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let in_s = if self.fade_in > 0.0 && t < self.fade_in {
            (t / self.fade_in).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let out_s = if self.fade_out > 0.0 && t > 1.0 - self.fade_out {
            ((1.0 - t) / self.fade_out).clamp(0.0, 1.0)
        } else {
            1.0
        };
        in_s * out_s
    }
}

/// Spatial jitter adds random positional scatter to each brush stamp placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushJitter {
    pub enabled: bool,
    /// Maximum jitter offset as a fraction of brush radius.
    pub amount: f32,
    /// Per-stroke seed for the pseudo-random jitter sequence.
    pub seed: u32,
}

impl Default for BrushJitter {
    fn default() -> Self {
        Self { enabled: false, amount: 0.15, seed: 42 }
    }
}

impl BrushJitter {
    /// Returns a jittered (dx, dz) world-space offset for stamp index `i`.
    pub fn offset_for_stamp(&self, i: u32, radius: f32) -> (f32, f32) {
        if !self.enabled || self.amount < 1e-5 {
            return (0.0, 0.0);
        }
        let h1 = i.wrapping_mul(1664525).wrapping_add(1013904223).wrapping_add(self.seed);
        let h2 = i.wrapping_mul(22695477).wrapping_add(1013904223);
        let scale = radius * self.amount;
        let ox = ((h1 as f32).abs() % 1024.0 / 512.0 - 1.0) * scale;
        let oz = ((h2 as f32).abs() % 1024.0 / 512.0 - 1.0) * scale;
        (ox, oz)
    }
}

/// Stroke spacing: minimum arc-length distance between consecutive brush deposits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushSpacing {
    /// Spacing as a fraction of brush radius (e.g., 0.1 = 10% of radius per step).
    pub fraction: f32,
    /// Arc-length accumulator since the last deposited stamp.
    pub accumulated: f32,
}

impl Default for BrushSpacing {
    fn default() -> Self {
        Self { fraction: 0.1, accumulated: 0.0 }
    }
}

impl BrushSpacing {
    /// Advances by `delta_dist`. Returns true when a new stamp should be deposited.
    pub fn advance(&mut self, delta_dist: f32, radius: f32) -> bool {
        let threshold = (radius * self.fraction).max(1e-4);
        self.accumulated += delta_dist;
        if self.accumulated >= threshold {
            self.accumulated -= threshold;
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        self.accumulated = 0.0;
    }
}

/// Consolidated brush dynamics descriptor combining all dynamic effects.
#[derive(Debug, Clone)]
pub struct BrushDynamics {
    pub velocity: VelocityDynamics,
    pub accumulate: AccumulateMode,
    pub fade: StrokeFade,
    pub jitter: BrushJitter,
    pub spacing: BrushSpacing,
    /// Scale brush strength by hardware stylus pressure when available.
    pub pressure_strength: bool,
    /// Scale brush radius by hardware stylus pressure when available.
    pub pressure_radius: bool,
}

impl Default for BrushDynamics {
    fn default() -> Self {
        Self {
            velocity: VelocityDynamics::default(),
            accumulate: AccumulateMode::default(),
            fade: StrokeFade::default(),
            jitter: BrushJitter::default(),
            spacing: BrushSpacing::default(),
            pressure_strength: true,
            pressure_radius: false,
        }
    }
}

impl BrushDynamics {
    /// Resets ephemeral per-stroke state (spacing accumulator) at stroke start.
    pub fn reset_stroke(&mut self) {
        self.spacing.reset();
    }

    /// Computes effective `(radius, strength)` from hardware stylus `pressure` (`[0.0, 1.0]`)
    /// and instantaneous stroke `velocity` (fallback curve when `velocity.enabled` is true).
    #[must_use]
    pub fn effective_radius_and_strength(
        &self,
        base_radius: f32,
        base_strength: f32,
        pressure: f32,
        velocity: f32,
    ) -> (f32, f32) {
        let p = pressure.clamp(0.05, 1.0);
        let vel_scale = self.velocity.radius_scale(velocity);
        let r_scale = if self.pressure_radius { p } else { 1.0 } * vel_scale;
        let s_scale = if self.pressure_strength { p } else { 1.0 };
        (base_radius * r_scale, base_strength * s_scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_velocity_dynamics_disabled() {
        let vd = VelocityDynamics::default();
        assert_eq!(vd.radius_scale(0.0), 1.0);
        assert_eq!(vd.radius_scale(10.0), 1.0);
    }

    #[test]
    fn test_velocity_dynamics_enabled() {
        let mut vd = VelocityDynamics::default();
        vd.enabled = true;
        assert!((vd.radius_scale(0.0) - 1.0).abs() < 1e-5);
        assert!(vd.radius_scale(10.0) > 1.0);
        assert!(vd.radius_scale(10.0) <= vd.max_scale);
    }

    #[test]
    fn test_stroke_fade_boundaries() {
        let fade = StrokeFade { fade_in: 0.1, fade_out: 0.1 };
        assert!((fade.scale(0.0) - 0.0).abs() < 1e-5);
        assert!((fade.scale(0.5) - 1.0).abs() < 1e-5);
        assert!((fade.scale(1.0) - 0.0).abs() < 1e-5);
    }

    #[test]
    fn test_brush_spacing_threshold() {
        let mut sp = BrushSpacing { fraction: 0.5, accumulated: 0.0 };
        assert!(!sp.advance(0.3, 1.0)); // 0.3 < 0.5 threshold: no stamp
        assert!(sp.advance(0.3, 1.0));  // 0.6 >= 0.5 threshold: stamp
    }

    #[test]
    fn test_brush_jitter_bounds() {
        let j = BrushJitter { enabled: true, amount: 0.1, seed: 1 };
        for i in 0..20_u32 {
            let (ox, oz) = j.offset_for_stamp(i, 1.0);
            assert!(ox.abs() <= 0.1 + 1e-5);
            assert!(oz.abs() <= 0.1 + 1e-5);
        }
    }

    #[test]
    fn test_brush_dynamics_reset_stroke() {
        let mut dyn_ = BrushDynamics::default();
        dyn_.spacing.accumulated = 0.9;
        dyn_.reset_stroke();
        assert_eq!(dyn_.spacing.accumulated, 0.0);
    }

    #[test]
    fn test_brush_dynamics_when_pressure_and_velocity_active_should_scale_outputs() {
        let mut dyn_ = BrushDynamics::default();
        dyn_.pressure_radius = true;
        dyn_.velocity.enabled = true;
        let (r, s) = dyn_.effective_radius_and_strength(2.0, 0.8, 0.5, 0.0);
        assert!((r - 1.0).abs() < 1e-5);
        assert!((s - 0.4).abs() < 1e-5);
    }
}
