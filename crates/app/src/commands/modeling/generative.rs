//! Undoable Commands for Generative Design & SIMP Topology Optimization.
//!
//! Provides compliance minimization simulation, density field calculation,
//! and organic solid mesh reconstruction into the scene graph.

use geo_kernel::{
    FeaConfig, Mesh, SimpOptimizer, TetMesh, TopologyOptimizationConfig, TopologyOptimizationReport,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

/// Undoable command to execute SIMP topology optimization on a solid mesh object.
#[derive(Debug)]
pub struct RunTopologyOptimizationCommand {
    node_id: NodeId,
    pub fea_config: FeaConfig,
    pub opt_config: TopologyOptimizationConfig,
    pub report: Option<TopologyOptimizationReport>,
}

impl RunTopologyOptimizationCommand {
    pub fn new(
        node_id: NodeId,
        fea_config: FeaConfig,
        opt_config: TopologyOptimizationConfig,
    ) -> Self {
        Self {
            node_id,
            fea_config,
            opt_config,
            report: None,
        }
    }
}

impl Command for RunTopologyOptimizationCommand {
    fn name(&self) -> &str {
        "Run SIMP Topology Optimization"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.node_id)
            .ok_or_else(|| format!("Node {:?} not found", self.node_id))?;

        let base_mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a polygon mesh", self.node_id)),
        };

        let tet_mesh = TetMesh::from_surface_mesh(base_mesh);
        if tet_mesh.elements.is_empty() {
            return Err("Mesh cannot be decomposed into tetrahedral elements".to_string());
        }

        let report = SimpOptimizer::optimize(&tet_mesh, &self.fea_config, &self.opt_config)?;
        self.report = Some(report);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.report = None;
        Ok(())
    }
}

/// Undoable command to extract an optimized generative solid mesh into the scene.
#[derive(Debug)]
pub struct ExtractGenerativeMeshCommand {
    source_node_id: NodeId,
    pub solid_mesh: Mesh,
    pub spawn_as_new_node: bool,
    pub spawned_node_id: Option<NodeId>,
    old_mesh: Option<Mesh>,
}

impl ExtractGenerativeMeshCommand {
    pub fn new(source_node_id: NodeId, solid_mesh: Mesh, spawn_as_new_node: bool) -> Self {
        Self {
            source_node_id,
            solid_mesh,
            spawn_as_new_node,
            spawned_node_id: None,
            old_mesh: None,
        }
    }
}

impl Command for ExtractGenerativeMeshCommand {
    fn name(&self) -> &str {
        "Extract Generative Solid Mesh"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if self.spawn_as_new_node {
            let src_name = scene
                .nodes
                .get(self.source_node_id)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| "GenerativePart".to_string());
            let src_transform = scene
                .nodes
                .get(self.source_node_id)
                .map(|n| n.local_transform)
                .unwrap_or_default();

            let new_name = format!("{}_Optimized", src_name);
            let new_node = SceneNode::new_mesh(new_name, src_transform, self.solid_mesh.clone());
            let new_id = scene.add_node(new_node);
            self.spawned_node_id = Some(new_id);
        } else {
            let node = scene
                .nodes
                .get_mut(self.source_node_id)
                .ok_or_else(|| format!("Node {:?} not found", self.source_node_id))?;

            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                self.old_mesh = Some(base_mesh.clone());
                *base_mesh = self.solid_mesh.clone();
            }
        }
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if self.spawn_as_new_node {
            if let Some(id) = self.spawned_node_id.take() {
                scene.remove_node(id);
            }
        } else if let Some(old) = self.old_mesh.take() {
            if let Some(node) = scene.nodes.get_mut(self.source_node_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    *base_mesh = old;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::{Transform, Vec3};
    use geo_kernel::{AppliedLoad, FeaMaterial, Primitives, SupportConstraint};

    #[test]
    fn test_generative_commands_lifecycle() {
        let mut scene = SceneGraph::new();
        let cube = Primitives::create_cube(10.0);
        let node_id = scene.add_node(SceneNode::new_mesh(
            "TestBracket",
            Transform::IDENTITY,
            cube.clone(),
        ));

        let fea_cfg = FeaConfig {
            material: FeaMaterial::structural_steel(),
            supports: vec![SupportConstraint::new_fixed(vec![0])],
            loads: vec![AppliedLoad::new(Vec3::new(0.0, 0.0, -100.0), vec![1])],
            include_gravity: false,
            deformation_scale: 1.0,
        };

        let mut opt_cfg = TopologyOptimizationConfig::default();
        opt_cfg.max_iterations = 4;

        let mut run_cmd = RunTopologyOptimizationCommand::new(node_id, fea_cfg, opt_cfg);
        assert!(run_cmd.execute(&mut scene).is_ok());
        assert!(run_cmd.report.is_some());

        // Extract command as new node
        let mut extract_cmd = ExtractGenerativeMeshCommand::new(node_id, cube, true);
        assert!(extract_cmd.execute(&mut scene).is_ok());
        assert!(extract_cmd.spawned_node_id.is_some());

        assert!(extract_cmd.undo(&mut scene).is_ok());
        assert!(run_cmd.undo(&mut scene).is_ok());
    }
}
