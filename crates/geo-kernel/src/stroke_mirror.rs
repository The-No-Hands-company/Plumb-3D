//! Real-time Stroke Mirror Symmetry (v2.8.0).
//!
//! Computes all mirrored copies of a brush hit point for X/Y/Z axis mirroring
//! and optional radial symmetry around the Y axis. The caller applies the
//! sculpt brush once for each returned (position, normal) pair.

use core_math::Vec3;

#[derive(Clone, Debug)]
pub struct StrokeMirrorSettings {
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub mirror_z: bool,
    /// Radial count: 1 = disabled, 2–16 = evenly-spaced copies around Y.
    pub radial_count: u32,
    /// World-space pivot for all mirror operations (default: origin).
    pub pivot: Vec3,
}

impl Default for StrokeMirrorSettings {
    fn default() -> Self {
        Self {
            mirror_x: false,
            mirror_y: false,
            mirror_z: false,
            radial_count: 1,
            pivot: Vec3::ZERO,
        }
    }
}

/// Returns all (position, normal) pairs that a brush stroke should be applied
/// to, including the original. Order: original first, then mirror combinations,
/// then radial copies.
pub fn mirror_stroke_points(
    hit_point: Vec3,
    hit_normal: Vec3,
    settings: &StrokeMirrorSettings,
) -> Vec<(Vec3, Vec3)> {
    // Generate base set from axis mirrors (at most 8 combinations).
    let local = hit_point - settings.pivot;
    let local_n = hit_normal;

    let mut base: Vec<(Vec3, Vec3)> = Vec::with_capacity(8);
    base.push((local, local_n));

    if settings.mirror_x {
        let prev = base.clone();
        for (p, n) in prev {
            base.push((Vec3::new(-p.x, p.y, p.z), Vec3::new(-n.x, n.y, n.z)));
        }
    }
    if settings.mirror_y {
        let prev = base.clone();
        for (p, n) in prev {
            base.push((Vec3::new(p.x, -p.y, p.z), Vec3::new(n.x, -n.y, n.z)));
        }
    }
    if settings.mirror_z {
        let prev = base.clone();
        for (p, n) in prev {
            base.push((Vec3::new(p.x, p.y, -p.z), Vec3::new(n.x, n.y, -n.z)));
        }
    }

    // Apply radial symmetry (around Y axis) on top of axis mirrors.
    let radial = settings.radial_count.clamp(1, 16);
    let mut result: Vec<(Vec3, Vec3)> = Vec::with_capacity(base.len() * radial as usize);

    if radial <= 1 {
        for (p, n) in base {
            result.push((p + settings.pivot, n));
        }
    } else {
        let step = std::f32::consts::TAU / radial as f32;
        for i in 0..radial {
            let angle = step * i as f32;
            let (sin_a, cos_a) = angle.sin_cos();
            for &(p, n) in &base {
                let rp = Vec3::new(
                    p.x * cos_a - p.z * sin_a,
                    p.y,
                    p.x * sin_a + p.z * cos_a,
                );
                let rn = Vec3::new(
                    n.x * cos_a - n.z * sin_a,
                    n.y,
                    n.x * sin_a + n.z * cos_a,
                );
                result.push((rp + settings.pivot, rn));
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_mirror_returns_one_point() {
        let s = StrokeMirrorSettings::default();
        let pts = mirror_stroke_points(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, &s);
        assert_eq!(pts.len(), 1);
        assert!((pts[0].0 - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5);
    }

    #[test]
    fn test_x_mirror_returns_two_points() {
        let s = StrokeMirrorSettings { mirror_x: true, ..Default::default() };
        let pts = mirror_stroke_points(Vec3::new(1.0, 0.5, 0.0), Vec3::Y, &s);
        assert_eq!(pts.len(), 2);
        let xs: Vec<f32> = pts.iter().map(|(p, _)| p.x).collect();
        assert!(xs.contains(&1.0_f32) || xs.iter().any(|&x| (x - 1.0).abs() < 1e-4));
        assert!(xs.iter().any(|&x| (x + 1.0).abs() < 1e-4));
    }

    #[test]
    fn test_xyz_mirror_returns_eight_points() {
        let s = StrokeMirrorSettings {
            mirror_x: true,
            mirror_y: true,
            mirror_z: true,
            ..Default::default()
        };
        let pts = mirror_stroke_points(Vec3::new(1.0, 1.0, 1.0), Vec3::ONE.normalize(), &s);
        assert_eq!(pts.len(), 8);
    }

    #[test]
    fn test_radial_4_symmetry_returns_four_points() {
        let s = StrokeMirrorSettings { radial_count: 4, ..Default::default() };
        let pts = mirror_stroke_points(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, &s);
        assert_eq!(pts.len(), 4);
    }

    #[test]
    fn test_x_mirror_plus_radial_2_returns_four_points() {
        let s = StrokeMirrorSettings {
            mirror_x: true,
            radial_count: 2,
            ..Default::default()
        };
        let pts = mirror_stroke_points(Vec3::new(1.0, 0.0, 0.5), Vec3::Y, &s);
        assert_eq!(pts.len(), 4);
    }
}
