//! Delta-compressed vertex displacement undo/redo command (Blueprint L14–L15).
//!
//! Stores only `(VertexKey, old_pos, new_pos)` deltas instead of cloning the full `Mesh`.

use core_math::Vec3;
use geo_kernel::{Mesh, VertexKey};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

#[derive(Debug)]
pub struct DeltaVertexCommand {
    pub node_id: NodeId,
    pub label: String,
    /// `(vertex_key, old_position, new_position)`
    pub deltas: Vec<(VertexKey, Vec3, Vec3)>,
    /// `(vertex_key, old_mask, new_mask)`
    pub mask_deltas: Vec<(VertexKey, f32, f32)>,
    /// `(vertex_key, old_color, new_color)`
    pub color_deltas: Vec<(VertexKey, [f32; 4], [f32; 4])>,
}

impl DeltaVertexCommand {
    #[must_use]
    pub fn new(
        node_id: NodeId,
        label: impl Into<String>,
        deltas: Vec<(VertexKey, Vec3, Vec3)>,
    ) -> Self {
        Self {
            node_id,
            label: label.into(),
            deltas,
            mask_deltas: Vec::new(),
            color_deltas: Vec::new(),
        }
    }

    /// Builds a sparse O(touched) undo command by diffing `old_mesh` and `new_mesh`.
    /// Returns `None` if vertex counts or keys differ (e.g. DynTopo or VDB remesh).
    #[must_use]
    pub fn from_mesh_diff(
        node_id: NodeId,
        label: impl Into<String>,
        old_mesh: &Mesh,
        new_mesh: &Mesh,
    ) -> Option<Self> {
        if old_mesh.vertices.len() != new_mesh.vertices.len() {
            return None;
        }
        let mut deltas = Vec::new();
        let mut mask_deltas = Vec::new();
        let mut color_deltas = Vec::new();
        for (vk, old_v) in &old_mesh.vertices {
            let new_v = new_mesh.vertices.get(vk)?;
            if (old_v.position - new_v.position).length_squared() > 1e-12 {
                deltas.push((vk, old_v.position, new_v.position));
            }
            if (old_v.sculpt_mask - new_v.sculpt_mask).abs() > 1e-6 {
                mask_deltas.push((vk, old_v.sculpt_mask, new_v.sculpt_mask));
            }
            if old_v
                .color
                .iter()
                .zip(new_v.color.iter())
                .any(|(a, b)| (a - b).abs() > 1e-5)
            {
                color_deltas.push((vk, old_v.color, new_v.color));
            }
        }
        Some(Self {
            node_id,
            label: label.into(),
            deltas,
            mask_deltas,
            color_deltas,
        })
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.deltas.is_empty() && self.mask_deltas.is_empty() && self.color_deltas.is_empty()
    }

    fn apply_positions(&self, scene: &mut SceneGraph, forward: bool) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        match &mut node.data {
            NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } => {
                for &(vk, old_pos, new_pos) in &self.deltas {
                    if let Some(v) = base_mesh.vertices.get_mut(vk) {
                        let target = if forward { new_pos } else { old_pos };
                        if target.is_finite() {
                            v.position = target;
                        }
                    }
                }
                for &(vk, old_mask, new_mask) in &self.mask_deltas {
                    if let Some(v) = base_mesh.vertices.get_mut(vk) {
                        v.sculpt_mask = if forward { new_mask } else { old_mask };
                    }
                }
                for &(vk, old_color, new_color) in &self.color_deltas {
                    if let Some(v) = base_mesh.vertices.get_mut(vk) {
                        v.color = if forward { new_color } else { old_color };
                    }
                }
                base_mesh.update_normals();
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            }
            _ => Err("Node is not a mesh".into()),
        }
    }
}

impl Command for DeltaVertexCommand {
    fn name(&self) -> &str {
        &self.label
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        self.apply_positions(scene, true)
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        self.apply_positions(scene, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_delta_vertex_command_when_executed_and_undone_should_restore_exact_positions() {
        let mut scene = SceneGraph::new();
        let cube = Primitives::create_cube(1.0);
        let first_vk = cube.vertices.keys().next().expect("vertex");
        let orig_pos = cube.vertices[first_vk].position;
        let new_pos = orig_pos + Vec3::new(0.0, 3.0, 0.0);

        let id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, cube));
        let mut cmd = DeltaVertexCommand::new(id, "Move Vertex", vec![(first_vk, orig_pos, new_pos)]);

        cmd.execute(&mut scene).expect("execute");
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert!((base_mesh.vertices[first_vk].position - new_pos).length() < 1e-5);
        }

        cmd.undo(&mut scene).expect("undo");
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert!((base_mesh.vertices[first_vk].position - orig_pos).length() < 1e-5);
        }
    }

    #[test]
    fn test_from_mesh_diff_when_undone_should_restore_position_mask_and_color() {
        let mut scene = SceneGraph::new();
        let before = Primitives::create_cube(1.0);
        let id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, before.clone()));
        let mut after = before.clone();
        let vk = after.vertices.keys().next().expect("vertex");
        after.vertices[vk].position += Vec3::new(0.0, 0.5, 0.0);
        after.vertices[vk].sculpt_mask = 0.8;
        after.vertices[vk].color = [0.2, 0.4, 0.6, 1.0];

        let mut cmd =
            DeltaVertexCommand::from_mesh_diff(id, "Sculpt: Draw", &before, &after).expect("diff");
        assert_eq!(cmd.deltas.len(), 1);
        assert_eq!(cmd.mask_deltas.len(), 1);
        assert_eq!(cmd.color_deltas.len(), 1);

        if let NodeData::Mesh { base_mesh, .. } = &mut scene.nodes[id].data {
            *base_mesh = after.clone();
        }
        cmd.undo(&mut scene).expect("undo");
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert!((base_mesh.vertices[vk].position - before.vertices[vk].position).length() < 1e-5);
            assert!((base_mesh.vertices[vk].sculpt_mask - before.vertices[vk].sculpt_mask).abs() < 1e-5);
            assert_eq!(base_mesh.vertices[vk].color, before.vertices[vk].color);
        }
        cmd.execute(&mut scene).expect("redo");
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert!((base_mesh.vertices[vk].position - after.vertices[vk].position).length() < 1e-5);
            assert!((base_mesh.vertices[vk].sculpt_mask - 0.8).abs() < 1e-5);
            assert_eq!(base_mesh.vertices[vk].color, [0.2, 0.4, 0.6, 1.0]);
        }
    }
}
