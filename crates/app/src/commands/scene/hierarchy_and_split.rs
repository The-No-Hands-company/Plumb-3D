use core_math::Transform;
use geo_kernel::{FaceKey, Mesh};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

#[derive(Debug)]

pub struct TransformCommand {
    pub node_id: NodeId,
    pub old_transform: Transform,
    pub new_transform: Transform,
}

impl Command for TransformCommand {
    fn name(&self) -> &str {
        "Transform Object"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(node) = scene.nodes.get_mut(self.node_id) {
            node.local_transform = self.new_transform;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node not found".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(node) = scene.nodes.get_mut(self.node_id) {
            node.local_transform = self.old_transform;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node not found".into())
        }
    }
}

#[derive(Debug)]
pub struct SetParentCommand {
    pub child_id: NodeId,
    pub new_parent: Option<NodeId>,
    pub old_parent: Option<NodeId>,
}

impl Command for SetParentCommand {
    fn name(&self) -> &str {
        "Parent Hierarchy"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if self.old_parent.is_none() {
            if let Some(child) = scene.nodes.get(self.child_id) {
                self.old_parent = child.parent;
            }
        }
        scene.set_parent(self.child_id, self.new_parent);
        scene.update_transforms();
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        scene.set_parent(self.child_id, self.old_parent);
        scene.update_transforms();
        Ok(())
    }
}

#[derive(Debug)]
pub struct JoinMeshesCommand {
    pub target_id: NodeId,
    pub source_id: NodeId,
    pub old_target_mesh: Option<Mesh>,
    pub source_name: String,
    pub source_transform: Transform,
    pub source_base_mesh: Option<Mesh>,
}

impl Command for JoinMeshesCommand {
    fn name(&self) -> &str {
        "Join Meshes (Ctrl+J)"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        scene.update_transforms();

        let (src_name, src_trans, src_mesh, src_world) = {
            let source_node = scene
                .nodes
                .get(self.source_id)
                .ok_or("Source node not found")?;
            match &source_node.data {
                NodeData::Mesh { base_mesh, .. } => (
                    source_node.name.clone(),
                    source_node.local_transform,
                    base_mesh.clone(),
                    source_node.world_matrix,
                ),
                _ => return Err("Source node is not a mesh".into()),
            }
        };

        self.source_name = src_name;
        self.source_transform = src_trans;
        self.source_base_mesh = Some(src_mesh.clone());

        let target_node = scene
            .nodes
            .get_mut(self.target_id)
            .ok_or("Target node not found")?;
        let rel_transform = target_node.world_matrix.inverse() * src_world;

        match &mut target_node.data {
            NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } => {
                if self.old_target_mesh.is_none() {
                    self.old_target_mesh = Some(base_mesh.clone());
                }
                base_mesh
                    .join(&src_mesh, rel_transform)
                    .map_err(|e| format!("Join failed: {:?}", e))?;
                *cached_render_mesh = None;
            }
            _ => return Err("Target node is not a mesh".into()),
        }

        scene.remove_node(self.source_id);
        scene.mark_dirty(self.target_id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old_mesh) = &self.old_target_mesh {
            if let Some(target_node) = scene.nodes.get_mut(self.target_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut target_node.data
                {
                    *base_mesh = old_mesh.clone();
                    *cached_render_mesh = None;
                }
                scene.mark_dirty(self.target_id);
            }
        }

        if let Some(src_mesh) = self.source_base_mesh.clone() {
            let restored_node =
                SceneNode::new_mesh(&self.source_name, self.source_transform, src_mesh);
            let id = scene.add_node(restored_node);
            self.source_id = id;
        }

        Ok(())
    }
}

#[derive(Debug)]
pub struct SeparateLoosePartsCommand {
    pub source_id: NodeId,
    pub created_node_ids: Vec<NodeId>,
    pub old_source_mesh: Option<Mesh>,
}

impl Command for SeparateLoosePartsCommand {
    fn name(&self) -> &str {
        "Separate by Loose Parts"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let (source_name, source_trans, parent_id, parts) = {
            let source_node = scene
                .nodes
                .get_mut(self.source_id)
                .ok_or("Source node not found")?;
            match &mut source_node.data {
                NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } => {
                    if self.old_source_mesh.is_none() {
                        self.old_source_mesh = Some(base_mesh.clone());
                    }
                    let parts = base_mesh
                        .separate_loose_parts()
                        .map_err(|e| format!("Separate loose parts failed: {:?}", e))?;
                    if parts.len() <= 1 {
                        return Ok(());
                    }
                    *base_mesh = parts[0].clone();
                    *cached_render_mesh = None;
                    (
                        source_node.name.clone(),
                        source_node.local_transform,
                        source_node.parent,
                        parts[1..].to_vec(),
                    )
                }
                _ => return Err("Source node is not a mesh".into()),
            }
        };

        scene.mark_dirty(self.source_id);

        self.created_node_ids.clear();
        for (i, part_mesh) in parts.into_iter().enumerate() {
            let new_name = format!("{}_part_{}", source_name, i + 2);
            let mut new_node = SceneNode::new_mesh(new_name, source_trans, part_mesh);
            new_node.parent = parent_id;
            let new_id = scene.add_node(new_node);
            self.created_node_ids.push(new_id);
        }

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        for &created_id in &self.created_node_ids {
            scene.remove_node(created_id);
        }
        self.created_node_ids.clear();

        if let Some(old_mesh) = &self.old_source_mesh {
            if let Some(node) = scene.nodes.get_mut(self.source_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = old_mesh.clone();
                    *cached_render_mesh = None;
                }
                scene.mark_dirty(self.source_id);
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct SeparateByMaterialCommand {
    pub source_id: NodeId,
    pub created_node_ids: Vec<NodeId>,
    pub old_source_mesh: Option<Mesh>,
}

impl Command for SeparateByMaterialCommand {
    fn name(&self) -> &str {
        "Separate by Material"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let (source_name, source_trans, parent_id, parts) = {
            let source_node = scene
                .nodes
                .get_mut(self.source_id)
                .ok_or("Source node not found")?;
            match &mut source_node.data {
                NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } => {
                    if self.old_source_mesh.is_none() {
                        self.old_source_mesh = Some(base_mesh.clone());
                    }
                    let parts = base_mesh
                        .separate_by_material()
                        .map_err(|e| format!("Separate by material failed: {:?}", e))?;
                    if parts.len() <= 1 {
                        return Ok(());
                    }
                    *base_mesh = parts[0].1.clone();
                    *cached_render_mesh = None;
                    (
                        source_node.name.clone(),
                        source_node.local_transform,
                        source_node.parent,
                        parts,
                    )
                }
                _ => return Err("Source node is not a mesh".into()),
            }
        };

        scene.mark_dirty(self.source_id);

        self.created_node_ids.clear();
        for (mat_id, part_mesh) in parts.into_iter().skip(1) {
            let new_name = format!("{}_mat_{}", source_name, mat_id);
            let mut new_node = SceneNode::new_mesh(new_name, source_trans, part_mesh);
            new_node.parent = parent_id;
            let new_id = scene.add_node(new_node);
            self.created_node_ids.push(new_id);
        }

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        for &created_id in &self.created_node_ids {
            scene.remove_node(created_id);
        }
        self.created_node_ids.clear();

        if let Some(old_mesh) = &self.old_source_mesh {
            if let Some(node) = scene.nodes.get_mut(self.source_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = old_mesh.clone();
                    *cached_render_mesh = None;
                }
                scene.mark_dirty(self.source_id);
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct SeparateFacesCommand {
    pub source_id: NodeId,
    pub faces_to_extract: Vec<FaceKey>,
    pub created_node_id: Option<NodeId>,
    pub old_source_mesh: Option<Mesh>,
}

impl Command for SeparateFacesCommand {
    fn name(&self) -> &str {
        "Separate Faces (P)"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let (source_name, source_trans, extracted_mesh) = {
            let source_node = scene
                .nodes
                .get_mut(self.source_id)
                .ok_or("Source node not found")?;
            match &mut source_node.data {
                NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } => {
                    if self.old_source_mesh.is_none() {
                        self.old_source_mesh = Some(base_mesh.clone());
                    }
                    let extracted = base_mesh
                        .separate_faces(&self.faces_to_extract)
                        .map_err(|e| format!("Separate failed: {:?}", e))?;
                    *cached_render_mesh = None;
                    (
                        source_node.name.clone(),
                        source_node.local_transform,
                        extracted,
                    )
                }
                _ => return Err("Source node is not a mesh".into()),
            }
        };

        scene.mark_dirty(self.source_id);

        let new_name = format!("{}_separated", source_name);
        let new_node = SceneNode::new_mesh(new_name, source_trans, extracted_mesh);
        let new_id = scene.add_node(new_node);
        self.created_node_id = Some(new_id);

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(created_id) = self.created_node_id.take() {
            scene.remove_node(created_id);
        }

        if let Some(old_mesh) = &self.old_source_mesh {
            if let Some(node) = scene.nodes.get_mut(self.source_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = old_mesh.clone();
                    *cached_render_mesh = None;
                }
                scene.mark_dirty(self.source_id);
            }
        }

        Ok(())
    }
}

