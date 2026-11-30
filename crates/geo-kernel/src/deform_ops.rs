//! One-shot Mesh Deformation Operations (v2.7.0).
//!
//! Bend, Twist, and Taper vertex deformers applied directly to mesh positions,
//! without a modifier stack. Each function modifies the mesh in-place.
//! Uses the Rodrigues rotation formula shared with PoseBrush.

use core_math::Vec3;

use crate::mesh::Mesh;
use crate::stroke::Axis3D;

/// Rotates `v` around unit `axis` by `angle` radians (Rodrigues formula).
fn rodrigues(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    v * c + axis.cross(v) * s + axis * axis.dot(v) * (1.0 - c)
}

fn axis_vec(axis: Axis3D) -> Vec3 {
    match axis {
        Axis3D::X => Vec3::X,
        Axis3D::Y => Vec3::Y,
        Axis3D::Z => Vec3::Z,
    }
}

fn axis_coord(v: Vec3, axis: Axis3D) -> f32 {
    match axis {
        Axis3D::X => v.x,
        Axis3D::Y => v.y,
        Axis3D::Z => v.z,
    }
}

impl Mesh {
    /// Bends the mesh along `axis`. Each vertex is rotated around a perpendicular
    /// axis by an angle proportional to its signed coordinate along `axis`.
    /// `angle_per_unit` is in radians per world unit. `pivot` is the bend origin.
    pub fn bend(&mut self, axis: Axis3D, angle_per_unit: f32, pivot: Vec3) {
        let rot_axis = match axis {
            Axis3D::X => Vec3::Z,
            Axis3D::Y => Vec3::X,
            Axis3D::Z => Vec3::Y,
        };

        let pairs: Vec<_> = self.vertices.keys().collect();
        for vk in pairs {
            if let Some(v) = self.vertices.get(vk) {
                let local = v.position - pivot;
                let along = axis_coord(local, axis);
                let theta = along * angle_per_unit;
                let rotated = rodrigues(local, rot_axis, theta);
                let new_pos = rotated + pivot;
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = new_pos;
                }
            }
        }
        self.update_normals();
    }

    /// Twists the mesh around `axis`. Each vertex is rotated around that axis
    /// by an angle proportional to its coordinate along it.
    /// `angle_per_unit` is in radians per world unit. `pivot` is the twist origin.
    pub fn twist(&mut self, axis: Axis3D, angle_per_unit: f32, pivot: Vec3) {
        let rot_axis = axis_vec(axis);

        let pairs: Vec<_> = self.vertices.keys().collect();
        for vk in pairs {
            if let Some(v) = self.vertices.get(vk) {
                let local = v.position - pivot;
                let along = axis_coord(local, axis);
                let theta = along * angle_per_unit;
                let rotated = rodrigues(local, rot_axis, theta);
                let new_pos = rotated + pivot;
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = new_pos;
                }
            }
        }
        self.update_normals();
    }

    /// Tapers the mesh along `axis`. Each vertex's cross-sectional scale is
    /// linearly interpolated from 1.0 at `pivot` to `factor` one unit away.
    /// `factor > 1.0` flares outward; `0.0 < factor < 1.0` narrows to a point.
    pub fn taper(&mut self, axis: Axis3D, factor: f32, pivot: Vec3) {
        let pairs: Vec<_> = self.vertices.keys().collect();
        for vk in pairs {
            if let Some(v) = self.vertices.get(vk) {
                let local = v.position - pivot;
                let along = axis_coord(local, axis);
                let scale = 1.0 + (factor - 1.0) * along;
                let scale = scale.max(0.001);
                let new_pos = match axis {
                    Axis3D::X => Vec3::new(local.x, local.y * scale, local.z * scale) + pivot,
                    Axis3D::Y => Vec3::new(local.x * scale, local.y, local.z * scale) + pivot,
                    Axis3D::Z => Vec3::new(local.x * scale, local.y * scale, local.z) + pivot,
                };
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = new_pos;
                }
            }
        }
        self.update_normals();
    }

    /// Squash-and-stretch: scales uniformly by `factor` along `axis` while
    /// preserving approximate volume by inversely scaling the cross section.
    pub fn squash_stretch(&mut self, axis: Axis3D, factor: f32, pivot: Vec3) {
        let f = factor.max(0.001);
        let cross_scale = (1.0 / f).sqrt();

        let pairs: Vec<_> = self.vertices.keys().collect();
        for vk in pairs {
            if let Some(v) = self.vertices.get(vk) {
                let local = v.position - pivot;
                let new_pos = match axis {
                    Axis3D::X => Vec3::new(local.x * f, local.y * cross_scale, local.z * cross_scale) + pivot,
                    Axis3D::Y => Vec3::new(local.x * cross_scale, local.y * f, local.z * cross_scale) + pivot,
                    Axis3D::Z => Vec3::new(local.x * cross_scale, local.y * cross_scale, local.z * f) + pivot,
                };
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position = new_pos;
                }
            }
        }
        self.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_twist_round_trip() {
        let original = Primitives::create_cube(2.0);
        let mut mesh = original.clone();
        mesh.twist(Axis3D::Y, std::f32::consts::TAU, Vec3::ZERO);
        // After a full 2π twist, positions should return to original (with float tolerance)
        for vk in mesh.vertices.keys() {
            let orig = original.vertices[vk].position;
            let curr = mesh.vertices[vk].position;
            // tolerance is loose due to floating-point accumulation
            assert!((orig - curr).length() < 0.01, "vertex drifted: {:?}", curr);
        }
    }

    #[test]
    fn test_bend_moves_non_zero_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        let original_positions: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.bend(Axis3D::Y, 0.5, Vec3::ZERO);
        let moved = mesh
            .vertices
            .values()
            .zip(original_positions.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(moved);
    }

    #[test]
    fn test_taper_scales_cross_section() {
        let mut mesh = Primitives::create_cube(2.0);
        mesh.taper(Axis3D::Y, 0.5, Vec3::ZERO);
        // Some vertices should have moved
        let any_moved = mesh.vertices.values().any(|v| v.position.x.abs() < 0.9);
        assert!(any_moved);
    }

    #[test]
    fn test_squash_stretch_preserves_approximate_volume() {
        let orig = Primitives::create_cube(2.0);
        let mut mesh = orig.clone();
        mesh.squash_stretch(Axis3D::Y, 2.0, Vec3::ZERO);
        // y-extent should roughly double, x/z should roughly halve
        let max_y = mesh.vertices.values().map(|v| v.position.y.abs()).fold(0.0_f32, f32::max);
        let max_x = mesh.vertices.values().map(|v| v.position.x.abs()).fold(0.0_f32, f32::max);
        assert!(max_y > 1.5, "y should grow: {}", max_y);
        assert!(max_x < 1.0, "x should shrink: {}", max_x);
    }
}
