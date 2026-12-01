//! Undoable Command for 3D Spline-Cage Patch Skinning.

use core_math::Transform;
use geo_kernel::{Mesh, SplineCage};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

/// Skins a `SplineCage` into a new Coons-patch mesh node with undo/redo support.
#[derive(Debug)]
pub struct SkinSplineCageCommand {
    pub name: String,
    pub mesh: Mesh,
    pub created_id: Option<NodeId>,
}

impl SkinSplineCageCommand {
    pub fn from_cage(name: impl Into<String>, cage: &SplineCage, resolution: usize) -> Self {
        Self {
            name: name.into(),
            mesh: cage.skin_cage_to_mesh(resolution),
            created_id: None,
        }
    }
}

impl Command for SkinSplineCageCommand {
    fn name(&self) -> &str {
        "Skin 3D Spline Cage"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if self.mesh.faces.is_empty() {
            return Err("No closed 3- or 4-sided spline loops found to skin.".to_string());
        }
        let id = scene.add_node(SceneNode::new_mesh(
            self.name.clone(),
            Transform::IDENTITY,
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

/// Collects all `NodeData::Curve` splines from the scene and builds a `SplineCage`.
pub fn build_cage_from_scene_curves(scene: &SceneGraph) -> SplineCage {
    let mut polylines = Vec::new();
    for node in scene.nodes.values() {
        if let NodeData::Curve { spline, .. } = &node.data {
            let mat = node.local_transform.to_matrix();
            let pts: Vec<_> = spline
                .sample(12)
                .into_iter()
                .map(|p| mat.transform_point3(p))
                .collect();
            if pts.len() >= 2 {
                polylines.push(pts);
            }
        }
    }
    SplineCage::from_polylines(&polylines, 0.15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skin_spline_cage_command_lifecycle() {
        let mut scene = SceneGraph::new();
        let cage = SplineCage::demo_dome();
        let mut cmd = SkinSplineCageCommand::from_cage("DomePatch", &cage, 4);
        cmd.execute(&mut scene).unwrap();
        let id = cmd.created_id.unwrap();
        assert!(scene.nodes.contains_key(id));
        cmd.undo(&mut scene).unwrap();
        assert!(!scene.nodes.contains_key(id));
    }
}
