use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use crate::subdivision::CatmullClarkModifier;
use core_math::Vec3;

/// Layered Multiresolution modifier combining Catmull-Clark subdivision levels
/// with per-level vertex displacement deltas (for non-destructive multi-level sculpting).
#[derive(Debug, Clone)]
pub struct MultiresolutionModifier {
    pub levels: usize,
    pub display_level: usize,
    pub level_displacements: Vec<Vec<Vec3>>,
    pub enabled: bool,
}

impl MultiresolutionModifier {
    #[must_use]
    pub fn new(levels: usize) -> Self {
        let clamped = levels.min(4);
        Self {
            levels: clamped,
            display_level: clamped,
            level_displacements: vec![Vec::new(); clamped + 1],
            enabled: true,
        }
    }

    /// Records a finite vertex displacement delta at a specific multiresolution level.
    pub fn record_displacement(&mut self, level: usize, vertex_index: usize, delta: Vec3) {
        if level > self.levels || !delta.is_finite() {
            return;
        }
        if self.level_displacements.len() <= level {
            self.level_displacements.resize(level + 1, Vec::new());
        }
        let deltas = &mut self.level_displacements[level];
        if vertex_index >= deltas.len() {
            deltas.resize(vertex_index + 1, Vec3::ZERO);
        }
        deltas[vertex_index] += delta;
    }

    fn apply_level_deltas(mesh: &mut Mesh, deltas: &[Vec3]) {
        if deltas.is_empty() {
            return;
        }
        let keys: Vec<_> = mesh.vertices.keys().collect();
        for (idx, vk) in keys.into_iter().enumerate() {
            let Some(&delta) = deltas.get(idx) else {
                break;
            };
            if delta.is_finite() && delta.length_squared() > 0.0 {
                if let Some(v) = mesh.vertices.get_mut(vk) {
                    v.position += delta;
                }
            }
        }
    }
}

impl Modifier for MultiresolutionModifier {
    fn name(&self) -> &str {
        "Multiresolution"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled {
            return Ok(input.clone());
        }
        let target_level = self.display_level.min(self.levels).min(4);
        let mut current = input.clone();
        if let Some(base_deltas) = self.level_displacements.first() {
            Self::apply_level_deltas(&mut current, base_deltas);
        }
        for lvl in 1..=target_level {
            current = CatmullClarkModifier::subdivide_once(&current)?;
            if let Some(deltas) = self.level_displacements.get(lvl) {
                Self::apply_level_deltas(&mut current, deltas);
            }
        }
        current.update_normals();
        Ok(current)
    }
}

/// Mode for orienting normals in [`NormalEditModifier`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NormalEditMode {
    /// Projects normals radially outward from `target_center` (ideal for stylized foliage).
    Radial,
    /// Blends normals toward a uniform direction vector.
    Directional(Vec3),
}

/// Non-destructive modifier that blends mesh normals toward a radial center or uniform direction.
#[derive(Debug, Clone)]
pub struct NormalEditModifier {
    pub mode: NormalEditMode,
    pub target_center: Vec3,
    pub mix_factor: f32,
    pub enabled: bool,
}

impl NormalEditModifier {
    #[must_use]
    pub fn new(mode: NormalEditMode, target_center: Vec3, mix_factor: f32) -> Self {
        Self {
            mode,
            target_center,
            mix_factor: mix_factor.clamp(0.0, 1.0),
            enabled: true,
        }
    }
}

impl Modifier for NormalEditModifier {
    fn name(&self) -> &str {
        "Normal Edit"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut output = input.clone();
        if !self.enabled {
            return Ok(output);
        }
        output.update_normals();
        let mix = if self.mix_factor.is_finite() {
            self.mix_factor.clamp(0.0, 1.0)
        } else {
            1.0
        };
        if mix <= 0.0 {
            return Ok(output);
        }
        let center = if self.target_center.is_finite() {
            self.target_center
        } else {
            Vec3::ZERO
        };

        for (_, vertex) in &mut output.vertices {
            let target_dir = match self.mode {
                NormalEditMode::Radial => (vertex.position - center).normalize_or_zero(),
                NormalEditMode::Directional(dir) => {
                    if dir.is_finite() {
                        dir.normalize_or_zero()
                    } else {
                        Vec3::Y
                    }
                }
            };
            if target_dir.length_squared() <= 1e-12 {
                continue;
            }
            let blended = vertex.normal.lerp(target_dir, mix).normalize_or_zero();
            if blended.length_squared() > 1e-12 {
                vertex.normal = blended;
            }
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::create_cube;

    #[test]
    fn test_multiresolution_when_levels_and_displacement_should_subdivide_and_offset() {
        let cube = create_cube(2.0);
        let mut multires = MultiresolutionModifier::new(2);
        multires.record_displacement(2, 0, Vec3::new(0.0, 5.0, 0.0));

        let result = multires.apply(&cube).expect("multires apply");
        assert!(result.vertices.len() > cube.vertices.len());
        let max_y = result
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(max_y > 2.5);
    }

    #[test]
    fn test_normal_edit_when_radial_should_point_outward_from_center() {
        let cube = create_cube(2.0);
        let normal_edit = NormalEditModifier::new(NormalEditMode::Radial, Vec3::ZERO, 1.0);
        let result = normal_edit.apply(&cube).expect("normal edit apply");

        for (_, v) in &result.vertices {
            let expected = v.position.normalize_or_zero();
            assert!((v.normal - expected).length() < 1e-4);
        }
    }
}
