use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use std::collections::HashSet;

/// Non-destructive Edge Split Modifier (Blender Edge Split):
/// duplicates vertices along edges sharper than `angle_deg` or flagged `is_sharp`.
#[derive(Debug, Clone)]
pub struct EdgeSplitModifier {
    pub enabled: bool,
    pub use_edge_angle: bool,
    pub split_angle_deg: f32,
    pub use_edge_sharp: bool,
}

impl Default for EdgeSplitModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            use_edge_angle: true,
            split_angle_deg: 30.0,
            use_edge_sharp: true,
        }
    }
}

impl EdgeSplitModifier {
    /// Creates an `EdgeSplitModifier` with the given dihedral threshold in degrees.
    #[must_use]
    pub fn new(split_angle_deg: f32) -> Self {
        Self {
            split_angle_deg: split_angle_deg.clamp(0.0, 180.0),
            ..Default::default()
        }
    }
}

impl Modifier for EdgeSplitModifier {
    fn name(&self) -> &str {
        "Edge Split"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || (!self.use_edge_angle && !self.use_edge_sharp) {
            return Ok(input.clone());
        }

        let cos_threshold = self.split_angle_deg.clamp(0.0, 180.0).to_radians().cos();
        let mut sharp_verts = HashSet::new();

        for edge in input.edges.values() {
            let mut split = self.use_edge_sharp && edge.is_sharp;
            let he = &input.half_edges[edge.half_edge];
            if !split && self.use_edge_angle {
                if let (Some(f0), Some(f1)) = (
                    he.face.and_then(|fk| input.faces.get(fk)),
                    input
                        .half_edges
                        .get(he.twin)
                        .and_then(|th| th.face)
                        .and_then(|fk| input.faces.get(fk)),
                ) {
                    if f0.normal.dot(f1.normal) < cos_threshold {
                        split = true;
                    }
                }
            }
            if split {
                sharp_verts.insert(he.origin);
                sharp_verts.insert(he.target);
            }
        }

        if sharp_verts.is_empty() {
            return Ok(input.clone());
        }

        let mut out = Mesh::new();
        let mut shared_map = std::collections::HashMap::new();
        for fk in input.faces.keys() {
            let fverts = input.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let mut new_face_verts = Vec::with_capacity(fverts.len());
            for vk in fverts {
                let src_v = &input.vertices[vk];
                let new_vk = if sharp_verts.contains(&vk) {
                    let k = out.add_vertex(src_v.position);
                    out.vertices[k].uv = src_v.uv;
                    out.vertices[k].color = src_v.color;
                    k
                } else {
                    *shared_map.entry(vk).or_insert_with(|| {
                        let k = out.add_vertex(src_v.position);
                        out.vertices[k].uv = src_v.uv;
                        out.vertices[k].color = src_v.color;
                        k
                    })
                };
                new_face_verts.push(new_vk);
            }
            let _ = out.add_face(&new_face_verts);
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
    fn test_edge_split_modifier_when_cube_should_split_90_deg_corners() {
        let cube = Primitives::create_cube(2.0);
        let modifier = EdgeSplitModifier::new(45.0);
        let out = modifier.apply(&cube).expect("edge split should succeed");
        assert_eq!(out.faces.len(), 6);
        assert_eq!(out.vertices.len(), 24);
    }
}
