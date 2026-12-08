use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use rayon::prelude::*;
use std::sync::Arc;

/// Target projection primitive for `CastModifier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CastShape {
    #[default]
    Sphere,
    Cylinder,
    Cuboid,
}

/// Non-destructive Cast Deform Modifier (Blender Cast):
/// projects vertices toward a Sphere, Cylinder (Y-axis), or Cuboid.
#[derive(Debug, Clone)]
pub struct CastModifier {
    pub enabled: bool,
    pub shape: CastShape,
    pub factor: f32,
    pub radius: f32,
}

impl Default for CastModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            shape: CastShape::Sphere,
            factor: 0.5,
            radius: 1.0,
        }
    }
}

impl CastModifier {
    /// Creates a `CastModifier` targeting `shape` with blend `factor` and `radius`.
    #[must_use]
    pub fn new(shape: CastShape, factor: f32, radius: f32) -> Self {
        Self {
            enabled: true,
            shape,
            factor,
            radius: radius.max(1e-4),
        }
    }
}

fn cast_position(pos: Vec3, shape: CastShape, factor: f32, radius: f32) -> Vec3 {
    let target = match shape {
        CastShape::Sphere => {
            let dir = pos.normalize_or_zero();
            if dir.length_squared() < 1e-8 {
                pos
            } else {
                dir * radius
            }
        }
        CastShape::Cylinder => {
            let xz = Vec3::new(pos.x, 0.0, pos.z);
            let dir = xz.normalize_or_zero();
            if dir.length_squared() < 1e-8 {
                pos
            } else {
                Vec3::new(dir.x * radius, pos.y, dir.z * radius)
            }
        }
        CastShape::Cuboid => {
            let max_abs = pos.x.abs().max(pos.y.abs()).max(pos.z.abs());
            if max_abs < 1e-8 {
                pos
            } else {
                pos * (radius / max_abs)
            }
        }
    };
    pos.lerp(target, factor)
}

impl Modifier for CastModifier {
    fn name(&self) -> &str {
        "Cast"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || self.factor.abs() < 1e-6 {
            return Ok(input.clone());
        }
        let mut out = input.clone();
        let shape = self.shape;
        let factor = self.factor;
        let radius = self.radius.max(1e-4);

        let mut verts: Vec<_> = out.vertices.iter().map(|(vk, v)| (vk, v.position)).collect();
        verts
            .par_iter_mut()
            .for_each(|(_, pos)| *pos = cast_position(*pos, shape, factor, radius));
        for (vk, pos) in verts {
            out.vertices[vk].position = pos;
        }
        out.update_normals();
        Ok(out)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if !self.enabled || self.factor.abs() < 1e-6 {
            return Ok(input.clone());
        }
        if let GeometryPayload::Soa(soa_arc) = input {
            let mut soa = (**soa_arc).clone();
            let shape = self.shape;
            let factor = self.factor;
            let radius = self.radius.max(1e-4);
            let new_positions: Vec<Vec3> = soa_arc
                .positions
                .par_iter()
                .map(|&p| cast_position(p, shape, factor, radius))
                .collect();
            soa.positions = Arc::from(new_positions);
            return Ok(GeometryPayload::Soa(Arc::new(soa)));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::HalfEdge(Arc::new(self.apply(&mesh)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cast_modifier_when_sphere_factor_1_should_project_to_radius() {
        let cube = Primitives::create_cube(2.0);
        let modifier = CastModifier::new(CastShape::Sphere, 1.0, 2.5);
        let out = modifier.apply(&cube).expect("cast should succeed");
        for v in out.vertices.values() {
            assert!((v.position.length() - 2.5).abs() < 1e-4);
        }
    }
}
