use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use std::collections::HashMap;

/// Non-destructive Build Modifier (Blender Build):
/// progressively reveals faces over `progress in [0.0, 1.0]`.
#[derive(Debug, Clone)]
pub struct BuildModifier {
    pub enabled: bool,
    pub progress: f32,
    pub randomize: bool,
    pub seed: u32,
}

impl Default for BuildModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            progress: 0.5,
            randomize: false,
            seed: 1,
        }
    }
}

impl BuildModifier {
    #[must_use]
    pub fn new(progress: f32) -> Self {
        Self {
            progress: progress.clamp(0.0, 1.0),
            ..Default::default()
        }
    }
}

impl Modifier for BuildModifier {
    fn name(&self) -> &str {
        "Build"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let p = self.progress.clamp(0.0, 1.0);
        if !self.enabled || p >= 1.0 - 1e-6 {
            return Ok(input.clone());
        }
        if p <= 1e-6 || input.faces.is_empty() {
            return Ok(Mesh::new());
        }

        let mut face_keys: Vec<_> = input.faces.keys().collect();
        if self.randomize {
            let seed = self.seed;
            face_keys.sort_by_cached_key(|fk| {
                let raw = format!("{fk:?}");
                let mut h = seed.wrapping_add(0x9E37_79B9);
                for b in raw.as_bytes() {
                    h = h.wrapping_mul(16777619) ^ (*b as u32);
                }
                h
            });
        }
        let keep_count = ((face_keys.len() as f32) * p).round() as usize;

        let mut out = Mesh::new();
        let mut vmap = HashMap::new();
        for &fk in face_keys.iter().take(keep_count) {
            let fverts = input.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let mut new_verts = Vec::with_capacity(fverts.len());
            for vk in fverts {
                let new_vk = *vmap.entry(vk).or_insert_with(|| {
                    let src = &input.vertices[vk];
                    let k = out.add_vertex(src.position);
                    out.vertices[k].uv = src.uv;
                    out.vertices[k].color = src.color;
                    k
                });
                new_verts.push(new_vk);
            }
            let _ = out.add_face(&new_verts);
        }
        out.update_normals();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_build_modifier_when_half_progress_should_reveal_half_faces() {
        let cube = Primitives::create_cube(2.0);
        let modifier = BuildModifier::new(0.5);
        let out = modifier.apply(&cube).expect("build should succeed");
        assert_eq!(out.faces.len(), 3);
    }
}
