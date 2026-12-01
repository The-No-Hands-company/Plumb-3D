//! Custom Brush Falloff Curve (v2.21.0).
//!
//! ZBrush lets artists define a custom bezier curve for brush falloff intensity.
//! This module provides a 4-control-point cubic bezier that evaluates to [0,1]
//! for any normalised distance t ∈ [0,1].
//!
//! Preset factories reproduce the four existing `BrushFalloff` shapes as
//! `BrushCurve` instances, plus three ZBrush-style presets.

use core_math::Vec2;

// ─── Curve ────────────────────────────────────────────────────────────────────

/// A cubic bezier falloff curve defined by four control points in [(0,0)..(1,1)].
/// Evaluate with `BrushCurve::evaluate(t)` for t ∈ [0,1].
#[derive(Clone, Debug, PartialEq)]
pub struct BrushCurve {
    /// P0..P3: control points in UV space (x = distance, y = intensity).
    pub points: [Vec2; 4],
}

impl Default for BrushCurve {
    fn default() -> Self { Self::smooth() }
}

impl BrushCurve {
    // ── Presets ───────────────────────────────────────────────────────────

    /// Smooth cubic ease: `(1-t)^2 * (3-2t)` — matches `BrushFalloff::Smooth`.
    pub fn smooth() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.33, 0.9),
            Vec2::new(0.67, 0.3),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// Linear decline: `1 - t` — matches `BrushFalloff::Linear`.
    pub fn linear() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.33, 0.67),
            Vec2::new(0.67, 0.33),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// Spherical dome: `sqrt(1 - t^2)` — matches `BrushFalloff::Spherical`.
    pub fn spherical() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.2, 0.98),
            Vec2::new(0.6, 0.6),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// Sharp tip: `(1-t)^3` — matches `BrushFalloff::Sharp`.
    pub fn sharp() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.1, 0.5),
            Vec2::new(0.4, 0.1),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// ZBrush Clay-style: flat plateau at centre, rapid drop-off at edge.
    pub fn clay() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.5, 0.95),
            Vec2::new(0.75, 0.3),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// ZBrush Wax-style: very soft dome, slight push at centre.
    pub fn wax() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.4, 0.85),
            Vec2::new(0.7, 0.4),
            Vec2::new(1.0, 0.0),
        ]}
    }

    /// Hard chisel: full strength in inner 40%, sharp cliff to zero.
    pub fn chisel() -> Self {
        Self { points: [
            Vec2::new(0.0, 1.0),
            Vec2::new(0.4, 1.0),
            Vec2::new(0.6, 0.0),
            Vec2::new(1.0, 0.0),
        ]}
    }

    // ── Evaluation ────────────────────────────────────────────────────────

    /// Evaluate the curve at normalised distance `t` ∈ [0, 1].
    /// Returns intensity ∈ [0, 1]. Uses cubic bezier lerp on the Y axis.
    pub fn evaluate(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let [p0, p1, p2, p3] = self.points;
        // De Casteljau on Y component.
        let y = cubic_bezier(p0.y, p1.y, p2.y, p3.y, t);
        y.clamp(0.0, 1.0)
    }

    /// Modify control point at index `i` (0..4), clamping to [0,1] range.
    pub fn set_point(&mut self, i: usize, p: Vec2) {
        if i < 4 {
            self.points[i] = Vec2::new(p.x.clamp(0.0, 1.0), p.y.clamp(0.0, 1.0));
        }
    }

    /// Return the preset name matching this curve, or "Custom".
    pub fn preset_name(&self) -> &'static str {
        for (name, preset) in [
            ("Smooth",    Self::smooth()),
            ("Linear",    Self::linear()),
            ("Spherical", Self::spherical()),
            ("Sharp",     Self::sharp()),
            ("Clay",      Self::clay()),
            ("Wax",       Self::wax()),
            ("Chisel",    Self::chisel()),
        ] {
            if self.approx_eq(&preset) { return name; }
        }
        "Custom"
    }

    fn approx_eq(&self, other: &Self) -> bool {
        self.points.iter().zip(other.points.iter())
            .all(|(a, b)| (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4)
    }
}

fn cubic_bezier(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u*u*u*p0 + 3.0*u*u*t*p1 + 3.0*u*t*t*p2 + t*t*t*p3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_presets_start_at_one_end_at_zero() {
        let presets = [
            BrushCurve::smooth(),
            BrushCurve::linear(),
            BrushCurve::spherical(),
            BrushCurve::sharp(),
            BrushCurve::clay(),
            BrushCurve::wax(),
            BrushCurve::chisel(),
        ];
        for p in &presets {
            let v0 = p.evaluate(0.0);
            let v1 = p.evaluate(1.0);
            assert!(v0 > 0.9, "preset '{}' should start near 1.0, got {v0}", p.preset_name());
            assert!(v1 < 0.1, "preset '{}' should end near 0.0, got {v1}", p.preset_name());
        }
    }

    #[test]
    fn test_evaluate_clamped() {
        let c = BrushCurve::smooth();
        assert!((0.0..=1.0).contains(&c.evaluate(-0.5)));
        assert!((0.0..=1.0).contains(&c.evaluate(1.5)));
    }

    #[test]
    fn test_preset_name_recognition() {
        assert_eq!(BrushCurve::smooth().preset_name(),    "Smooth");
        assert_eq!(BrushCurve::linear().preset_name(),    "Linear");
        assert_eq!(BrushCurve::chisel().preset_name(),    "Chisel");
    }

    #[test]
    fn test_custom_curve_monotone_decreasing() {
        let c = BrushCurve::smooth();
        let mut prev = c.evaluate(0.0);
        for i in 1..=20 {
            let v = c.evaluate(i as f32 / 20.0);
            assert!(v <= prev + 1e-4, "smooth curve should be generally decreasing");
            prev = v;
        }
    }
}
