//! End-to-end CAD workflow verification: 2D sketch -> extruded solid -> CAM toolpaths -> G-code.
//!
//! Confirms the headline CAD path executes through the real undoable commands
//! (no UI), and that the output is structurally valid and geometrically bounded.

use super::modeling::*;
use core_math::vec2;
use geo_kernel::{
    CamOpSettings, CamOperationType, CncTool, GCodeConfig, GCodePostProcessor, Workplane,
};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

fn build_extruded_bracket(scene: &mut SceneGraph) -> NodeId {
    let mut create = CreateSketchNodeCommand {
        name: "Bracket_Profile".into(),
        workplane: Workplane::xy(),
        created_node_id: None,
    };
    create.execute(scene).expect("sketch node creation");
    let sketch_id = create.created_node_id.expect("sketch id");

    if let NodeData::Sketch { sketch, .. } = &mut scene.nodes.get_mut(sketch_id).unwrap().data {
        sketch.add_rectangle(vec2(0.0, 0.0), vec2(40.0, 20.0));
    } else {
        panic!("expected sketch node");
    }

    let mut extrude = ExtrudeSketchCommand::new(sketch_id, 15.0);
    extrude.execute(scene).expect("extrusion");
    extrude.created_mesh_node_id.expect("solid id")
}

fn run_cam(
    scene: &mut SceneGraph,
    solid: NodeId,
    settings: CamOpSettings,
    tool: CncTool,
) -> GenerateToolpathCommand {
    let mut cmd = GenerateToolpathCommand::new(solid, tool, settings, GCodeConfig::default());
    cmd.execute(scene).expect("toolpath generation");
    cmd
}

#[test]
fn test_sketch_to_gcode_facing_pipeline() {
    let mut scene = SceneGraph::new();
    let solid = build_extruded_bracket(&mut scene);

    if let NodeData::Mesh { base_mesh, .. } = &scene.nodes[solid].data {
        assert_eq!(
            base_mesh.euler_characteristic(),
            2,
            "extruded solid must be a closed 2-manifold"
        );
    } else {
        panic!("expected solid mesh");
    }

    let tool = CncTool::flat_endmill(1, 8.0, 4, 12000.0, 1500.0);
    let settings = CamOpSettings::facing(20.0, 15.0, tool.diameter);
    let cmd = run_cam(&mut scene, solid, settings, tool);

    let gcode = cmd.gcode.as_ref().expect("gcode produced");
    let moves = GCodePostProcessor::validate(gcode).expect("gcode must be structurally valid");
    assert!(moves > 0, "program must contain motion commands");

    let tp = cmd.toolpath.as_ref().expect("toolpath produced");
    assert!(tp.total_distance_mm() > 0.0);
    assert!(tp.total_time_secs() > 0.0);
}

#[test]
fn test_sketch_to_gcode_drilling_and_roughing_pipelines() {
    let mut scene = SceneGraph::new();
    let solid = build_extruded_bracket(&mut scene);

    let drill = CncTool::drill(2, 6.0, 118.0, 8000.0, 400.0);
    let drill_settings = CamOpSettings::peck_drilling(15.0, 15.0, 5.0);
    assert_eq!(drill_settings.op_type, CamOperationType::PeckDrilling);
    let drill_cmd = run_cam(&mut scene, solid, drill_settings, drill);
    GCodePostProcessor::validate(drill_cmd.gcode.as_ref().unwrap()).expect("drilling gcode valid");

    let mill = CncTool::flat_endmill(3, 6.0, 3, 10000.0, 1200.0);
    let rough_settings = CamOpSettings::adaptive_roughing(15.0, 0.0, mill.diameter);
    let rough_cmd = run_cam(&mut scene, solid, rough_settings, mill);
    GCodePostProcessor::validate(rough_cmd.gcode.as_ref().unwrap()).expect("roughing gcode valid");
}

#[test]
fn test_cam_rejects_non_mesh_node_and_undo_clears_output() {
    let mut scene = SceneGraph::new();
    let mut create = CreateSketchNodeCommand {
        name: "JustASketch".into(),
        workplane: Workplane::xy(),
        created_node_id: None,
    };
    create.execute(&mut scene).unwrap();
    let sketch_id = create.created_node_id.unwrap();

    let tool = CncTool::flat_endmill(1, 8.0, 4, 12000.0, 1500.0);
    let settings = CamOpSettings::facing(10.0, 8.0, tool.diameter);
    let mut cmd = GenerateToolpathCommand::new(sketch_id, tool, settings, GCodeConfig::default());
    assert!(
        cmd.execute(&mut scene).is_err(),
        "CAM on a sketch node must fail cleanly"
    );

    let solid = build_extruded_bracket(&mut scene);
    let tool = CncTool::flat_endmill(1, 8.0, 4, 12000.0, 1500.0);
    let settings = CamOpSettings::facing(20.0, 15.0, tool.diameter);
    let mut ok = run_cam(&mut scene, solid, settings, tool);
    ok.undo(&mut scene).unwrap();
    assert!(ok.gcode.is_none() && ok.toolpath.is_none());
}
