//! Mold & Die Tooling Commands: Draft Diagnostics & Core/Cavity Splitting
//!
//! Provides transactional undoable commands for:
//! - [`RunDraftAnalysisCommand`]: Evaluates draft angles and classifies positive/zero/undercut zones.
//! - [`ExtractPartingLineCommand`]: Extracts 3D silhouette parting loops along the mold draw vector.
//! - [`SplitMoldCoreCavityCommand`]: Spawns Core and Cavity mold block plates with shrinkage compensation.

use core_math::Transform;
use geo_kernel::{
    analyze_draft_angles, extract_parting_lines, generate_mold_plates, DraftAnalysisReport,
    MoldSplitResult, MoldToolingConfig, PartingLineReport,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph, SceneNode};

/// Command to evaluate draft angles across a solid part
#[derive(Debug, Clone)]
pub struct RunDraftAnalysisCommand {
    pub target_node: NodeId,
    pub config: MoldToolingConfig,
    pub report: Option<DraftAnalysisReport>,
}

impl RunDraftAnalysisCommand {
    pub fn new(target_node: NodeId, config: MoldToolingConfig) -> Self {
        Self {
            target_node,
            config,
            report: None,
        }
    }
}

impl Command for RunDraftAnalysisCommand {
    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Node {:?} not found", self.target_node))?;

        let mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a mesh", self.target_node)),
        };

        let rep = analyze_draft_angles(mesh, &self.config);
        self.report = Some(rep);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.report = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Run Draft Angle Analysis"
    }
}

/// Command to extract 3D silhouette parting lines
#[derive(Debug, Clone)]
pub struct ExtractPartingLineCommand {
    pub target_node: NodeId,
    pub config: MoldToolingConfig,
    pub report: Option<PartingLineReport>,
}

impl ExtractPartingLineCommand {
    pub fn new(target_node: NodeId, config: MoldToolingConfig) -> Self {
        Self {
            target_node,
            config,
            report: None,
        }
    }
}

impl Command for ExtractPartingLineCommand {
    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Node {:?} not found", self.target_node))?;

        let mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a mesh", self.target_node)),
        };

        let rep = extract_parting_lines(mesh, &self.config);
        self.report = Some(rep);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.report = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Extract Silhouette Parting Lines"
    }
}

/// Command to generate Core and Cavity mold block plate nodes in the scene
#[derive(Debug, Clone)]
pub struct SplitMoldCoreCavityCommand {
    pub target_node: NodeId,
    pub config: MoldToolingConfig,
    pub result: Option<MoldSplitResult>,
    pub spawned_core_node: Option<NodeId>,
    pub spawned_cavity_node: Option<NodeId>,
}

impl SplitMoldCoreCavityCommand {
    pub fn new(target_node: NodeId, config: MoldToolingConfig) -> Self {
        Self {
            target_node,
            config,
            result: None,
            spawned_core_node: None,
            spawned_cavity_node: None,
        }
    }
}

impl Command for SplitMoldCoreCavityCommand {
    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Node {:?} not found", self.target_node))?;

        let mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a mesh", self.target_node)),
        };

        let split = generate_mold_plates(mesh, &self.config)?;

        let core_node = SceneNode::new_mesh(
            format!("{}_Core_Plate_B", node.name),
            Transform::IDENTITY,
            split.core_plate.clone(),
        );
        let cavity_node = SceneNode::new_mesh(
            format!("{}_Cavity_Plate_A", node.name),
            Transform::IDENTITY,
            split.cavity_plate.clone(),
        );

        let core_id = scene.nodes.insert(core_node);
        let cavity_id = scene.nodes.insert(cavity_node);

        self.spawned_core_node = Some(core_id);
        self.spawned_cavity_node = Some(cavity_id);
        self.result = Some(split);

        Ok(())
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(id) = self.spawned_core_node.take() {
            scene.nodes.remove(id);
        }
        if let Some(id) = self.spawned_cavity_node.take() {
            scene.nodes.remove(id);
        }
        self.result = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Generate Core & Cavity Mold Plates"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_draft_analysis_command_execution() {
        let mut scene = SceneGraph::new();
        let cube = create_cube(1.0);
        let node = SceneNode::new_mesh("MoldedEnclosure", Transform::IDENTITY, cube);
        let node_id = scene.nodes.insert(node);

        let config = MoldToolingConfig::default();
        let mut cmd = RunDraftAnalysisCommand::new(node_id, config);

        assert!(cmd.execute(&mut scene).is_ok());
        let rep = cmd.report.as_ref().unwrap();
        assert_eq!(rep.total_faces, 6);

        assert!(cmd.undo(&mut scene).is_ok());
        assert!(cmd.report.is_none());
    }

    #[test]
    fn test_split_mold_core_cavity_command_lifecycle() {
        let mut scene = SceneGraph::new();
        let cube = create_cube(0.1);
        let node = SceneNode::new_mesh("CoverPart", Transform::IDENTITY, cube);
        let node_id = scene.nodes.insert(node);

        let config = MoldToolingConfig::default();
        let mut cmd = SplitMoldCoreCavityCommand::new(node_id, config);

        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.spawned_core_node.is_some());
        assert!(cmd.spawned_cavity_node.is_some());
        assert_eq!(scene.nodes.len(), 3); // CoverPart + Core + Cavity

        assert!(cmd.undo(&mut scene).is_ok());
        assert_eq!(scene.nodes.len(), 1); // Only CoverPart remains
    }
}
