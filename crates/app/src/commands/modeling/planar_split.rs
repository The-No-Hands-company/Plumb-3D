//! Undoable Command for SketchUp-Style Planar Face Auto-Splitting.

use geo_kernel::operators::planar_split::{split_face_with_circle, split_face_with_rect};
use geo_kernel::{FaceKey, Mesh};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarSplitShape {
    Rectangle,
    Circle,
}

#[derive(Debug)]
pub struct PlanarSplitFaceCommand {
    pub node_id: NodeId,
    pub face: FaceKey,
    pub shape: PlanarSplitShape,
    pub ratio: f32,
    pub created_inner_face: Option<FaceKey>,
    pub old_mesh: Option<Mesh>,
}

impl Command for PlanarSplitFaceCommand {
    fn name(&self) -> &str {
        "Planar Split Face"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get_mut(self.node_id)
            .ok_or_else(|| "Node not found".to_string())?;
        let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        else {
            return Err("Node is not a mesh".to_string());
        };
        if self.old_mesh.is_none() {
            self.old_mesh = Some(base_mesh.clone());
        }
        let (inner, _ring) = match self.shape {
            PlanarSplitShape::Rectangle => split_face_with_rect(base_mesh, self.face, self.ratio, self.ratio),
            PlanarSplitShape::Circle => split_face_with_circle(base_mesh, self.face, self.ratio, 12),
        }
        .map_err(|e| format!("{:?}", e))?;
        self.created_inner_face = Some(inner);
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
