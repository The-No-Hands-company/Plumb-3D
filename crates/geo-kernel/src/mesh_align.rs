//! Mesh Centering, Ground-Snap & Unit Normalization (v2.34.0).
//!
//! Aligns any mesh's bounding box to the world origin, snaps its base onto
//! the `Y=0` ground plane, or normalizes its scale to a `2.0` unit bounding box.

use core_math::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MeshAlignMode {
    #[default]
    CenterOrigin,
    GroundY0,
    CenterXZGroundY0,
    NormalizeUnitBox,
}

#[derive(Clone, Debug, Default)]
pub struct MeshAlignResult {
    pub translation_applied: Vec3,
    pub scale_applied: f32,
}

impl Mesh {
    /// Aligns or normalizes the mesh bounding box according to `mode`.
    pub fn align_bounding_box(&mut self, mode: MeshAlignMode) -> MeshAlignResult {
        if self.vertices.is_empty() {
            return MeshAlignResult::default();
        }

        let mut min_p = Vec3::splat(f32::MAX);
        let mut max_p = Vec3::splat(f32::MIN);
        for (_, v) in &self.vertices {
            min_p = min_p.min(v.position);
            max_p = max_p.max(v.position);
        }

        let center = (min_p + max_p) * 0.5;
        let extent = max_p - min_p;

        let (offset, scale) = match mode {
            MeshAlignMode::CenterOrigin => (-center, 1.0),
            MeshAlignMode::GroundY0 => (Vec3::new(0.0, -min_p.y, 0.0), 1.0),
            MeshAlignMode::CenterXZGroundY0 => (Vec3::new(-center.x, -min_p.y, -center.z), 1.0),
            MeshAlignMode::NormalizeUnitBox => {
                let max_dim = extent.x.max(extent.y).max(extent.z).max(1e-5);
                (-center, 2.0 / max_dim)
            }
        };

        for (_, v) in &mut self.vertices {
            v.position = (v.position + offset) * scale;
        }
        self.update_normals();

        MeshAlignResult {
            translation_applied: offset,
            scale_applied: scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_ground_snap_and_normalize() {
        let mut cube = Primitives::create_cube(4.0);
        for (_, v) in &mut cube.vertices {
            v.position += Vec3::new(5.0, 3.0, -2.0);
        }

        cube.align_bounding_box(MeshAlignMode::CenterXZGroundY0);
        let min_y = cube
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::MAX, f32::min);
        assert!(min_y.abs() < 1e-4);

        let res = cube.align_bounding_box(MeshAlignMode::NormalizeUnitBox);
        assert!((res.scale_applied - 0.5).abs() < 1e-4);
    }
}
