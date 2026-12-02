use core_math::Vec3;
use graph_engine::{Command, NodeId, SceneGraph, SceneNode};

/// Command to duplicate a scene node with an optional transform offset and full undo/redo.
#[derive(Debug)]
pub struct DuplicateNodeCommand {
    pub source_id: NodeId,
    pub offset: Vec3,
    pub created_node_id: Option<NodeId>,
    pub cached_duplicate: Option<SceneNode>,
}

impl DuplicateNodeCommand {
    pub fn new(source_id: NodeId, offset: Vec3) -> Self {
        Self {
            source_id,
            offset,
            created_node_id: None,
            cached_duplicate: None,
        }
    }
}

impl Command for DuplicateNodeCommand {
    fn name(&self) -> &str {
        "Duplicate Object (Shift+D)"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(cached) = self.cached_duplicate.as_ref() {
            let parent = cached.parent;
            let id = scene.add_node(cached.duplicate(cached.name.clone(), Vec3::ZERO));
            if let Some(p) = parent {
                scene.set_parent(id, Some(p));
            }
            self.created_node_id = Some(id);
            scene.update_transforms();
            return Ok(());
        }

        let source_node = scene
            .nodes
            .get(self.source_id)
            .ok_or_else(|| "Source node not found in scene".to_string())?;

        let dup_name = format!("{}_copy", source_node.name);
        let dup_node = source_node.duplicate(dup_name.clone(), self.offset);
        let parent = dup_node.parent;
        self.cached_duplicate = Some(dup_node.duplicate(dup_name, Vec3::ZERO));

        let new_id = scene.add_node(dup_node);
        if let Some(p) = parent {
            scene.set_parent(new_id, Some(p));
        }

        self.created_node_id = Some(new_id);
        scene.update_transforms();
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(id) = self.created_node_id.take() {
            scene.remove_node(id);
            scene.update_transforms();
        }
        Ok(())
    }
}

/// Undoable command to remove a scene node and restore it (plus child links) on undo.
#[derive(Debug)]
pub struct DeleteNodeCommand {
    pub node_id: NodeId,
    pub removed_node: Option<SceneNode>,
    pub children: Vec<NodeId>,
}

impl DeleteNodeCommand {
    pub fn new(node_id: NodeId) -> Self {
        Self {
            node_id,
            removed_node: None,
            children: Vec::new(),
        }
    }
}

impl Command for DeleteNodeCommand {
    fn name(&self) -> &str {
        "Delete Object"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let removed = scene
            .remove_node(self.node_id)
            .ok_or_else(|| "Node not found in scene".to_string())?;
        self.children = removed.children.clone();
        self.removed_node = Some(removed);
        scene.update_transforms();
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let mut node = self
            .removed_node
            .take()
            .ok_or_else(|| "No removed node to restore".to_string())?;
        node.children.clear();
        let new_id = scene.add_node(node);
        for &child_id in &self.children {
            if scene.nodes.contains_key(child_id) {
                scene.set_parent(child_id, Some(new_id));
            }
        }
        self.node_id = new_id;
        scene.update_transforms();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;

    #[test]
    fn test_delete_node_command_execute_undo_redo() {
        let mut scene = SceneGraph::new();
        let id = scene.add_node(SceneNode::new_mesh(
            "Cube",
            Transform::IDENTITY,
            Primitives::create_cube(2.0),
        ));
        let mut cmd = DeleteNodeCommand::new(id);
        cmd.execute(&mut scene).unwrap();
        assert!(scene.nodes.is_empty());

        cmd.undo(&mut scene).unwrap();
        assert_eq!(scene.nodes.len(), 1);
        assert!(scene.nodes.contains_key(cmd.node_id));

        cmd.execute(&mut scene).unwrap();
        assert!(scene.nodes.is_empty());
    }
}
