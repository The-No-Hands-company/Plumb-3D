//! ArrayMesh Instance Generator (v2.29.0).
//!
//! Non-destructive / bakeable linear, grid, and radial instance array generator
//! with progressive translation, Euler rotation, and per-step scaling.

use std::collections::HashMap;

use core_math::{Mat4, Quat, Vec3};

use crate::mesh::{Mesh, VertexKey};
use crate::stroke::Axis3D;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ArrayMeshMode {
    #[default]
    Linear,
    Radial,
    Grid,
}

#[derive(Clone, Debug)]
pub struct ArrayMeshSettings {
    pub mode: ArrayMeshMode,
    /// Primary instance count (clamped 1..=64).
    pub count: usize,
    /// Secondary instance count for Grid mode (clamped 1..=16).
    pub secondary_count: usize,
    /// Translation offset per primary step (Linear / Grid).
    pub offset: Vec3,
    /// Translation offset per secondary step (Grid).
    pub secondary_offset: Vec3,
    /// Progressive Euler rotation per step in degrees (XYZ).
    pub rotation_step_deg: Vec3,
    /// Multiplicative scale factor per step (e.g. Vec3::ONE = uniform, 0.9 = taper).
    pub scale_step: Vec3,
    /// Rotational axis for Radial mode.
    pub radial_axis: Axis3D,
    /// Radial offset distance from pivot before rotation.
    pub radial_radius: f32,
}

impl Default for ArrayMeshSettings {
    fn default() -> Self {
        Self {
            mode: ArrayMeshMode::Linear,
            count: 4,
            secondary_count: 2,
            offset: Vec3::new(1.5, 0.0, 0.0),
            secondary_offset: Vec3::new(0.0, 0.0, 1.5),
            rotation_step_deg: Vec3::ZERO,
            scale_step: Vec3::ONE,
            radial_axis: Axis3D::Y,
            radial_radius: 2.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ArrayMeshResult {
    pub instance_count: usize,
    pub total_vertices: usize,
    pub total_faces: usize,
}

impl Mesh {
    /// Generates a combined mesh containing all transformed instances according to `settings`.
    pub fn build_array_mesh(&self, settings: &ArrayMeshSettings) -> (Mesh, ArrayMeshResult) {
        let mut out = Mesh::new();
        let count = settings.count.clamp(1, 64);
        let sec_count = if settings.mode == ArrayMeshMode::Grid {
            settings.secondary_count.clamp(1, 16)
        } else {
            1
        };

        let mut transforms: Vec<Mat4> = Vec::with_capacity(count * sec_count);

        match settings.mode {
            ArrayMeshMode::Linear | ArrayMeshMode::Grid => {
                for j in 0..sec_count {
                    for i in 0..count {
                        let step = i as f32;
                        let pos = settings.offset * step + settings.secondary_offset * (j as f32);
                        let rot_rad = settings.rotation_step_deg * (step * std::f32::consts::PI / 180.0);
                        let rot = Quat::from_euler(
                            glam::EulerRot::XYZ,
                            rot_rad.x,
                            rot_rad.y,
                            rot_rad.z,
                        );
                        let scale = Vec3::new(
                            settings.scale_step.x.powf(step).clamp(0.01, 100.0),
                            settings.scale_step.y.powf(step).clamp(0.01, 100.0),
                            settings.scale_step.z.powf(step).clamp(0.01, 100.0),
                        );
                        transforms.push(Mat4::from_scale_rotation_translation(scale, rot, pos));
                    }
                }
            }
            ArrayMeshMode::Radial => {
                let angle_step = std::f32::consts::TAU / count as f32;
                let radial_offset = match settings.radial_axis {
                    Axis3D::X => Vec3::new(0.0, settings.radial_radius, 0.0),
                    Axis3D::Y => Vec3::new(settings.radial_radius, 0.0, 0.0),
                    Axis3D::Z => Vec3::new(settings.radial_radius, 0.0, 0.0),
                };
                for i in 0..count {
                    let theta = i as f32 * angle_step;
                    let rot = match settings.radial_axis {
                        Axis3D::X => Quat::from_rotation_x(theta),
                        Axis3D::Y => Quat::from_rotation_y(theta),
                        Axis3D::Z => Quat::from_rotation_z(theta),
                    };
                    let step = i as f32;
                    let scale = Vec3::new(
                        settings.scale_step.x.powf(step).clamp(0.01, 100.0),
                        settings.scale_step.y.powf(step).clamp(0.01, 100.0),
                        settings.scale_step.z.powf(step).clamp(0.01, 100.0),
                    );
                    let pos = rot * radial_offset;
                    transforms.push(Mat4::from_scale_rotation_translation(scale, rot, pos));
                }
            }
        }

        let instance_count = transforms.len();
        let face_keys: Vec<_> = self.faces.keys().collect();

        for xform in transforms {
            let mut vmap: HashMap<VertexKey, VertexKey> = HashMap::with_capacity(self.vertices.len());
            for (vk, v) in &self.vertices {
                let new_pos = xform.transform_point3(v.position);
                let new_vk = out.add_vertex_with_uv(new_pos, v.uv);
                if let Some(nv) = out.vertices.get_mut(new_vk) {
                    nv.sculpt_mask = v.sculpt_mask;
                    nv.color = v.color;
                }
                vmap.insert(vk, new_vk);
            }

            for &fk in &face_keys {
                let orig_mat = self.faces.get(fk).map_or(0, |f| f.material_id);
                let face_vks = self.face_vertices(fk);
                let mapped: Vec<VertexKey> = face_vks
                    .iter()
                    .filter_map(|vk| vmap.get(vk).copied())
                    .collect();
                if mapped.len() >= 3 {
                    if let Ok(nfk) = out.add_face(&mapped) {
                        if let Some(nf) = out.faces.get_mut(nfk) {
                            nf.material_id = orig_mat;
                        }
                    }
                }
            }
        }

        out.update_normals();
        let res = ArrayMeshResult {
            instance_count,
            total_vertices: out.vertices.len(),
            total_faces: out.faces.len(),
        };
        (out, res)
    }

    /// Replaces this mesh in-place with its ArrayMesh expansion.
    pub fn apply_array_mesh(&mut self, settings: &ArrayMeshSettings) -> ArrayMeshResult {
        let (built, res) = self.build_array_mesh(settings);
        *self = built;
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_linear_array_mesh() {
        let cube = Primitives::create_cube(1.0);
        let (arr, res) = cube.build_array_mesh(&ArrayMeshSettings {
            mode: ArrayMeshMode::Linear,
            count: 4,
            offset: Vec3::new(2.0, 0.0, 0.0),
            ..Default::default()
        });
        assert_eq!(res.instance_count, 4);
        assert_eq!(arr.vertices.len(), 32);
        assert_eq!(arr.faces.len(), 24);
    }

    #[test]
    fn test_radial_and_grid_array_mesh() {
        let cube = Primitives::create_cube(0.5);
        let (rad, rad_res) = cube.build_array_mesh(&ArrayMeshSettings {
            mode: ArrayMeshMode::Radial,
            count: 6,
            radial_axis: Axis3D::Y,
            radial_radius: 3.0,
            ..Default::default()
        });
        assert_eq!(rad_res.instance_count, 6);
        assert_eq!(rad.vertices.len(), 48);

        let (grid, grid_res) = cube.build_array_mesh(&ArrayMeshSettings {
            mode: ArrayMeshMode::Grid,
            count: 2,
            secondary_count: 3,
            ..Default::default()
        });
        assert_eq!(grid_res.instance_count, 6);
        assert_eq!(grid.faces.len(), 36);
    }
}
