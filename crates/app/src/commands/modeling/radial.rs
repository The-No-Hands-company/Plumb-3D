use crate::state::AppState;
use core_math::Vec3;
use geo_kernel::{RadialEdgeAudit, RadialEdgeMesh};
use graph_engine::{NodeData, NodeId, SceneNode};

/// Command that splits a non-manifold mesh into independent 2-manifold shells.
pub struct SplitNonManifoldCommand {
    target_node: NodeId,
    spawned_shell_ids: Vec<NodeId>,
    previous_visible: bool,
}

impl SplitNonManifoldCommand {
    pub fn new(target_node: NodeId) -> Self {
        Self {
            target_node,
            spawned_shell_ids: Vec::new(),
            previous_visible: true,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let (base_mesh, node_name, transform) = {
            let node = state
                .scene
                .nodes
                .get(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;

            let mesh = match &node.data {
                NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
                _ => return Err("Selected node is not a polygon mesh".to_string()),
            };

            (mesh, node.name.clone(), node.local_transform)
        };

        let radial = RadialEdgeMesh::from_mesh(&base_mesh);
        let shells = radial.split_to_manifold_shells();

        if shells.is_empty() {
            return Err("Mesh splitting produced 0 shells".to_string());
        }

        // Hide original node
        if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
            self.previous_visible = node.visible;
            node.visible = false;
        }

        // Spawn new shell nodes
        self.spawned_shell_ids.clear();
        for (i, shell_mesh) in shells.into_iter().enumerate() {
            let shell_name = format!("{}_shell_{:02}", node_name, i + 1);
            let shell_node = SceneNode::new_mesh(shell_name, transform, shell_mesh);
            let shell_id = state.scene.add_node(shell_node);
            self.spawned_shell_ids.push(shell_id);
        }

        if let Some(&first_shell) = self.spawned_shell_ids.first() {
            state.selected_node = Some(first_shell);
        }

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        for &shell_id in &self.spawned_shell_ids {
            state.scene.remove_node(shell_id);
        }
        self.spawned_shell_ids.clear();

        if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
            node.visible = self.previous_visible;
        }

        state.selected_node = Some(self.target_node);
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "Split Non-Manifold Radial Edges"
    }
}

/// Command that adds a non-manifold triangular fin/rib sharing an existing edge.
pub struct AddRadialRibCommand {
    target_node: NodeId,
    previous_mesh: Option<geo_kernel::Mesh>,
}

impl AddRadialRibCommand {
    pub fn new(target_node: NodeId) -> Self {
        Self {
            target_node,
            previous_mesh: None,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let node = state
            .scene
            .nodes
            .get_mut(self.target_node)
            .ok_or_else(|| "Target node not found".to_string())?;

        let base_mesh = match &mut node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err("Selected node is not a polygon mesh".to_string()),
        };

        if self.previous_mesh.is_none() {
            self.previous_mesh = Some(base_mesh.clone());
        }

        // Add a triangular rib fin by adding an apex vertex and a new face sharing edge 0
        let v_apex = base_mesh.add_vertex(Vec3::new(0.0, 1.5, 0.0));
        let vert_keys: Vec<_> = base_mesh
            .vertices
            .iter()
            .map(|(vk, _)| vk)
            .take(2)
            .collect();
        if vert_keys.len() >= 2 {
            let _ = base_mesh.add_face(&[vert_keys[0], vert_keys[1], v_apex]);
        }

        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = &self.previous_mesh {
            if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    *base_mesh = prev.clone();
                }
            }
        }
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        "Add Non-Manifold Radial Rib"
    }
}

/// Audits a mesh topology using the Weiler Radial-Edge engine.
pub fn audit_mesh_radial_topology(mesh: &geo_kernel::Mesh) -> RadialEdgeAudit {
    let radial = RadialEdgeMesh::from_mesh(mesh);
    radial.audit_topology()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;

    #[test]
    fn test_split_non_manifold_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node = SceneNode::new_mesh("RadialCube", Transform::IDENTITY, cube);
        let target_node = scene.add_node(node);

        let cmd = SplitNonManifoldCommand::new(target_node);
        assert_eq!(cmd.name(), "Split Non-Manifold Radial Edges");
    }

    #[test]
    fn test_add_radial_rib_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node = SceneNode::new_mesh("RadialCube", Transform::IDENTITY, cube);
        let target_node = scene.add_node(node);

        let cmd = AddRadialRibCommand::new(target_node);
        assert_eq!(cmd.name(), "Add Non-Manifold Radial Rib");
    }
}
