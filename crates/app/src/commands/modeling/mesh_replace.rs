//! Shared Undoable Commands for Replacing or Spawning a Mesh Node.

use core_math::Transform;
use geo_kernel::Mesh;
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

/// Replaces the `base_mesh` on an existing mesh node with full undo/redo.
#[derive(Debug)]
pub struct ReplaceNodeMeshCommand {
    pub label: &'static str,
    pub node_id: NodeId,
    pub new_mesh: Mesh,
    pub old_mesh: Option<Mesh>,
}

impl Command for ReplaceNodeMeshCommand {
    fn name(&self) -> &str {
        self.label
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Target mesh node not found".to_string())?;
        let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            return Err("Target node is not a mesh".to_string());
        };
        if self.old_mesh.is_none() {
            self.old_mesh = Some(base_mesh.clone());
        }
        *base_mesh = self.new_mesh.clone();
        *cached_render_mesh = None;
        scene.mark_dirty(self.node_id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(ref prev) = self.old_mesh {
            if let Some(node) = scene.nodes.get_mut(self.node_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = prev.clone();
                    *cached_render_mesh = None;
                    scene.mark_dirty(self.node_id);
                }
            }
        }
        Ok(())
    }
}

/// Spawns a new mesh node into the scene with full undo/redo.
#[derive(Debug)]
pub struct SpawnNamedMeshCommand {
    pub name: String,
    pub transform: Transform,
    pub mesh: Mesh,
    pub created_id: Option<NodeId>,
}

impl Command for SpawnNamedMeshCommand {
    fn name(&self) -> &str {
        &self.name
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let id = scene.add_node(SceneNode::new_mesh(
            self.name.clone(),
            self.transform,
            self.mesh.clone(),
        ));
        self.created_id = Some(id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(id) = self.created_id.take() {
            scene.remove_node(id);
        }
        Ok(())
    }
}
