use crate::mesh::{Mesh, MeshError, VertexKey};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use std::collections::HashMap;

/// Non-destructive Laplacian Deform Modifier (Blender Laplacian Deform):
/// smoothly propagates handle displacements from a pinned `vertex_group` while
/// preserving local differential shape via iterative Laplacian relaxation.
#[derive(Debug, Clone)]
pub struct LaplacianDeformModifier {
    pub enabled: bool,
    pub anchor_group: String,
    pub handle_offset: Vec3,
    pub iterations: usize,
    pub lambda: f32,
}

impl Default for LaplacianDeformModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            anchor_group: String::from("Pin"),
            handle_offset: Vec3::new(0.0, 0.25, 0.0),
            iterations: 8,
            lambda: 0.6,
        }
    }
}

impl LaplacianDeformModifier {
    #[must_use]
    pub fn new(
        anchor_group: impl Into<String>,
        handle_offset: Vec3,
        iterations: usize,
        lambda: f32,
    ) -> Self {
        Self {
            enabled: true,
            anchor_group: anchor_group.into(),
            handle_offset,
            iterations: iterations.clamp(1, 64),
            lambda: lambda.clamp(0.05, 1.0),
        }
    }
}

impl Modifier for LaplacianDeformModifier {
    fn name(&self) -> &str {
        "Laplacian Deform"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || self.handle_offset.length_squared() < 1e-8 {
            return Ok(input.clone());
        }
        let Some(vg) = input.vertex_groups.iter().find(|g| g.name == self.anchor_group) else {
            return Ok(input.clone());
        };

        let mut out = input.clone();
        let mut adj: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
        for he in out.half_edges.values() {
            adj.entry(he.origin).or_default().push(he.target);
        }

        // Apply handle offset to anchored vertices and compute initial differential deltas.
        let mut deltas: HashMap<VertexKey, Vec3> = HashMap::with_capacity(out.vertices.len());
        for (vk, v) in &input.vertices {
            let nbrs = adj.get(&vk).map(Vec::as_slice).unwrap_or(&[]);
            if nbrs.is_empty() {
                deltas.insert(vk, Vec3::ZERO);
                continue;
            }
            let avg = nbrs
                .iter()
                .filter_map(|n| input.vertices.get(*n).map(|nv| nv.position))
                .fold(Vec3::ZERO, |acc, p| acc + p)
                / (nbrs.len() as f32);
            deltas.insert(vk, v.position - avg);
        }

        let mut pinned = HashMap::new();
        for (vk, v) in &mut out.vertices {
            let w = vg.get_weight(vk).clamp(0.0, 1.0);
            if w > 0.0 {
                v.position += self.handle_offset * w;
                pinned.insert(vk, v.position);
            }
        }

        let keys: Vec<VertexKey> = out.vertices.keys().collect();
        for _ in 0..self.iterations.clamp(1, 64) {
            let mut next_pos = HashMap::with_capacity(keys.len());
            for &vk in &keys {
                if let Some(&pin_p) = pinned.get(&vk) {
                    next_pos.insert(vk, pin_p);
                    continue;
                }
                let nbrs = adj.get(&vk).map(Vec::as_slice).unwrap_or(&[]);
                if nbrs.is_empty() {
                    continue;
                }
                let avg = nbrs
                    .iter()
                    .filter_map(|n| out.vertices.get(*n).map(|nv| nv.position))
                    .fold(Vec3::ZERO, |acc, p| acc + p)
                    / (nbrs.len() as f32);
                let target = avg + deltas.get(&vk).copied().unwrap_or(Vec3::ZERO);
                let cur = out.vertices[vk].position;
                next_pos.insert(vk, cur.lerp(target, self.lambda));
            }
            for (vk, pos) in next_pos {
                if let Some(v) = out.vertices.get_mut(vk) {
                    v.position = pos;
                }
            }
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
    fn test_laplacian_deform_modifier_when_pinned_should_propagate_smoothly() {
        let mut plane = Primitives::create_plane(4.0, 4.0, 4, 4);
        let mut vg = VertexGroup::new("Pin");
        let center_vk = plane
            .vertices
            .iter()
            .min_by(|(_, a), (_, b)| a.position.length_squared().total_cmp(&b.position.length_squared()))
            .map(|(vk, _)| vk)
            .expect("plane has vertices");
        vg.set_weight(center_vk, 1.0);
        plane.vertex_groups.push(vg);

        let modifier = LaplacianDeformModifier::new("Pin", Vec3::new(0.0, 1.0, 0.0), 6, 0.7);
        let out = modifier.apply(&plane).expect("laplacian deform should succeed");
        assert!((out.vertices[center_vk].position.y - 1.0).abs() < 1e-4);
        assert!(out.vertices.values().filter(|v| v.position.y > 0.05).count() > 1);
    }
}
