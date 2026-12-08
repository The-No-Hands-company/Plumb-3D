//! Delta-compressed vertex displacement undo/redo command (Blueprint L14–L15).
//!
//! Stores only `(VertexKey, old_pos, new_pos)` deltas instead of cloning the full `Mesh`.

use core_math::Vec3;
use geo_kernel::VertexKey;
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

#[derive(Debug)]
pub struct DeltaVertexCommand {
    pub node_id: NodeId,
    pub label: String,
    /// `(vertex_key, old_position, new_position)`
    pub deltas: Vec<(VertexKey, Vec3, Vec3)>,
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
        }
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
}
