use core_math::{Transform, Vec3};
use geo_kernel::{Mesh, Modifier, PivotMode};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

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

/// Undoable command to append a modifier onto a mesh node's `ModifierStack`.
#[derive(Debug)]
pub struct AddModifierCommand {
    pub node_id: NodeId,
    pub label: &'static str,
    pub modifier: Option<Box<dyn Modifier>>,
    pub added_index: Option<usize>,
}

impl AddModifierCommand {
    pub fn new(node_id: NodeId, label: &'static str, modifier: Box<dyn Modifier>) -> Self {
        Self {
            node_id,
            label,
            modifier: Some(modifier),
            added_index: None,
        }
    }
}

impl Command for AddModifierCommand {
    fn name(&self) -> &str {
        self.label
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let modifier = self
            .modifier
            .take()
            .ok_or_else(|| "Modifier already applied".to_string())?;
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Node not found".to_string())?;
        let NodeData::Mesh {
            modifier_stack,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            self.modifier = Some(modifier);
            return Err("Node is not a mesh".into());
        };
        modifier_stack.add_modifier(modifier);
        self.added_index = Some(modifier_stack.modifiers().len() - 1);
        *cached_render_mesh = None;
        scene.mark_dirty(self.node_id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let idx = self
            .added_index
            .take()
            .ok_or_else(|| "No added modifier index".to_string())?;
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Node not found".to_string())?;
        let NodeData::Mesh {
            modifier_stack,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            return Err("Node is not a mesh".into());
        };
        if idx < modifier_stack.modifiers().len() {
            self.modifier = Some(modifier_stack.remove_modifier(idx));
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
        }
        Ok(())
    }
}

/// Undoable command to relocate a mesh node's local origin/pivot while preserving world position.
#[derive(Debug)]
pub struct SetOriginCommand {
    pub node_id: NodeId,
    pub mode: PivotMode,
    pub old_mesh: Option<Mesh>,
    pub old_transform: Option<Transform>,
}

impl SetOriginCommand {
    pub fn new(node_id: NodeId, mode: PivotMode) -> Self {
        Self {
            node_id,
            mode,
            old_mesh: None,
            old_transform: None,
        }
    }
}

impl Command for SetOriginCommand {
    fn name(&self) -> &str {
        "Set Object Origin"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Node not found".to_string())?;
        if self.old_transform.is_none() {
            self.old_transform = Some(node.local_transform);
        }
        let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            return Err("Node is not a mesh".into());
        };
        if self.old_mesh.is_none() {
            self.old_mesh = Some(base_mesh.clone());
        }
        let report = base_mesh.set_pivot(self.mode);
        let world_shift = node.local_transform.rotation * (node.local_transform.scale * report.pivot);
        node.local_transform.translation += world_shift;
        *cached_render_mesh = None;
        scene.mark_dirty(self.node_id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Node not found".to_string())?;
        if let Some(t) = self.old_transform {
            node.local_transform = t;
        }
        if let (
            Some(prev),
            NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            },
        ) = (&self.old_mesh, &mut node.data)
        {
            *base_mesh = prev.clone();
            *cached_render_mesh = None;
        }
        scene.mark_dirty(self.node_id);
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

    #[test]
    fn test_add_modifier_command_execute_undo_redo() {
        let mut scene = SceneGraph::new();
        let id = scene.add_node(SceneNode::new_mesh(
            "Cube",
            Transform::IDENTITY,
            Primitives::create_cube(2.0),
        ));
        let mut cmd = AddModifierCommand::new(
            id,
            "Add Mirror X",
            Box::new(geo_kernel::MirrorModifier::new(geo_kernel::MirrorAxis::X)),
        );
        cmd.execute(&mut scene).unwrap();
        if let NodeData::Mesh { modifier_stack, .. } = &scene.nodes[id].data {
            assert_eq!(modifier_stack.modifiers().len(), 1);
        }
        cmd.undo(&mut scene).unwrap();
        if let NodeData::Mesh { modifier_stack, .. } = &scene.nodes[id].data {
            assert_eq!(modifier_stack.modifiers().len(), 0);
        }
        cmd.execute(&mut scene).unwrap();
        if let NodeData::Mesh { modifier_stack, .. } = &scene.nodes[id].data {
            assert_eq!(modifier_stack.modifiers().len(), 1);
        }
    }

    #[test]
    fn test_set_origin_command_execute_undo() {
        let mut scene = SceneGraph::new();
        let mut mesh = Primitives::create_cube(2.0);
        mesh.translate_mesh(Vec3::new(0.0, 1.0, 0.0));
        let id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, mesh));
        let mut cmd = SetOriginCommand::new(id, PivotMode::BBoxCenter);
        cmd.execute(&mut scene).unwrap();
        assert!((scene.nodes[id].local_transform.translation.y - 1.0).abs() < 1e-4);
        cmd.undo(&mut scene).unwrap();
        assert!(scene.nodes[id].local_transform.translation.y.abs() < 1e-4);
    }
}
