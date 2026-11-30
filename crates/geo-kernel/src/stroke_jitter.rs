//! Stroke Jitter & Lazy Mouse (v2.13.0).
//!
//! Per-stroke randomisation and path smoothing:
//! - **StrokeJitterSettings**: position scatter, angle rotation, strength variation.
//! - **apply_stroke_jitter**: jitters an array of (position, normal) stroke points.
//! - **lazy_mouse_smooth**: exponential-lag smoothing for a jitter-free stroke path.
//! - **stroke_spacing_resample**: resamples raw stroke positions at uniform spacing.

use core_math::Vec3;

// ─── LCG random ──────────────────────────────────────────────────────────────

fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    (*state >> 9 | 0x3F800000) as f32 - 1.0
}

fn lcg_range(state: &mut u32, lo: f32, hi: f32) -> f32 {
    lo + lcg(state) * (hi - lo)
}

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct StrokeJitterSettings {
    /// Maximum random offset applied to each stroke point's position (world units).
    pub position_jitter: f32,
    /// Maximum random rotation of each stroke point's normal around the stroke
    /// direction (radians). 0.0 = no rotation.
    pub angle_jitter: f32,
    /// Random multiplier range applied to brush strength: [1 - strength_jitter, 1].
    pub strength_jitter: f32,
    /// Random seed for the LCG sequence.
    pub seed: u32,
}

impl Default for StrokeJitterSettings {
    fn default() -> Self {
        Self {
            position_jitter: 0.0,
            angle_jitter: 0.0,
            strength_jitter: 0.0,
            seed: 42,
        }
    }
}

// ─── Rodrigues rotation ───────────────────────────────────────────────────────

fn rodrigues(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    v * c + axis.cross(v) * s + axis * axis.dot(v) * (1.0 - c)
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Apply per-point jitter to a stroke. Each element is (position, normal).
/// Returns a Vec of (jittered_position, jittered_normal, strength_multiplier).
pub fn apply_stroke_jitter(
    points: &[(Vec3, Vec3)],
    settings: &StrokeJitterSettings,
) -> Vec<(Vec3, Vec3, f32)> {
    let mut rng = settings.seed;
    points
        .iter()
        .map(|&(pos, nor)| {
            // Position jitter: uniform sphere scatter.
            let jpos = if settings.position_jitter > 0.0 {
                let rx = lcg_range(&mut rng, -1.0, 1.0);
                let ry = lcg_range(&mut rng, -1.0, 1.0);
                let rz = lcg_range(&mut rng, -1.0, 1.0);
                let scatter = Vec3::new(rx, ry, rz);
                let scatter = if scatter.length() > 1e-7 {
                    scatter / scatter.length() * lcg(&mut rng) * settings.position_jitter
                } else {
                    Vec3::ZERO
                };
                pos + scatter
            } else {
                pos
            };

            // Normal jitter: rotate normal around a random tangent axis.
            let jnor = if settings.angle_jitter > 0.0 {
                let angle = lcg_range(&mut rng, -settings.angle_jitter, settings.angle_jitter);
                // Build an arbitrary axis perpendicular to the normal.
                let tangent = {
                    let arbitrary = if nor.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
                    let t = nor.cross(arbitrary);
                    if t.length() > 1e-7 { t / t.length() } else { Vec3::X }
                };
                rodrigues(nor, tangent, angle)
            } else {
                nor
            };

            // Strength jitter: reduce strength randomly.
            let strength_mul = if settings.strength_jitter > 0.0 {
                1.0 - lcg(&mut rng) * settings.strength_jitter
            } else {
                1.0
            };

            (jpos, jnor, strength_mul)
        })
        .collect()
}

/// Lazy mouse: exponential-lag smoothing over a raw stroke path.
/// `lag` ∈ (0, 1]: 1.0 = no smoothing (raw), 0.1 = very smooth (heavy lag).
/// Returns smoothed positions of the same length as `raw`.
pub fn lazy_mouse_smooth(raw: &[Vec3], lag: f32) -> Vec<Vec3> {
    let lag = lag.clamp(0.01, 1.0);
    if raw.is_empty() { return Vec::new(); }
    let mut result = Vec::with_capacity(raw.len());
    let mut current = raw[0];
    result.push(current);
    for &target in raw.iter().skip(1) {
        current = current + (target - current) * lag;
        result.push(current);
    }
    result
}

/// Resample `raw` stroke positions at uniform arc-length spacing `step`.
/// Points too close together are merged; gaps are linearly interpolated.
pub fn stroke_spacing_resample(raw: &[Vec3], step: f32) -> Vec<Vec3> {
    if raw.len() < 2 || step <= 0.0 { return raw.to_vec(); }
    let mut result = vec![raw[0]];
    let mut acc = 0.0_f32;
    for i in 1..raw.len() {
        let seg_len = (raw[i] - raw[i - 1]).length();
        acc += seg_len;
        while acc >= step {
            let t = 1.0 - (acc - step) / seg_len;
            result.push(raw[i - 1] + (raw[i] - raw[i - 1]) * t);
            acc -= step;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_stroke_jitter_same_count() {
        let pts = vec![
            (Vec3::ZERO, Vec3::Y),
            (Vec3::X, Vec3::Y),
            (Vec3::Z, Vec3::Y),
        ];
        let settings = StrokeJitterSettings {
            position_jitter: 0.1,
            angle_jitter: 0.2,
            strength_jitter: 0.3,
            seed: 7,
        };
        let jittered = apply_stroke_jitter(&pts, &settings);
        assert_eq!(jittered.len(), 3);
    }

    #[test]
    fn test_apply_stroke_jitter_no_jitter_identity() {
        let pts = vec![(Vec3::ZERO, Vec3::Y), (Vec3::X, Vec3::Z)];
        let settings = StrokeJitterSettings::default(); // all 0.0
        let jittered = apply_stroke_jitter(&pts, &settings);
        for (i, &(pos, nor, sm)) in jittered.iter().enumerate() {
            assert!((pos - pts[i].0).length() < 1e-5);
            assert!((nor - pts[i].1).length() < 1e-5);
            assert!((sm - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn test_lazy_mouse_same_length() {
        let raw: Vec<Vec3> = (0..10).map(|i| Vec3::new(i as f32, 0.0, 0.0)).collect();
        let smoothed = lazy_mouse_smooth(&raw, 0.5);
        assert_eq!(smoothed.len(), raw.len());
    }

    #[test]
    fn test_lazy_mouse_first_point_unchanged() {
        let raw = vec![Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0)];
        let smoothed = lazy_mouse_smooth(&raw, 0.3);
        assert!((smoothed[0] - raw[0]).length() < 1e-5);
    }

    #[test]
    fn test_stroke_spacing_resample_uniform() {
        let raw: Vec<Vec3> = (0..=10).map(|i| Vec3::new(i as f32, 0.0, 0.0)).collect();
        let resampled = stroke_spacing_resample(&raw, 0.5);
        // All adjacent points should be approximately 0.5 apart.
        for w in resampled.windows(2) {
            let d = (w[1] - w[0]).length();
            assert!((d - 0.5).abs() < 0.01, "spacing: {}", d);
        }
    }

    #[test]
    fn test_stroke_spacing_resample_identity_on_empty() {
        let result = stroke_spacing_resample(&[], 0.5);
        assert!(result.is_empty());
    }
}
