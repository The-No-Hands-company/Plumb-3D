//! Undoable Scene Commands for Corner-Table High-Density Sculpting & DynTopo
//!
//! Provides transactional undoable commands for:
//! - [`ApplyCornerTableSculptCommand`]: Executes a high-density digital clay sculpt stroke using the flat-array Corner-Table kernel.
//! - [`RemeshCornerTableCommand`]: Uniformly refines a mesh into an optimized Corner-Table triangle surface.

use geo_kernel::{CornerSculptBrush, CornerTable, Mesh};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

/// Undoable command applying a digital clay brush stroke via the Corner-Table kernel
#[derive(Debug, Clone)]
pub struct ApplyCornerTableSculptCommand {
    pub target_node: NodeId,
    pub brush: CornerSculptBrush,
    pub prev_mesh: Option<Mesh>,
    pub affected_vertices: usize,
}

impl ApplyCornerTableSculptCommand {
    pub fn new(target_node: NodeId, brush: CornerSculptBrush) -> Self {
        Self {
            target_node,
            brush,
            prev_mesh: None,
            affected_vertices: 0,
        }
    }
}

impl Command for ApplyCornerTableSculptCommand {
    fn name(&self) -> &str {
        "Corner-Table Sculpt Stroke"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let target = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Target node {:?} not found", self.target_node))?;

        let mesh = match &target.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => return Err("Target node is not a mesh".to_string()),
        };
        self.prev_mesh = Some(mesh.clone());

        // Convert to CornerTable flat-array topology
        let mut ct = CornerTable::from_mesh(&mesh);

        // Apply sculpting stroke & dynamic topology
        self.affected_vertices = ct.apply_sculpt_brush(&self.brush);

        // Convert back to 2-manifold Mesh
        let new_mesh = ct.to_mesh();

        if let Some(target) = scene.nodes.get_mut(self.target_node) {
            if let NodeData::Mesh { base_mesh, .. } = &mut target.data {
                *base_mesh = new_mesh;
            }
        }

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(prev) = self.prev_mesh.take() {
            if let Some(target) = scene.nodes.get_mut(self.target_node) {
                if let NodeData::Mesh { base_mesh, .. } = &mut target.data {
                    *base_mesh = prev;
                }
            }
        }
        Ok(())
    }
}

/// Undoable command to remesh/refine a mesh into a uniform Corner-Table triangle surface
#[derive(Debug, Clone)]
pub struct RemeshCornerTableCommand {
    pub target_node: NodeId,
    pub target_edge_length: f32,
    pub prev_mesh: Option<Mesh>,
}

impl RemeshCornerTableCommand {
    pub fn new(target_node: NodeId, target_edge_length: f32) -> Self {
        Self {
            target_node,
            target_edge_length,
            prev_mesh: None,
        }
    }
}

impl Command for RemeshCornerTableCommand {
    fn name(&self) -> &str {
        "Corner-Table Uniform Refinement"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let target = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Target node {:?} not found", self.target_node))?;

        let mesh = match &target.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => return Err("Target node is not a mesh".to_string()),
        };
        self.prev_mesh = Some(mesh.clone());

        let mut ct = CornerTable::from_mesh(&mesh);
        let max_len = self.target_edge_length.max(0.01);

        // Subdivide long edges
        let mut i = 0;
        while i < ct.corner_count() {
            if ct.edge_length(i) > max_len {
                let _ = ct.split_edge(i);
            }
            i += 1;
        }

        ct.rebuild_opposites();
        ct.recalculate_normals();
        let new_mesh = ct.to_mesh();

        if let Some(target) = scene.nodes.get_mut(self.target_node) {
            if let NodeData::Mesh { base_mesh, .. } = &mut target.data {
                *base_mesh = new_mesh;
            }
        }

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(prev) = self.prev_mesh.take() {
            if let Some(target) = scene.nodes.get_mut(self.target_node) {
                if let NodeData::Mesh { base_mesh, .. } = &mut target.data {
                    *base_mesh = prev;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::{vec3, Transform, Vec3};
    use geo_kernel::{CornerBrushType, Primitives};
    use graph_engine::SceneNode;

    #[test]
    fn test_apply_corner_table_sculpt_command_lifecycle() {
        let mut scene = SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node_id = scene.add_node(SceneNode::new_mesh("SculptCube", Transform::IDENTITY, cube));

        let brush = CornerSculptBrush {
            brush_type: CornerBrushType::Clay,
            center: vec3(0.0, 1.0, 0.0),
            radius: 1.0,
            strength: 0.3,
            normal: Vec3::Y,
            dyntopo_enabled: true,
            detail_size: 0.4,
        };

        let mut cmd = ApplyCornerTableSculptCommand::new(node_id, brush);
        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.prev_mesh.is_some());
        assert!(cmd.affected_vertices > 0);

        assert!(cmd.undo(&mut scene).is_ok());
    }

    #[test]
    fn test_remesh_corner_table_command_lifecycle() {
        let mut scene = SceneGraph::new();
        let cube = Primitives::create_cube(2.0);
        let node_id = scene.add_node(SceneNode::new_mesh("RefineCube", Transform::IDENTITY, cube));

        let mut cmd = RemeshCornerTableCommand::new(node_id, 0.8);
        assert!(cmd.execute(&mut scene).is_ok());

        let refined_mesh = match &scene.nodes.get(node_id).unwrap().data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => panic!("Expected mesh"),
        };
        assert!(refined_mesh.vertices.len() > 8);

        assert!(cmd.undo(&mut scene).is_ok());
    }
}
