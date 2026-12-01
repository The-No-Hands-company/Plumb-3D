//! Non-Linear Parametric Mesh Deformers (v2.30.0).
//!
//! Provides ZBrush-style Twist, Bend, Taper, and Spherize deformers along
//! X, Y, or Z axes, centered at the mesh bounding box and respecting `sculpt_mask`.

use core_math::Vec3;

use crate::mesh::Mesh;
use crate::stroke::Axis3D;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NonlinearDeformKind {
    #[default]
    Twist,
    Bend,
    Taper,
    Spherize,
}

#[derive(Clone, Debug)]
pub struct NonlinearDeformSettings {
    pub kind: NonlinearDeformKind,
    pub axis: Axis3D,
    /// Angle in degrees (for Twist / Bend) or factor (for Taper / Spherize).
    pub amount: f32,
}

impl Default for NonlinearDeformSettings {
    fn default() -> Self {
        Self {
            kind: NonlinearDeformKind::Twist,
            axis: Axis3D::Y,
            amount: 45.0,
        }
    }
}

impl Mesh {
    /// Applies a non-linear parametric deformer (Twist, Bend, Taper, or Spherize)
    /// to all unmasked vertices in-place. Returns the number of modified vertices.
    pub fn apply_nonlinear_deform(&mut self, settings: &NonlinearDeformSettings) -> usize {
        if self.vertices.is_empty() {
            return 0;
        }

        let mut min_p = Vec3::splat(f32::MAX);
        let mut max_p = Vec3::splat(f32::MIN);
        for (_, v) in &self.vertices {
            min_p = min_p.min(v.position);
            max_p = max_p.max(v.position);
        }
        let center = (min_p + max_p) * 0.5;
        let extent = (max_p - min_p).max(Vec3::splat(1e-4));
        let half_radius = extent.length() * 0.5;

        let mut modified = 0;
        for (_, v) in &mut self.vertices {
            let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if unmasked < 1e-4 {
                continue;
            }
            let rel = v.position - center;

            // Map primary axis to u_coord in [-0.5, 0.5], and perpendicular coords (a, b).
            let (t_norm, p_local) = match settings.axis {
                Axis3D::X => (rel.x / extent.x, Vec3::new(rel.x, rel.y, rel.z)),
                Axis3D::Y => (rel.y / extent.y, Vec3::new(rel.x, rel.y, rel.z)),
                Axis3D::Z => (rel.z / extent.z, Vec3::new(rel.x, rel.y, rel.z)),
            };

            let deformed_rel = match settings.kind {
                NonlinearDeformKind::Twist => {
                    let angle = settings.amount.to_radians() * (t_norm + 0.5);
                    let (s, c) = angle.sin_cos();
                    match settings.axis {
                        Axis3D::X => Vec3::new(p_local.x, p_local.y * c - p_local.z * s, p_local.y * s + p_local.z * c),
                        Axis3D::Y => Vec3::new(p_local.x * c + p_local.z * s, p_local.y, -p_local.x * s + p_local.z * c),
                        Axis3D::Z => Vec3::new(p_local.x * c - p_local.y * s, p_local.x * s + p_local.y * c, p_local.z),
                    }
                }
                NonlinearDeformKind::Bend => {
                    let angle = settings.amount.to_radians() * t_norm;
                    let (s, c) = angle.sin_cos();
                    match settings.axis {
                        Axis3D::X => Vec3::new(p_local.x * c - p_local.y * s, p_local.x * s + p_local.y * c, p_local.z),
                        Axis3D::Y => Vec3::new(p_local.x * c - p_local.y * s, p_local.x * s + p_local.y * c, p_local.z),
                        Axis3D::Z => Vec3::new(p_local.x, p_local.y * c - p_local.z * s, p_local.y * s + p_local.z * c),
                    }
                }
                NonlinearDeformKind::Taper => {
                    let factor = (1.0 + settings.amount * t_norm).clamp(0.05, 5.0);
                    match settings.axis {
                        Axis3D::X => Vec3::new(p_local.x, p_local.y * factor, p_local.z * factor),
                        Axis3D::Y => Vec3::new(p_local.x * factor, p_local.y, p_local.z * factor),
                        Axis3D::Z => Vec3::new(p_local.x * factor, p_local.y * factor, p_local.z),
                    }
                }
                NonlinearDeformKind::Spherize => {
                    let len = rel.length();
                    if len > 1e-6 {
                        let sphere_p = (rel / len) * half_radius;
                        let blend = settings.amount.clamp(0.0, 1.0);
                        rel.lerp(sphere_p, blend)
                    } else {
                        rel
                    }
                }
            };

            let target = center + deformed_rel;
            let next_p = v.position.lerp(target, unmasked);
            if (next_p - v.position).length_squared() > 1e-12 {
                v.position = next_p;
                modified += 1;
            }
        }

        if modified > 0 {
            self.update_normals();
        }
        modified
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_twist_and_taper_deformers() {
        let mut cube = Primitives::create_cube(2.0);
        let modified = cube.apply_nonlinear_deform(&NonlinearDeformSettings {
            kind: NonlinearDeformKind::Twist,
            axis: Axis3D::Y,
            amount: 90.0,
        });
        assert!(modified > 0);

        let mut cube2 = Primitives::create_cube(2.0);
        let mod2 = cube2.apply_nonlinear_deform(&NonlinearDeformSettings {
            kind: NonlinearDeformKind::Taper,
            axis: Axis3D::Y,
            amount: 0.5,
        });
        assert_eq!(mod2, 8);
    }

    #[test]
    fn test_nonlinear_deform_respects_mask() {
        let mut cube = Primitives::create_cube(2.0);
        for (_, v) in &mut cube.vertices {
            v.sculpt_mask = 1.0;
        }
        let modified = cube.apply_nonlinear_deform(&NonlinearDeformSettings {
            kind: NonlinearDeformKind::Spherize,
            axis: Axis3D::Y,
            amount: 1.0,
        });
        assert_eq!(modified, 0);
    }
}
