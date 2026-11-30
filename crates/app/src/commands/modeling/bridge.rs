//! Universal Multi-Kernel Representation Conversion Command
//!
//! Provides undoable conversion between all 7 modeling kernels in Plumb 3D with
//! topological verification audits and scene graph synchronization.

use crate::state::AppState;
use geo_kernel::{
    BridgeAuditReport, BridgeOptions, KernelRepresentation, Mesh, UniversalGeometryBridge,
};
use graph_engine::{NodeData, NodeId};

/// Command that converts a mesh node to a target geometric kernel representation and audits fidelity.
pub struct ConvertRepresentationCommand {
    target_node: NodeId,
    target_rep: KernelRepresentation,
    options: BridgeOptions,
    previous_mesh: Option<Mesh>,
    last_audit: Option<BridgeAuditReport>,
}

impl ConvertRepresentationCommand {
    pub fn new(
        target_node: NodeId,
        target_rep: KernelRepresentation,
        options: BridgeOptions,
    ) -> Self {
        Self {
            target_node,
            target_rep,
            options,
            previous_mesh: None,
            last_audit: None,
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

        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            base_mesh,
            KernelRepresentation::BMeshHalfEdge,
            self.target_rep,
            &self.options,
        )?;

        *base_mesh = converted;
        self.last_audit = Some(audit);
        Ok(())
    }

    pub fn undo(&mut self, state: &mut AppState) -> Result<(), String> {
        if let Some(prev) = &self.previous_mesh {
            let node = state
                .scene
                .nodes
                .get_mut(self.target_node)
                .ok_or_else(|| "Target node not found".to_string())?;

            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                *base_mesh = prev.clone();
            }
        }
        Ok(())
    }

    pub fn redo(&mut self, state: &mut AppState) -> Result<(), String> {
        self.execute(state)
    }

    pub fn name(&self) -> String {
        format!("Convert to {}", self.target_rep.name())
    }

    pub fn audit_report(&self) -> Option<&BridgeAuditReport> {
        self.last_audit.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::primitives::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_convert_representation_command_metadata() {
        let mut scene = graph_engine::SceneGraph::new();
        let cube = Primitives::create_cube(1.0);
        let node_id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, cube));

        let cmd = ConvertRepresentationCommand::new(
            node_id,
            KernelRepresentation::CornerTable,
            BridgeOptions::default(),
        );

        assert_eq!(cmd.name(), "Convert to Corner-Table (DynTopo)");
    }

    #[test]
    fn test_convert_representation_command_lifecycle() {
        let cube = Primitives::create_cube(1.0);
        let (converted, audit) = UniversalGeometryBridge::convert_and_audit(
            &cube,
            KernelRepresentation::BMeshHalfEdge,
            KernelRepresentation::CornerTable,
            &BridgeOptions::default(),
        )
        .expect("Conversion should succeed");

        assert!(!converted.vertices.is_empty());
        assert_eq!(audit.target_rep, KernelRepresentation::CornerTable);
    }
}
