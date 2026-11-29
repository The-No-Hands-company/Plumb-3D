//! CAD Model Certification, Quality Audit & Kinematic Mobility Commands
//!
//! Provides transactional undoable commands for:
//! - [`RunCadAuditCommand`]: Complete topological watertightness and manifold certification audit.
//! - [`ComputeMassPropertiesCommand`]: Exact volume, surface area, center of gravity, and 3x3 inertia tensor.
//! - [`AnalyzeAssemblyMobilityCommand`]: 3D spatial Grübler-Kutzbach mechanism degree-of-freedom evaluation.

use geo_kernel::{
    analyze_assembly_mobility, audit_cad_model, compute_mass_properties, AssemblyMobilityReport,
    AssemblySolver, CadAuditConfig, CadAuditReport, CadMassProperties, MaterialDensity,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

/// Command to execute a complete CAD model quality and certification audit on a mesh
#[derive(Debug, Clone)]
pub struct RunCadAuditCommand {
    pub target_node: NodeId,
    pub config: CadAuditConfig,
    pub report: Option<CadAuditReport>,
}

impl RunCadAuditCommand {
    pub fn new(target_node: NodeId, config: CadAuditConfig) -> Self {
        Self {
            target_node,
            config,
            report: None,
        }
    }
}

impl Command for RunCadAuditCommand {
    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Node {:?} not found", self.target_node))?;

        let mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a mesh", self.target_node)),
        };

        let report = audit_cad_model(mesh, &self.config);
        self.report = Some(report);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.report = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Run CAD Solid Certification Audit"
    }
}

/// Command to compute exact physical mass properties and inertia tensors for a solid
#[derive(Debug, Clone)]
pub struct ComputeMassPropertiesCommand {
    pub target_node: NodeId,
    pub material: MaterialDensity,
    pub mass_properties: Option<CadMassProperties>,
}

impl ComputeMassPropertiesCommand {
    pub fn new(target_node: NodeId, material: MaterialDensity) -> Self {
        Self {
            target_node,
            material,
            mass_properties: None,
        }
    }
}

impl Command for ComputeMassPropertiesCommand {
    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene
            .nodes
            .get(self.target_node)
            .ok_or_else(|| format!("Node {:?} not found", self.target_node))?;

        let mesh = match &node.data {
            NodeData::Mesh { base_mesh, .. } => base_mesh,
            _ => return Err(format!("Node {:?} is not a mesh", self.target_node)),
        };

        let mass_props = compute_mass_properties(mesh, self.material);
        self.mass_properties = Some(mass_props);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.mass_properties = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Compute Mass Properties"
    }
}

/// Command to evaluate multi-body assembly mobility via Grübler-Kutzbach criterion
#[derive(Debug, Clone)]
pub struct AnalyzeAssemblyMobilityCommand {
    pub solver: AssemblySolver,
    pub report: Option<AssemblyMobilityReport>,
}

impl AnalyzeAssemblyMobilityCommand {
    pub fn new(solver: AssemblySolver) -> Self {
        Self {
            solver,
            report: None,
        }
    }
}

impl Command for AnalyzeAssemblyMobilityCommand {
    fn execute(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let rep = analyze_assembly_mobility(&self.solver);
        self.report = Some(rep);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.report = None;
        Ok(())
    }

    fn name(&self) -> &str {
        "Analyze Assembly Mobility (Grübler-Kutzbach)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::primitives::create_cube;
    use graph_engine::SceneNode;

    #[test]
    fn test_cad_audit_command_execution_and_undo() {
        let mut scene = SceneGraph::new();
        let cube = create_cube(1.0);
        let node = SceneNode::new_mesh("TestCube", Transform::IDENTITY, cube);
        let node_id = scene.nodes.insert(node);

        let config = CadAuditConfig::default();
        let mut cmd = RunCadAuditCommand::new(node_id, config);

        assert!(cmd.execute(&mut scene).is_ok());
        let rep = cmd.report.as_ref().unwrap();
        assert!(rep.grade.is_certified());
        assert!(rep.topology.is_watertight);

        assert!(cmd.undo(&mut scene).is_ok());
        assert!(cmd.report.is_none());
    }

    #[test]
    fn test_compute_mass_properties_command() {
        let mut scene = SceneGraph::new();
        let cube = create_cube(1.0);
        let node = SceneNode::new_mesh("AluminumCube", Transform::IDENTITY, cube);
        let node_id = scene.nodes.insert(node);

        let mut cmd = ComputeMassPropertiesCommand::new(node_id, MaterialDensity::Aluminum6061);
        assert!(cmd.execute(&mut scene).is_ok());

        let mp = cmd.mass_properties.as_ref().unwrap();
        assert!((mp.volume_m3 - 1.0).abs() < 1e-3);
        assert!((mp.mass_kg - 2700.0).abs() < 5.0);

        assert!(cmd.undo(&mut scene).is_ok());
        assert!(cmd.mass_properties.is_none());
    }
}
