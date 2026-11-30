//! Undoable Command for Generating CAM Toolpaths & RS-274 G-Code.
//!
//! Generates 2.5D facing, adaptive volume roughing, 3D contoured ball-end
//! surfacing, or peck drilling toolpaths for a workpiece mesh.

use core_math::Vec3;
use geo_kernel::{
    generate_3d_surfacing_toolpath, generate_adaptive_roughing_toolpath,
    generate_drilling_toolpath, generate_facing_toolpath, CamOpSettings, CamOperationType, CncTool,
    CncToolpath, GCodeConfig, GCodePostProcessor,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

/// Undoable command to generate CNC toolpath and post-processed G-code for a solid mesh.
#[derive(Debug)]
pub struct GenerateToolpathCommand {
    node_id: NodeId,
    pub tool: CncTool,
    pub settings: CamOpSettings,
    pub gcode_config: GCodeConfig,
    pub toolpath: Option<CncToolpath>,
    pub gcode: Option<String>,
}

impl GenerateToolpathCommand {
    pub fn new(
        node_id: NodeId,
        tool: CncTool,
        settings: CamOpSettings,
        gcode_config: GCodeConfig,
    ) -> Self {
        Self {
            node_id,
            tool,
            settings,
            gcode_config,
            toolpath: None,
            gcode: None,
        }
    }
}

impl Command for GenerateToolpathCommand {
    fn name(&self) -> &str {
        "Generate CAM Toolpath & G-Code"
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

        let aabb = base_mesh.compute_aabb();
        let margin = self.tool.radius() + 5.0;
        let stock_min = Vec3::new(aabb.min.x - margin, aabb.min.y - margin, aabb.min.z);
        let stock_max = Vec3::new(aabb.max.x + margin, aabb.max.y + margin, aabb.max.z);

        let tp = match self.settings.op_type {
            CamOperationType::Facing => {
                let target_z = aabb.max.z;
                generate_facing_toolpath(stock_min, stock_max, target_z, &self.tool, &self.settings)
            }
            CamOperationType::AdaptiveRoughing => generate_adaptive_roughing_toolpath(
                base_mesh,
                stock_min,
                stock_max,
                &self.tool,
                &self.settings,
            ),
            CamOperationType::Parallel3DSurfacing => {
                generate_3d_surfacing_toolpath(base_mesh, &self.tool, &self.settings)
            }
            CamOperationType::PeckDrilling => {
                // Collect top vertex coordinates as sample drill hole centers
                let mut hole_centers: Vec<Vec3> = Vec::new();
                for (_, v) in &base_mesh.vertices {
                    if (v.position.z - aabb.max.z).abs() < 1e-2 {
                        if !hole_centers
                            .iter()
                            .any(|h| (h.x - v.position.x).hypot(h.y - v.position.y) < 2.0)
                        {
                            hole_centers.push(v.position);
                        }
                    }
                }
                if hole_centers.is_empty() {
                    hole_centers.push(Vec3::new(0.0, 0.0, aabb.max.z));
                }
                let depth = (aabb.max.z - aabb.min.z).max(5.0);
                generate_drilling_toolpath(&hole_centers, depth, &self.tool, &self.settings)
            }
        };

        let gcode = GCodePostProcessor::generate(&tp, &self.gcode_config);
        self.toolpath = Some(tp);
        self.gcode = Some(gcode);

        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.toolpath = None;
        self.gcode = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Transform;
    use geo_kernel::Primitives;
    use graph_engine::SceneNode;

    #[test]
    fn test_cam_command_execution_and_undo() {
        let mut scene = SceneGraph::new();
        let cube = Primitives::create_cube(20.0);
        let node_id = scene.add_node(SceneNode::new_mesh("StockPart", Transform::IDENTITY, cube));

        let tool = CncTool::flat_endmill(1, 8.0, 4, 12000.0, 1500.0);
        let settings = CamOpSettings::facing(10.0, 8.0, tool.diameter);
        let gcode_cfg = GCodeConfig::default();

        let mut cmd = GenerateToolpathCommand::new(node_id, tool, settings, gcode_cfg);
        assert!(cmd.execute(&mut scene).is_ok());

        assert!(cmd.toolpath.is_some());
        assert!(cmd.gcode.is_some());
        let gcode_str = cmd.gcode.as_ref().unwrap();
        assert!(gcode_str.contains("G90"));
        assert!(gcode_str.contains("M30"));

        assert!(cmd.undo(&mut scene).is_ok());
        assert!(cmd.toolpath.is_none());
        assert!(cmd.gcode.is_none());
    }
}
