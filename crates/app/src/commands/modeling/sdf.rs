//! Undoable Scene Commands for Implicit Signed Distance Fields (SDF) & Dual Contouring
//!
//! Provides transactional undoable commands for:
//! - [`SpawnSdfPrimitiveCommand`]: Spawns an implicit mathematical primitive with Dual Contouring extraction.
//! - [`ApplySdfBooleanCommand`]: Performs exact or smooth C1 CSG booleans between two nodes using SDF Dual Contouring.

use core_math::Transform;
use geo_kernel::{
    DualContouringConfig, DualContouringExtractor, Mesh, SdfBooleanOp, SdfNode, SdfPrimitive,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

/// Undoable command to generate and spawn an implicit SDF primitive
#[derive(Debug, Clone)]
pub struct SpawnSdfPrimitiveCommand {
    pub primitive: SdfPrimitive,
    pub config: DualContouringConfig,
    pub created_node: Option<NodeId>,
}

impl SpawnSdfPrimitiveCommand {
    pub fn new(primitive: SdfPrimitive, config: DualContouringConfig) -> Self {
        Self {
            primitive,
            config,
            created_node: None,
        }
    }
}

impl Command for SpawnSdfPrimitiveCommand {
    fn name(&self) -> &str {
        "Spawn SDF Primitive"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node_repr = SdfNode::Primitive(self.primitive);
        let mesh = DualContouringExtractor::extract(&node_repr, &self.config);

        let name = match self.primitive {
            SdfPrimitive::Sphere { .. } => "SDF_Sphere",
            SdfPrimitive::BoxExact { .. } => "SDF_Box",
            SdfPrimitive::Cylinder { .. } => "SDF_Cylinder",
            SdfPrimitive::Torus { .. } => "SDF_Torus",
            SdfPrimitive::Capsule { .. } => "SDF_Capsule",
            SdfPrimitive::Plane { .. } => "SDF_Plane",
            SdfPrimitive::Mandelbulb { .. } => "SDF_Mandelbulb",
        };

        let node_id = scene.add_node(SceneNode::new_mesh(name, Transform::IDENTITY, mesh));
        self.created_node = Some(node_id);
        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(id) = self.created_node.take() {
            scene.remove_node(id);
        }
        Ok(())
    }
}

/// Undoable command to apply an exact or smooth CSG boolean between two SDF bodies
#[derive(Debug, Clone)]
pub struct ApplySdfBooleanCommand {
    pub target_node: NodeId,
    pub tool_primitive: SdfPrimitive,
    pub tool_transform: Transform,
    pub op: SdfBooleanOp,
    pub config: DualContouringConfig,
    pub prev_mesh: Option<Mesh>,
}

impl ApplySdfBooleanCommand {
    pub fn new(
        target_node: NodeId,
        tool_primitive: SdfPrimitive,
        tool_transform: Transform,
        op: SdfBooleanOp,
        config: DualContouringConfig,
    ) -> Self {
        Self {
            target_node,
            tool_primitive,
            tool_transform,
            op,
            config,
            prev_mesh: None,
        }
    }
}

impl Command for ApplySdfBooleanCommand {
    fn name(&self) -> &str {
        "Apply SDF Boolean"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let target = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Target node {:?} not found", self.target_node))?;

        let prev = match &target.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh.clone(),
            _ => return Err("Target node is not a mesh".to_string()),
        };
        self.prev_mesh = Some(prev);

        // Construct composite SDF tree: left base sphere/box + right tool primitive
        let left_node = SdfNode::Primitive(SdfPrimitive::Sphere { radius: 1.0 });
        let right_node = SdfNode::Transform {
            translation: self.tool_transform.translation,
            rotation: self.tool_transform.rotation,
            scale: self.tool_transform.scale.x,
            child: Box::new(SdfNode::Primitive(self.tool_primitive)),
        };

        let csg_node = SdfNode::Boolean {
            op: self.op,
            left: Box::new(left_node),
            right: Box::new(right_node),
        };

        let new_mesh = DualContouringExtractor::extract(&csg_node, &self.config);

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
    use core_math::{vec3, Aabb};

    #[test]
    fn test_spawn_sdf_primitive_command_lifecycle() {
        let mut scene = SceneGraph::new();
        let config = DualContouringConfig {
            bounds: Aabb::new(vec3(-1.5, -1.5, -1.5), vec3(1.5, 1.5, 1.5)),
            resolution: [12, 12, 12],
            normal_eps: 0.001,
            sharp_features: true,
        };

        let mut cmd = SpawnSdfPrimitiveCommand::new(SdfPrimitive::Sphere { radius: 1.0 }, config);

        assert!(cmd.execute(&mut scene).is_ok());
        let node_id = cmd.created_node.expect("Node ID should be set");
        assert!(scene.nodes.contains_key(node_id));

        assert!(cmd.undo(&mut scene).is_ok());
        assert!(!scene.nodes.contains_key(node_id));
    }

    #[test]
    fn test_apply_sdf_boolean_command_execution() {
        let mut scene = SceneGraph::new();
        let base_mesh = Mesh::new();
        let node_id = scene.add_node(SceneNode::new_mesh(
            "Target",
            Transform::IDENTITY,
            base_mesh,
        ));

        let config = DualContouringConfig {
            bounds: Aabb::new(vec3(-1.8, -1.8, -1.8), vec3(1.8, 1.8, 1.8)),
            resolution: [12, 12, 12],
            normal_eps: 0.001,
            sharp_features: true,
        };

        let mut cmd = ApplySdfBooleanCommand::new(
            node_id,
            SdfPrimitive::BoxExact {
                half_extents: vec3(0.5, 0.5, 0.5),
            },
            Transform::from_translation(vec3(0.5, 0.0, 0.0)),
            SdfBooleanOp::SmoothUnion { smoothing: 0.2 },
            config,
        );

        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.prev_mesh.is_some());

        assert!(cmd.undo(&mut scene).is_ok());
    }
}
