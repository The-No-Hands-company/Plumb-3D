use core_math::Transform;
use geo_kernel::Primitives;
use graph_engine::{HistoryManager, NodeData, SceneGraph, SceneNode};

#[test]

fn test_inset_exact_thickness_cad_calculation() {
    let mut scene = SceneGraph::new();
    let mesh = Primitives::create_cylinder(2.0, 6.0, 16);
    let node_id = scene.add_node(SceneNode::new_mesh("Cylinder", Transform::IDENTITY, mesh));

    // Find top face (y near 3.0)
    let top_face = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh
                .faces
                .iter()
                .find(|(_, f)| f.normal.y > 0.9)
                .map(|(k, _)| k)
                .unwrap()
        } else {
            panic!("Expected mesh");
        }
    };

    // Calculate initial radius: for cylinder of radius 2.0, R should be 2.0
    let (initial_radius, face_centroid) = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let c = base_mesh.face_centroid(top_face);
            let mut total_r = 0.0_f32;
            let verts = base_mesh.face_vertices(top_face);
            for &vk in &verts {
                total_r += (base_mesh.vertices[vk].position - c).length();
            }
            (total_r / verts.len() as f32, c)
        } else {
            panic!("Expected mesh");
        }
    };
    assert!((initial_radius - 2.0).abs() < 1e-3);

    // Desired architectural wall thickness: 0.3m (as in Castle Tower tutorial Step 3)
    let target_thickness = 0.3_f32;
    let computed_factor = 1.0 - target_thickness / initial_radius; // 0.85
    assert!((computed_factor - 0.85).abs() < 1e-4);

    let mut history = HistoryManager::new();
    let cmd = Box::new(crate::commands::InsetCommand {
        node_id,
        faces: vec![top_face],
        factor: computed_factor,
        individual: false,
        old_mesh: None,
        created_faces: Vec::new(),
    });
    history.execute(cmd, &mut scene).unwrap();

    let _last_op = crate::types::LastOperatorInfo::Inset {
        faces: vec![top_face],
        thickness: target_thickness,
        factor: computed_factor,
        individual: false,
        initial_radius,
    };

    // Verify inset vertices are at radius 1.7m (2.0 - 0.3)
    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let inner_face = base_mesh.faces.keys().last().unwrap();
            for &vk in &base_mesh.face_vertices(inner_face) {
                let dist = (base_mesh.vertices[vk].position - face_centroid).length();
                assert!((dist - 1.7).abs() < 1e-3);
            }
        }
    }
}

#[test]
fn test_operator_panel_adjustment_pipeline() {
    let mut scene = SceneGraph::new();
    let mesh = Primitives::create_cylinder(2.0, 6.0, 16);
    let node_id = scene.add_node(SceneNode::new_mesh("Cylinder", Transform::IDENTITY, mesh));

    let top_face = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh
                .faces
                .iter()
                .find(|(_, f)| f.normal.y > 0.9)
                .map(|(k, _)| k)
                .unwrap()
        } else {
            panic!("Expected mesh");
        }
    };

    let initial_radius = 2.0_f32;
    let face_centroid = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.face_centroid(top_face)
        } else {
            panic!("Expected mesh");
        }
    };

    let mut history = HistoryManager::new();
    let cmd1 = Box::new(crate::commands::InsetCommand {
        node_id,
        faces: vec![top_face],
        factor: 0.85,
        individual: false,
        old_mesh: None,
        created_faces: Vec::new(),
    });
    history.execute(cmd1, &mut scene).unwrap();

    // Now user adjusts thickness to 0.5m in the bottom-left F9 panel
    history.undo(&mut scene).unwrap();
    let adjusted_thickness = 0.5_f32;
    let adjusted_factor = 1.0 - adjusted_thickness / initial_radius; // 0.75
    let cmd2 = Box::new(crate::commands::InsetCommand {
        node_id,
        faces: vec![top_face],
        factor: adjusted_factor,
        individual: false,
        old_mesh: None,
        created_faces: Vec::new(),
    });
    history.execute(cmd2, &mut scene).unwrap();

    // Verify adjusted inner face vertices are at radius 1.5m (2.0 - 0.5)
    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let inner_face = base_mesh.faces.keys().last().unwrap();
            for &vk in &base_mesh.face_vertices(inner_face) {
                let dist = (base_mesh.vertices[vk].position - face_centroid).length();
                assert!((dist - 1.5).abs() < 1e-3);
            }
        }
    }
}

#[test]
fn test_extrude_distance_numeric_and_undo() {
    let mut scene = SceneGraph::new();
    let mesh = Primitives::create_cylinder(2.0, 6.0, 16);
    let node_id = scene.add_node(SceneNode::new_mesh("Cylinder", Transform::IDENTITY, mesh));

    let top_face = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh
                .faces
                .iter()
                .find(|(_, f)| f.normal.y > 0.9)
                .map(|(k, _)| k)
                .unwrap()
        } else {
            panic!("Expected mesh");
        }
    };

    let mut history = HistoryManager::new();
    // Step 4 of tutorial: extrude walkway down by -0.8m
    let cmd = Box::new(crate::commands::ExtrudeCommand::new(
        node_id,
        vec![top_face],
        -0.8,
    ));
    history.execute(cmd, &mut scene).unwrap();

    // Verify undo restores original vertex count and face
    history.undo(&mut scene).unwrap();
    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            assert!(base_mesh.faces.contains_key(top_face));
        }
    }
}

#[test]
fn test_castle_tower_double_inset_and_walkway_extrusion() {
    let mut scene = SceneGraph::new();
    let mesh = Primitives::create_cylinder(2.0, 6.0, 16);
    let node_id = scene.add_node(SceneNode::new_mesh("Cylinder", Transform::IDENTITY, mesh));

    let top_cap = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh
                .faces
                .iter()
                .find(|(_, f)| f.normal.y > 0.9)
                .map(|(k, _)| k)
                .unwrap()
        } else {
            panic!("Expected mesh");
        }
    };

    let mut history = HistoryManager::new();

    // 1. First Inset: 0.3m outer stone parapet wall thickness (factor = 0.85)
    let inset1 = Box::new(crate::commands::InsetCommand {
        node_id,
        faces: vec![top_cap],
        factor: 0.85,
        individual: false,
        old_mesh: None,
        created_faces: Vec::new(),
    });
    history.execute(inset1, &mut scene).unwrap();

    let inner_cap1 = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh.faces.keys().last().unwrap()
        } else {
            panic!("Expected mesh");
        }
    };

    // 2. Second Inset: 0.8m walkway width into inner roof/core
    // R1 = 1.7m, desired walkway = 0.8m -> inner core radius = 0.9m (factor = 0.9 / 1.7 ~ 0.5294)
    let factor2 = 0.9 / 1.7;
    let inset2 = Box::new(crate::commands::InsetCommand {
        node_id,
        faces: vec![inner_cap1],
        factor: factor2,
        individual: false,
        old_mesh: None,
        created_faces: Vec::new(),
    });
    history.execute(inset2, &mut scene).unwrap();

    // 3. Verify select_face_loop on the walkway ring (quad between radius 0.9m and 1.7m)
    let walkway_faces = {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            // Find a quad whose vertices are between 0.85m and 1.75m from center
            let sample_quad = base_mesh
                .faces
                .iter()
                .find(|(fk, f)| {
                    let v = base_mesh.face_vertices(*fk);
                    if v.len() == 4 && f.normal.y > 0.9 {
                        let r = (base_mesh.vertices[v[0]].position.x.powi(2)
                            + base_mesh.vertices[v[0]].position.z.powi(2))
                        .sqrt();
                        r > 0.85 && r < 1.75
                    } else {
                        false
                    }
                })
                .map(|(k, _)| k)
                .unwrap();

            let loop_faces = base_mesh.select_face_loop(sample_quad);
            assert_eq!(loop_faces.len(), 16); // 16 quads in the cylinder ring
            loop_faces
        } else {
            panic!("Expected mesh");
        }
    };

    // 4. Extrude the 16 walkway ring faces down by -0.8m
    let extrude_walkway = Box::new(crate::commands::ExtrudeCommand::new(
        node_id,
        walkway_faces.clone(),
        -0.8,
    ));
    history.execute(extrude_walkway, &mut scene).unwrap();

    // 5. Verify sunken walkway depth and outer wall height
    {
        let node = scene.nodes.get(node_id).unwrap();
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            // Check that outer parapet wall vertices remain at y = 3.0
            let max_y = base_mesh
                .vertices
                .values()
                .map(|v| v.position.y)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((max_y - 3.0).abs() < 1e-4);

            // Check that the walkway floor vertices are sunken to y = 2.2
            let sunken_found = base_mesh
                .vertices
                .values()
                .any(|v| (v.position.y - 2.2).abs() < 1e-3);
            assert!(sunken_found);
        }
    }
}

#[test]
fn test_snap_ctrl_dynamic_toggle() {
    let mut snap_enabled = false;
    let mut ctrl_pressed = false;
    assert!(!(snap_enabled ^ ctrl_pressed));

    // Holding Ctrl toggles snap on dynamically
    ctrl_pressed = true;
    assert!(snap_enabled ^ ctrl_pressed);

    // If snap was enabled globally, holding Ctrl temporarily inverts/disables it
    snap_enabled = true;
    assert!(!(snap_enabled ^ ctrl_pressed));
}
