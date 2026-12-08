use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use std::collections::HashMap;

/// Non-destructive Mask Modifier (Blender Mask):
/// hides/removes faces whose vertices fall below `threshold` in `vertex_group`.
#[derive(Debug, Clone)]
pub struct MaskModifier {
    pub enabled: bool,
    pub vertex_group: String,
    pub threshold: f32,
    pub invert: bool,
}

impl Default for MaskModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            vertex_group: String::from("Mask"),
            threshold: 0.5,
            invert: false,
        }
    }
}

impl MaskModifier {
    #[must_use]
    pub fn new(vertex_group: impl Into<String>, threshold: f32, invert: bool) -> Self {
        Self {
            enabled: true,
            vertex_group: vertex_group.into(),
            threshold: threshold.clamp(0.0, 1.0),
            invert,
        }
    }
}

impl Modifier for MaskModifier {
    fn name(&self) -> &str {
        "Mask"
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
        let Some(vg) = input.vertex_groups.iter().find(|g| g.name == self.vertex_group) else {
            return Ok(input.clone());
        };

        let mut out = Mesh::new();
        let mut vmap = HashMap::new();
        for fk in input.faces.keys() {
            let fverts = input.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let any_above = fverts.iter().any(|&vk| vg.get_weight(vk) >= self.threshold);
            let keep = if self.invert { !any_above } else { any_above };
            if !keep {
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
    use crate::mesh::VertexGroup;
    use crate::primitives::Primitives;

    #[test]
    fn test_mask_modifier_when_group_assigned_should_filter_faces() {
        let mut cube = Primitives::create_cube(2.0);
        let mut vg = VertexGroup::new("KeepTop");
        for (vk, v) in &cube.vertices {
            if v.position.y > 0.0 {
                vg.set_weight(vk, 1.0);
            }
        }
        cube.vertex_groups.push(vg);

        let modifier = MaskModifier::new("KeepTop", 0.5, false);
        let out = modifier.apply(&cube).expect("mask should succeed");
        assert!(out.faces.len() < 6);
        assert!(!out.faces.is_empty());
    }
}
