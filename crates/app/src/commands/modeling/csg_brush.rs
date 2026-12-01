//! Undoable Command for Live CSG Brush Tree Evaluation & Baking.

use geo_kernel::{CsgBrushTree, Mesh};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

/// Evaluates a `CsgBrushTree` and writes the resulting mesh onto `node_id` with full undo/redo.
#[derive(Debug)]
pub struct EvaluateCsgTreeCommand {
    pub node_id: NodeId,
    pub new_mesh: Mesh,
    pub old_mesh: Option<Mesh>,
}

impl EvaluateCsgTreeCommand {
    pub fn from_tree(node_id: NodeId, tree: &CsgBrushTree) -> Self {
        Self {
            node_id,
            new_mesh: tree.evaluate_to_mesh(),
            old_mesh: None,
        }
    }
}

impl Command for EvaluateCsgTreeCommand {
    fn name(&self) -> &str {
        "Evaluate CSG Brush Tree"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "CSG target node not found".to_string())?;
        let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            return Err("CSG target node is not a mesh".to_string());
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
        let Some(ref prev) = self.old_mesh else {
            return Ok(());
        };
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "CSG target node not found".to_string())?;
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
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::{vec3, Transform};
    use geo_kernel::{CsgBrushShape, CsgOp};
    use graph_engine::SceneNode;

    #[test]
    fn test_evaluate_csg_tree_command_undo_redo() {
        let mut scene = SceneGraph::new();
        let id = scene.add_node(SceneNode::new_mesh(
            "CSG_Solid",
            Transform::IDENTITY,
            Mesh::new(),
        ));
        let mut tree = CsgBrushTree::new();
        tree.add_brush(
            "Base",
            CsgOp::Union,
            CsgBrushShape::Box {
                half_extents: vec3(1.0, 1.0, 1.0),
            },
            vec3(0.0, 0.0, 0.0),
        );
        let mut cmd = EvaluateCsgTreeCommand::from_tree(id, &tree);
        cmd.execute(&mut scene).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert_eq!(base_mesh.faces.len(), 6);
        }
        cmd.undo(&mut scene).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert_eq!(base_mesh.faces.len(), 0);
        }
    }
}
