use graph_engine::{NodeData, SceneGraph, SceneNode};



#[test]

fn test_trim_curve_command_execution_and_undo() {
    use crate::commands::TrimCurveCommand;
    use core_math::Vec3;
    use geo_kernel::Spline;

    let mut scene = SceneGraph::new();
    let target = Spline::polyline(
        &[Vec3::new(-3.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0)],
        false,
    );
    let cutter = Spline::circle(1.0, Vec3::ZERO);

    let target_id = scene.add_node(SceneNode::new_curve(
        "TargetLine",
        core_math::Transform::IDENTITY,
        target,
    ));
    let cutter_id = scene.add_node(SceneNode::new_curve(
        "CutterCircle",
        core_math::Transform::IDENTITY,
        cutter,
    ));

    let mut history = graph_engine::HistoryManager::new();
    let cmd = Box::new(TrimCurveCommand::new(target_id, cutter_id, true, 0.1));

    history.execute(cmd, &mut scene).unwrap();

    let pt_count_trimmed = {
        let node = scene.nodes.get(target_id).unwrap();
        if let NodeData::Curve { spline, .. } = &node.data {
            spline.points.len()
        } else {
            0
        }
    };
    assert!(pt_count_trimmed >= 2);

    // Test Undo
    history.undo(&mut scene).unwrap();
    let pt_count_undone = {
        let node = scene.nodes.get(target_id).unwrap();
        if let NodeData::Curve { spline, .. } = &node.data {
            spline.points.len()
        } else {
            0
        }
    };
    assert_eq!(pt_count_undone, 2);
}

#[test]
fn test_connect_tangent_arc_command_and_undo() {
    use crate::commands::ConnectTangentArcCommand;
    use core_math::Vec3;
    use geo_kernel::Spline;

    let mut scene = SceneGraph::new();
    let c1 = Spline::polyline(
        &[Vec3::new(-2.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0)],
        false,
    );
    let c2 = Spline::polyline(&[Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 2.0)], false);

    let id1 = scene.add_node(SceneNode::new_curve(
        "Curve1",
        core_math::Transform::IDENTITY,
        c1,
    ));
    let id2 = scene.add_node(SceneNode::new_curve(
        "Curve2",
        core_math::Transform::IDENTITY,
        c2,
    ));

    let mut history = graph_engine::HistoryManager::new();
    let cmd = Box::new(ConnectTangentArcCommand::new(id1, 1, id2, 0));

    let initial_node_count = scene.nodes.len();
    history.execute(cmd, &mut scene).unwrap();
    assert_eq!(scene.nodes.len(), initial_node_count + 1);

    history.undo(&mut scene).unwrap();
    assert_eq!(scene.nodes.len(), initial_node_count);
}

#[test]
fn test_bevel_edge_command_multi_segment_profile_and_undo() {
    use crate::commands::BevelEdgeCommand;
    use geo_kernel::{BevelProfile, Primitives};

    let mut scene = SceneGraph::new();
    let mesh = Primitives::create_cube(2.0);
    let id = scene.add_node(SceneNode::new_mesh(
        "Cube",
        core_math::Transform::IDENTITY,
        mesh,
    ));

    let initial_face_count = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.faces.len()
        } else {
            0
        }
    };

    let edge = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.edges.keys().next().unwrap()
        } else {
            panic!("Expected mesh")
        }
    };

    let mut history = graph_engine::HistoryManager::new();
    let cmd = Box::new(BevelEdgeCommand {
        node_id: id,
        edges: vec![edge],
        width: 0.2,
        segments: 3,
        profile: BevelProfile::Round(0.5),
        old_mesh: None,
    });

    history.execute(cmd, &mut scene).unwrap();
    let beveled_face_count = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.faces.len()
        } else {
            0
        }
    };
    // 3 segments creates 3 bevel facet strips replacing the original edge seam
    assert!(beveled_face_count > initial_face_count);

    history.undo(&mut scene).unwrap();
    let restored_face_count = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.faces.len()
        } else {
            0
        }
    };
    assert_eq!(restored_face_count, initial_face_count);
}

#[test]
fn test_curve_fillet_g2_continuity_and_undo() {
    use crate::commands::FilletCurveCommand;
    use core_math::Vec3;
    use geo_kernel::{FilletContinuity, Spline};

    let mut scene = SceneGraph::new();
    let rect = Spline::polyline(
        &[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, 2.0),
        ],
        true,
    );

    let id = scene.add_node(SceneNode::new_curve(
        "Rect",
        core_math::Transform::IDENTITY,
        rect,
    ));

    let mut history = graph_engine::HistoryManager::new();
    // G2 continuity inserts smooth apex knot at each corner (3 knots per corner instead of 2 in G1)
    let cmd = Box::new(FilletCurveCommand::with_continuity(
        id,
        0.4,
        None,
        FilletContinuity::G2Curvature,
    ));

    history.execute(cmd, &mut scene).unwrap();
    let pt_count = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Curve { spline, .. } = &node.data {
            spline.points.len()
        } else {
            0
        }
    };
    // 4 corners * 3 knots = 12 knots for G2 fillet
    assert_eq!(pt_count, 12);

    history.undo(&mut scene).unwrap();
    let restored_count = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Curve { spline, .. } = &node.data {
            spline.points.len()
        } else {
            0
        }
    };
    assert_eq!(restored_count, 4);
}

#[test]
fn test_uv_pinning_and_pinned_relaxation_command() {
    use crate::commands::uv::{PinUvsCommand, RelaxUvsCommand};
    use geo_kernel::Primitives;

    let mut scene = SceneGraph::new();
    let plane = Primitives::create_plane(2.0, 2.0, 3, 3);
    let id = scene.add_node(SceneNode::new_mesh(
        "Plane",
        core_math::Transform::IDENTITY,
        plane,
    ));

    let mut history = graph_engine::HistoryManager::new();

    // Pick one interior vertex
    let (target_vk, original_uv) = {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let vk = base_mesh.vertices.keys().next().unwrap();
            (vk, base_mesh.vertices[vk].uv)
        } else {
            panic!("Expected mesh");
        }
    };

    // Execute PinUvsCommand to pin this vertex
    let pin_cmd = Box::new(PinUvsCommand {
        node_id: id,
        vertices: vec![target_vk],
        pin: true,
        old_pinned_states: Vec::new(),
    });
    history.execute(pin_cmd, &mut scene).unwrap();

    {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(base_mesh.vertices[target_vk].uv_pinned);
        }
    }

    // Run RelaxUvsCommand
    let relax_cmd = Box::new(RelaxUvsCommand {
        node_id: id,
        iterations: 15,
        factor: 0.8,
        old_mesh: None,
    });
    history.execute(relax_cmd, &mut scene).unwrap();

    // Verify pinned vertex UV remained exactly anchored
    {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert_eq!(base_mesh.vertices[target_vk].uv, original_uv);
        }
    }

    // Undo relax
    history.undo(&mut scene).unwrap();

    // Undo pin
    history.undo(&mut scene).unwrap();
    {
        let node = scene.nodes.get(id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(!base_mesh.vertices[target_vk].uv_pinned);
        }
    }
}

#[test]
fn test_interactive_bone_weight_normalization_brush() {
    use geo_kernel::{sculpt::BrushFalloff, Primitives};

    let mut mesh = Primitives::create_cube(2.0);
    let g0 = mesh.add_vertex_group("Bone.UpperArm");
    let g1 = mesh.add_vertex_group("Bone.Forearm");

    let center_hit = core_math::vec3(1.0, 1.0, 1.0);
    // Find closest vertex to center_hit
    let (target_vk, _) = mesh
        .vertices
        .iter()
        .min_by(|(_, a), (_, b)| {
            let da = (a.position - center_hit).length_squared();
            let db = (b.position - center_hit).length_squared();
            da.partial_cmp(&db).unwrap()
        })
        .unwrap();

    // Assign unnormalized bone weights summing to 1.4
    mesh.vertex_groups[g0].set_weight(target_vk, 0.8);
    mesh.vertex_groups[g1].set_weight(target_vk, 0.6);

    let initial_sum =
        mesh.vertex_groups[g0].get_weight(target_vk) + mesh.vertex_groups[g1].get_weight(target_vk);
    assert!((initial_sum - 1.4).abs() < 1e-4);

    // Apply interactive normalize brush with strength = 1.0
    let affected = mesh.apply_normalize_weight_brush(center_hit, 1.5, 1.0, BrushFalloff::Linear);
    assert!(affected > 0);

    // Verify weights now sum to exactly 1.0
    let w0 = mesh.vertex_groups[g0].get_weight(target_vk);
    let w1 = mesh.vertex_groups[g1].get_weight(target_vk);
    let normalized_sum = w0 + w1;
    assert!((normalized_sum - 1.0).abs() < 1e-4);
    assert!((w0 - (0.8 / 1.4)).abs() < 1e-3);
    assert!((w1 - (0.6 / 1.4)).abs() < 1e-3);
}
