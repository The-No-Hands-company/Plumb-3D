//! Volumetric OpenVDB CSG Boolean & Level Set Remesh Commands.

use crate::state::AppState;
use geo_kernel::{
    mesh_to_level_set, vdb_csg_boolean, LevelSetConfig, Mesh, VdbBooleanOp,
};
use graph_engine::{NodeData, NodeId};

/// Command that executes a robust volumetric CSG Boolean between two meshes using sparse OpenVDB level sets.
pub struct VdbBooleanCommand {
    target_node: NodeId,
    tool_node: NodeId,
    op: VdbBooleanOp,
    voxel_size: f32,
    smooth_radius: f32,
    previous_mesh: Option<Mesh>,
    previous_tool_visible: bool,
}

impl VdbBooleanCommand {
    pub fn new(
        target_node: NodeId,
        tool_node: NodeId,
        op: VdbBooleanOp,
        voxel_size: f32,
        smooth_radius: f32,
    ) -> Self {
        Self {
            target_node,
            tool_node,
            op,
            voxel_size: voxel_size.max(0.01),
            smooth_radius,
            previous_mesh: None,
            previous_tool_visible: true,
        }
    }

    pub fn execute(&mut self, state: &mut AppState) -> Result<(), String> {
        let (target_mesh, tool_mesh) = {
            let n_target = state
                .scene
                .nodes
                .get(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;
            let m_target = match &n_target.data {
                NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
                _ => return Err("Target node is not a polygon mesh".to_string()),
            };

            let n_tool = state
                .scene
                .nodes
                .get(self.tool_node)
                .ok_or_else(|| "Tool node not found".to_string())?;
            let m_tool = match &n_tool.data {
                NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
                _ => return Err("Tool node is not a polygon mesh".to_string()),
            };

            (m_target, m_tool)
        };

        if self.previous_mesh.is_none() {
            self.previous_mesh = Some(target_mesh.clone());
        }

        let config = LevelSetConfig {
            voxel_size: self.voxel_size,
            half_width_voxels: 3.0,
        };

        let grid_a = mesh_to_level_set(&target_mesh, config);
        let grid_b = mesh_to_level_set(&tool_mesh, config);

        let result_grid = vdb_csg_boolean(&grid_a, &grid_b, self.op, self.smooth_radius);
        let result_mesh = result_grid.extract_isosurface(0.0);

        if result_mesh.faces.is_empty() {
            return Err("Volumetric boolean resulted in an empty mesh".to_string());
        }

        // Update target node mesh
        if let Some(node) = state.scene.nodes.get_mut(self.target_node) {
            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                *base_mesh = result_mesh;
            }
        }

        // Hide tool node
        if let Some(tool) = state.scene.nodes.get_mut(self.tool_node) {
            self.previous_tool_visible = tool.visible;
            tool.visible = false;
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

        if let Some(tool) = state.scene.nodes.get_mut(self.tool_node) {
            tool.visible = self.previous_tool_visible;
        }

        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> &str {
        match self.op {
            VdbBooleanOp::Union => "OpenVDB Volumetric Union",
            VdbBooleanOp::Intersection => "OpenVDB Volumetric Intersection",
            VdbBooleanOp::Difference => "OpenVDB Volumetric Difference",
            VdbBooleanOp::SmoothUnion => "OpenVDB Volumetric Smooth Union",
        }
    }
}

/// Command that converts a mesh to a sparse level set and reconstructs a clean manifold isosurface.
pub struct VdbRemeshCommand {
    target_node: NodeId,
    voxel_size: f32,
    previous_mesh: Option<Mesh>,
}

impl VdbRemeshCommand {
    pub fn new(target_node: NodeId, voxel_size: f32) -> Self {
        Self {
            target_node,
            voxel_size: voxel_size.max(0.01),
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
            _ => return Err("Target node is not a polygon mesh".to_string()),
        };

        if self.previous_mesh.is_none() {
            self.previous_mesh = Some(base_mesh.clone());
        }

        let config = LevelSetConfig {
            voxel_size: self.voxel_size,
            half_width_voxels: 3.0,
        };

        let grid = mesh_to_level_set(base_mesh, config);
        let remeshed = grid.extract_isosurface(0.0);

        if remeshed.faces.is_empty() {
            return Err("Level set remesh produced an empty mesh".to_string());
        }

        *base_mesh = remeshed;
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
        "OpenVDB Level Set Remesh"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_vdb_boolean_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube_a = Primitives::create_cube(1.0);
        let cube_b = Primitives::create_cube(1.0);

        let node_a = scene.add_node(SceneNode::new_mesh("CubeA", Transform::IDENTITY, cube_a));
        let node_b = scene.add_node(SceneNode::new_mesh("CubeB", Transform::IDENTITY, cube_b));

        let cmd = VdbBooleanCommand::new(node_a, node_b, VdbBooleanOp::SmoothUnion, 0.1, 0.2);
        assert_eq!(cmd.name(), "OpenVDB Volumetric Smooth Union");
    }

    #[test]
    fn test_vdb_remesh_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(1.0);
        let node = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, cube));

        let cmd = VdbRemeshCommand::new(node, 0.1);
        assert_eq!(cmd.name(), "OpenVDB Level Set Remesh");
    }
}
