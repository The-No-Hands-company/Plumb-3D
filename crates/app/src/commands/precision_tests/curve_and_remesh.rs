use core_math::Transform;
use geo_kernel::Primitives;
use graph_engine::{HistoryManager, NodeData, SceneGraph, SceneNode};


#[test]

fn test_curve_loft_command_execution_and_undo() {
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    // Create 2 circular splines at heights Y = 0.0 and Y = 2.0
    let spline_bottom = geo_kernel::Spline::circle(1.0, core_math::Vec3::ZERO);
    let spline_top = geo_kernel::Spline::circle(0.5, core_math::Vec3::new(0.0, 2.0, 0.0));

    let node_c1 = scene.add_node(SceneNode::new_curve(
        "Circle_Bottom",
        Transform::IDENTITY,
        spline_bottom,
    ));
    let node_c2 = scene.add_node(SceneNode::new_curve(
        "Circle_Top",
        Transform::IDENTITY,
        spline_top,
    ));

    let loft_cmd = Box::new(crate::commands::modeling::curves::LoftCurvesCommand {
        curve_node_ids: vec![node_c1, node_c2],
        samples_per_curve: 16,
        closed_u: true,
        closed_v: false,
        created_node_id: None,
    });

    history
        .execute(loft_cmd, &mut scene)
        .expect("Loft execution should succeed");

    // Verify lofted mesh node was created in scene
    assert_eq!(scene.nodes.len(), 3);
    let loft_id = scene
        .nodes
        .keys()
        .find(|&id| id != node_c1 && id != node_c2)
        .unwrap();
    {
        let node = scene.nodes.get(loft_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(base_mesh.vertices.len() >= 32);
            assert!(base_mesh.faces.len() >= 16);
        } else {
            panic!("Lofted node is not a mesh");
        }
    }

    // Undo should remove the lofted surface node
    history.undo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 2);
    assert!(!scene.nodes.contains_key(loft_id));
}

#[test]
fn test_skin_envelope_generation_and_modifier() {
    use geo_kernel::{Mesh, Modifier, SkinEnvelopeModifier};
    let mut wireframe = Mesh::new();
    let v0 = wireframe.add_vertex(core_math::Vec3::new(0.0, 0.0, 0.0));
    let v1 = wireframe.add_vertex(core_math::Vec3::new(0.0, 1.0, 0.0));
    let v2 = wireframe.add_vertex(core_math::Vec3::new(1.0, 1.0, 0.0));

    // Add wireframe edges forming an L-shape
    wireframe.add_edge(v0, v1).unwrap();
    wireframe.add_edge(v1, v2).unwrap();

    // Generate skin envelope directly
    let skinned = wireframe
        .generate_skin_envelope(0.2, 1)
        .expect("Skin envelope generation should succeed");
    assert!(!skinned.vertices.is_empty());
    assert!(skinned.faces.len() >= 8); // At least 2 edge sleeves (4 faces each)

    // Verify SkinEnvelopeModifier
    let mut modifier = SkinEnvelopeModifier::new(0.15);
    modifier.smooth_iterations = 2;
    let mod_result = modifier
        .apply(&wireframe)
        .expect("SkinEnvelopeModifier should succeed");
    assert!(mod_result.faces.len() >= 8);
}

#[test]
fn test_voxel_remesh_command_execution_and_undo() {
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    let cube = Primitives::create_cube(2.0);
    let orig_faces = cube.faces.len();
    let node_id = scene.add_node(SceneNode::new_mesh("Cube", Transform::IDENTITY, cube));

    let cmd = Box::new(crate::commands::VoxelRemeshCommand {
        node_id,
        voxel_size: 0.4,
        old_mesh: None,
    });

    history
        .execute(cmd, &mut scene)
        .expect("VoxelRemeshCommand execute should succeed");

    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(base_mesh.faces.len() >= 20);
            assert_ne!(base_mesh.faces.len(), orig_faces);
        } else {
            panic!("Expected mesh");
        }
    }

    // Undo should restore original 6-faced cube mesh
    history.undo(&mut scene).unwrap();
    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert_eq!(base_mesh.faces.len(), orig_faces);
        } else {
            panic!("Expected mesh");
        }
    }
}

#[test]
fn test_curve_pen_command_execution_and_undo() {
    use geo_kernel::{BezierPoint, Spline};
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    let p0 = BezierPoint::sharp(core_math::Vec3::new(0.0, 0.0, 0.0));
    let p1 = BezierPoint::smooth(
        core_math::Vec3::new(1.0, 2.0, 0.0),
        core_math::Vec3::new(0.5, 0.0, 0.0),
    );
    let p2 = BezierPoint::sharp(core_math::Vec3::new(2.0, 0.0, 0.0));

    let spline = Spline::with_points(vec![p0, p1, p2], true);
    let cmd = Box::new(crate::commands::CreateCurveNodeCommand {
        name: "Pen_Curve_Test".into(),
        spline,
        created_node_id: None,
    });

    history
        .execute(cmd, &mut scene)
        .expect("CreateCurveNodeCommand should succeed");

    assert_eq!(scene.nodes.len(), 1);
    let curve_id = scene.nodes.keys().next().unwrap();
    {
        let node = scene.nodes.get(curve_id).unwrap();
        assert_eq!(node.name, "Pen_Curve_Test");
        if let NodeData::Curve { spline: s, .. } = &node.data {
            assert_eq!(s.points.len(), 3);
            assert!(s.is_closed);
            assert_eq!(s.points[1].handle_out, core_math::Vec3::new(0.5, 0.0, 0.0));
        } else {
            panic!("Expected curve node");
        }
    }

    // Undo should remove the curve node
    history.undo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 0);
}

#[test]
fn test_curve_fillet_corners_command_execution_and_undo() {
    use geo_kernel::{BezierPoint, Spline};
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    // Create a closed sharp rectangle (4 corners)
    let p0 = BezierPoint::sharp(core_math::Vec3::new(0.0, 0.0, 0.0));
    let p1 = BezierPoint::sharp(core_math::Vec3::new(2.0, 0.0, 0.0));
    let p2 = BezierPoint::sharp(core_math::Vec3::new(2.0, 2.0, 0.0));
    let p3 = BezierPoint::sharp(core_math::Vec3::new(0.0, 2.0, 0.0));
    let spline = Spline::with_points(vec![p0, p1, p2, p3], true);

    let node = SceneNode::new_curve("Rect_Spline", core_math::Transform::IDENTITY, spline);
    let curve_id = scene.add_node(node);

    // Apply Fillet corners
    let fillet_cmd = Box::new(crate::commands::FilletCurveCommand::all(curve_id, 0.3));

    history
        .execute(fillet_cmd, &mut scene)
        .expect("FilletCurveCommand should succeed");

    {
        let node = scene.nodes.get(curve_id).unwrap();
        if let NodeData::Curve { spline: s, .. } = &node.data {
            // 4 sharp corners filleted into 8 tangent arc points
            assert_eq!(s.points.len(), 8);
            assert!(s.is_closed);
            // Non-zero tangent handles for curvature
            assert!(s.points[0].handle_out.length() > 0.0 || s.points[1].handle_in.length() > 0.0);
        } else {
            panic!("Expected curve node");
        }
    }

    // Undo should restore original 4 corners
    history.undo(&mut scene).unwrap();
    {
        let node = scene.nodes.get(curve_id).unwrap();
        if let NodeData::Curve { spline: s, .. } = &node.data {
            assert_eq!(s.points.len(), 4);
        }
    }

    // Redo should restore 8 filleted points
    history.redo(&mut scene).unwrap();
    {
        let node = scene.nodes.get(curve_id).unwrap();
        if let NodeData::Curve { spline: s, .. } = &node.data {
            assert_eq!(s.points.len(), 8);
        }
    }
}

#[test]
fn test_lathe_curve_command_execution_and_undo() {
    use geo_kernel::{BezierPoint, Spline};
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    // Create a vertical profile spline for a vase/chalice (X = radius, Y = height)
    let p0 = BezierPoint::sharp(core_math::Vec3::new(0.0, 0.0, 0.0));
    let p1 = BezierPoint::sharp(core_math::Vec3::new(1.0, 0.0, 0.0));
    let p2 = BezierPoint::sharp(core_math::Vec3::new(0.5, 1.0, 0.0));
    let p3 = BezierPoint::sharp(core_math::Vec3::new(1.2, 2.0, 0.0));
    let spline = Spline::with_points(vec![p0, p1, p2, p3], false);

    let node = SceneNode::new_curve("Vase_Profile", core_math::Transform::IDENTITY, spline);
    let curve_id = scene.add_node(node);

    let lathe_cmd = Box::new(crate::commands::LatheCurveCommand {
        curve_node_id: curve_id,
        segments: 16,
        angle_degrees: 360.0,
        created_node_id: None,
    });

    history
        .execute(lathe_cmd, &mut scene)
        .expect("LatheCurveCommand should succeed");

    assert_eq!(scene.nodes.len(), 2);
    let mesh_id = scene.nodes.keys().find(|&k| k != curve_id).unwrap();
    {
        let node = scene.nodes.get(mesh_id).unwrap();
        assert!(node.name.contains("revolve"));
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(base_mesh.face_count() > 30);
            assert!(base_mesh.vertex_count() > 30);
            assert!(base_mesh.validate().is_ok());
        } else {
            panic!("Expected mesh node");
        }
    }

    // Undo should remove the revolve mesh
    history.undo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 1);
    assert!(scene.nodes.contains_key(curve_id));

    // Redo should restore it
    history.redo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 2);
}

#[test]
fn test_duplicate_node_command_execution_and_undo() {
    let mut scene = SceneGraph::new();
    let mut history = HistoryManager::new();

    // Create base tower node
    let tower_mesh = Primitives::create_cylinder(2.0, 6.0, 16);
    let tower_node = SceneNode::new_mesh(
        "CastleTower_NW",
        core_math::Transform::from_translation(core_math::vec3(0.0, 3.0, 0.0)),
        tower_mesh,
    );
    let nw_tower_id = scene.add_node(tower_node);

    // Duplicate to NE tower with offset X = +15m
    let dup_cmd = Box::new(crate::commands::DuplicateNodeCommand::new(
        nw_tower_id,
        core_math::vec3(15.0, 0.0, 0.0),
    ));

    history
        .execute(dup_cmd, &mut scene)
        .expect("DuplicateNodeCommand should succeed");

    assert_eq!(scene.nodes.len(), 2);
    let ne_tower_id = scene.nodes.keys().find(|&k| k != nw_tower_id).unwrap();
    {
        let ne_tower = scene.nodes.get(ne_tower_id).unwrap();
        assert_eq!(ne_tower.name, "CastleTower_NW_copy");
        assert_eq!(
            ne_tower.local_transform.translation,
            core_math::vec3(15.0, 3.0, 0.0)
        );
        if let NodeData::Mesh { base_mesh, .. } = &ne_tower.data {
            assert_eq!(base_mesh.faces.len(), 18);
            assert!(base_mesh.validate().is_ok());
        } else {
            panic!("Expected mesh node");
        }
    }

    // Undo should cleanly remove duplicated node
    history.undo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 1);
    assert!(scene.nodes.contains_key(nw_tower_id));

    // Redo should restore duplicated node
    history.redo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), 2);
}

#[test]
fn test_variable_radius_fillet_and_weld_commands() {
    let mut scene = SceneGraph::new();
    let mut history = graph_engine::HistoryManager::new();

    let cube = Primitives::create_cube(2.0);
    let edge_key = cube.edges.keys().next().unwrap();
    let node_id = scene.add_node(SceneNode::new_mesh("BevelCube", Transform::IDENTITY, cube));

    // 1. Variable Fillet Command
    let vf_cmd = Box::new(crate::commands::VariableRadiusFilletCommand {
        node_id,
        edges: vec![edge_key],
        r1: 0.1,
        r2: 0.3,
        segments: 2,
        continuity: geo_kernel::FilletContinuity::G2Curvature,
        old_mesh: None,
    });
    history
        .execute(vf_cmd, &mut scene)
        .expect("variable fillet execute");

    // 2. Undo & Redo
    history.undo(&mut scene).expect("variable fillet undo");
    history.redo(&mut scene).expect("variable fillet redo");

    // 3. Generate Weld Bead Command
    let weld_cmd = Box::new(crate::commands::GenerateWeldBeadCommand {
        node_id,
        edges: vec![edge_key],
        radius: 0.08,
        style: geo_kernel::WeldStyle::TigWeld,
        old_mesh: None,
    });
    history
        .execute(weld_cmd, &mut scene)
        .expect("weld bead execute");
    history.undo(&mut scene).expect("weld bead undo");
}
