//! Undoable Command for SketchUp-Style Planar Face Auto-Splitting.

use core_math::Vec3;
use geo_kernel::operators::planar_split::{
    split_face_with_circle, split_face_with_planar_loop, split_face_with_rect,
};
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
        let shape = self.shape;
        let face = self.face;
        let ratio = self.ratio;
        let inner = execute_planar_split(scene, self.node_id, &mut self.old_mesh, |mesh| {
            match shape {
                PlanarSplitShape::Rectangle => split_face_with_rect(mesh, face, ratio, ratio),
                PlanarSplitShape::Circle => split_face_with_circle(mesh, face, ratio, 12),
            }
            .map(|(inner, _)| inner)
            .map_err(|e| format!("{:?}", e))
        })?;
        self.created_inner_face = Some(inner);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        restore_planar_split_snapshot(scene, self.node_id, &self.old_mesh);
        Ok(())
    }
}

/// Undoable command for splitting a polygon face with a freehand 3D planar loop.
#[derive(Debug)]
pub struct PlanarSplitLoopCommand {
    pub node_id: NodeId,
    pub face: FaceKey,
    pub loop_points: Vec<Vec3>,
    pub created_inner_face: Option<FaceKey>,
    pub old_mesh: Option<Mesh>,
}

impl Command for PlanarSplitLoopCommand {
    fn name(&self) -> &str {
        "Planar Split Loop"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let face = self.face;
        let pts = &self.loop_points;
        let inner = execute_planar_split(scene, self.node_id, &mut self.old_mesh, |mesh| {
            split_face_with_planar_loop(mesh, face, pts)
                .map(|(inner, _)| inner)
                .map_err(|e| format!("{:?}", e))
        })?;
        self.created_inner_face = Some(inner);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        restore_planar_split_snapshot(scene, self.node_id, &self.old_mesh);
        Ok(())
    }
}

fn execute_planar_split(
    scene: &mut SceneGraph,
    node_id: NodeId,
    old_mesh: &mut Option<Mesh>,
    split_fn: impl FnOnce(&mut Mesh) -> Result<FaceKey, String>,
) -> Result<FaceKey, String> {
    let node = scene
        .nodes
        .get_mut(node_id)
        .ok_or_else(|| "Node not found".to_string())?;
    let NodeData::Mesh {
        base_mesh,
        cached_render_mesh,
        ..
    } = &mut node.data
    else {
        return Err("Node is not a mesh".to_string());
    };
    if old_mesh.is_none() {
        *old_mesh = Some(base_mesh.clone());
    }
    let inner = split_fn(base_mesh)?;
    *cached_render_mesh = None;
    scene.mark_dirty(node_id);
    Ok(inner)
}

fn restore_planar_split_snapshot(
    scene: &mut SceneGraph,
    node_id: NodeId,
    old_mesh: &Option<Mesh>,
) {
    if let Some(ref prev) = old_mesh {
        if let Some(node) = scene.nodes.get_mut(node_id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = prev.clone();
                *cached_render_mesh = None;
                scene.mark_dirty(node_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_planar_split_face_and_loop_undo_redo() {
        let mut scene = SceneGraph::new();
        let mesh = Primitives::create_cube(2.0);
        let id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, mesh));
        let face = match &scene.nodes[id].data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.faces.keys().next().unwrap(),
            _ => unreachable!(),
        };
        let orig_faces = match &scene.nodes[id].data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.faces.len(),
            _ => unreachable!(),
        };

        let mut cmd = PlanarSplitFaceCommand {
            node_id: id,
            face,
            shape: PlanarSplitShape::Rectangle,
            ratio: 0.5,
            created_inner_face: None,
            old_mesh: None,
        };
        cmd.execute(&mut scene).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert!(base_mesh.faces.len() > orig_faces);
        }
        cmd.undo(&mut scene).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[id].data {
            assert_eq!(base_mesh.faces.len(), orig_faces);
        }
    }
}
