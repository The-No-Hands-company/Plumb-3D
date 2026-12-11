use geo_kernel::Mesh;
use graph_engine::NodeData;
use super::super::UiActions;
use crate::state::AppState;

pub(super) fn handle_export_3d(state: &mut AppState, actions: &mut UiActions) {
    if actions.export_gltf {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("glTF 2.0 (*.gltf)", &["gltf"])
                .set_file_name(format!("{}.gltf", name))
                .save_file()
            {
                let content = mesh.to_gltf(&name);
                match std::fs::write(&path, content) {
                    Ok(()) => state.set_status_message(format!("Exported glTF to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("glTF export failed: {}", e)),
                }
            }
        }
    }

    // 5b. Handle glTF 2.0 Binary (GLB) Export with native file dialog
    if actions.export_glb {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("glTF 2.0 Binary (*.glb)", &["glb"])
                .set_file_name(format!("{}.glb", name))
                .save_file()
            {
                let mut skin_bones = Vec::new();
                let (base_color, metallic, roughness) = if let Some(node_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get_mut(node_id) {
                        if let graph_engine::NodeData::Mesh {
                            materials,
                            modifier_stack,
                            ..
                        } = &mut node.data
                        {
                            for m in modifier_stack.modifiers_mut() {
                                if let Some(skin) = m.downcast_mut::<geo_kernel::modifiers::deform::SkinModifier>() {
                                    if skin.enabled && !skin.bones.is_empty() {
                                        skin_bones = skin.bones.clone();
                                        break;
                                    }
                                }
                            }
                            if let Some(mat) = materials.first() {
                                (mat.base_color, mat.metallic, mat.roughness)
                            } else {
                                ([0.8, 0.8, 0.8, 1.0], 0.0, 0.5)
                            }
                        } else {
                            ([0.8, 0.8, 0.8, 1.0], 0.0, 0.5)
                        }
                    } else {
                        ([0.8, 0.8, 0.8, 1.0], 0.0, 0.5)
                    }
                } else {
                    ([0.8, 0.8, 0.8, 1.0], 0.0, 0.5)
                };

                let content = mesh.to_glb_with_skin(
                    &name,
                    base_color,
                    metallic,
                    roughness,
                    &skin_bones,
                );
                match std::fs::write(&path, content) {
                    Ok(()) => {
                        if skin_bones.is_empty() {
                            state.set_status_message(format!(
                                "Exported glTF 2.0 Binary (GLB) to: {}",
                                path.display()
                            ));
                        } else {
                            state.set_status_message(format!(
                                "Exported Skinned GLB ({} bones) to: {}",
                                skin_bones.len(),
                                path.display()
                            ));
                        }
                    }
                    Err(e) => state.set_status_message(format!("GLB export failed: {}", e)),
                }
            }
        }
    }

    // 6. Handle OBJ Export with native file dialog
    if actions.export_obj {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Wavefront OBJ (*.obj)", &["obj"])
                .set_file_name(format!("{}.obj", name))
                .save_file()
            {
                let content = mesh.to_obj(&name);
                match std::fs::write(&path, content) {
                    Ok(()) => state.set_status_message(format!("Exported OBJ to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("OBJ export failed: {}", e)),
                }
            }
        }
    }

    if actions.export_fbx {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Autodesk FBX ASCII (*.fbx)", &["fbx"])
                .set_file_name(format!("{}.fbx", name))
                .save_file()
            {
                match mesh.save_fbx(&path, &name) {
                    Ok(()) => state.set_status_message(format!("Exported FBX to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("FBX export failed: {}", e)),
                }
            }
        }
    }

    if actions.export_abc {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Alembic Cache (*.abc)", &["abc"])
                .set_file_name(format!("{}.abc", name))
                .save_file()
            {
                let verts: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
                let cache = geo_kernel::io::AlembicCache::new(&mesh, &name, 24.0, vec![verts]);
                match cache.save(&path) {
                    Ok(()) => state.set_status_message(format!("Exported Alembic to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("Alembic export failed: {}", e)),
                }
            }
        }
    }

    if actions.export_usda {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Universal Scene Description (*.usda)", &["usda"])
            .set_file_name("scene.usda")
            .save_file()
        {
            match graph_engine::usda::export_scene_to_usda_file(&state.scene, &path) {
                Ok(()) => state.set_status_message(format!("Exported USDA scene to: {}", path.display())),
                Err(e) => state.set_status_message(format!("USDA export failed: {}", e)),
            }
        }
    }

    // 7. Handle USDC Binary Export
    if actions.export_usdc {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("USD Crate Binary (*.usdc)", &["usdc"])
                .set_file_name(format!("{}.usdc", name))
                .save_file()
            {
                match mesh.export_usdc_file(&path, &name) {
                    Ok(()) => state.set_status_message(format!("Exported USDC binary to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("USDC export failed: {e}")),
                }
            }
        }
    }

    // 8. Handle STL Export (3D Printing) with native file dialog
    if actions.export_stl {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Stereolithography 3D Print (*.stl)", &["stl"])
                .set_file_name(format!("{}.stl", name))
                .save_file()
            {
                let bytes = mesh.to_stl_binary();
                match std::fs::write(&path, bytes) {
                    Ok(()) => state.set_status_message(format!("Exported Binary STL to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("STL export failed: {e}")),
                }
            }
        }
    }

    if actions.export_3mf {
        let mut bodies: Vec<(String, geo_kernel::Mesh, [f32; 4])> = Vec::new();
        for (id, node) in &mut state.scene.nodes {
            if !node.visible {
                continue;
            }
            if let graph_engine::NodeData::Mesh {
                base_mesh,
                modifier_stack,
                ..
            } = &mut node.data
            {
                let mut m = evaluate_mesh_for_export(base_mesh, modifier_stack);
                for (_, v) in m.vertices.iter_mut() {
                    v.position = node.world_matrix.transform_point3(v.position);
                }
                let c3 = state
                    .object_colors
                    .get(&id)
                    .copied()
                    .unwrap_or([0.8, 0.82, 0.85]);
                bodies.push((node.name.clone(), m, [c3[0], c3[1], c3[2], 1.0]));
            }
        }
        if !bodies.is_empty() {
            let default_name = bodies
                .first()
                .map(|(n, _, _)| n.as_str())
                .unwrap_or("Scene");
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("3D Manufacturing Format (*.3mf)", &["3mf"])
                .set_file_name(format!("{}.3mf", default_name))
                .save_file()
            {
                let bytes = geo_kernel::export_scene_meshes_to_3mf(&bodies);
                match std::fs::write(&path, bytes) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported Multi-Body 3MF ({} bodies) to: {}",
                        bodies.len(),
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("3MF export failed: {e}")),
                }
            }
        }
    }

    // 8. Handle PLY Export with native file dialog
    if actions.export_ply {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Stanford PLY (*.ply)", &["ply"])
                .set_file_name(format!("{}.ply", name))
                .save_file()
            {
                let bytes = mesh.to_ply_binary();
                let _ = std::fs::write(&path, bytes);
                state.set_status_message(format!("Exported Binary PLY to: {}", path.display()));
            }
        }
    }

    // 9. Handle CAD STEP Solid Export with native file dialog
    if actions.export_step {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("CAD STEP Solid (*.step, *.stp)", &["step", "stp"])
                .set_file_name(format!("{}.step", name))
                .save_file()
            {
                match mesh.export_step_file(&path) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported CAD Solid STEP to: {}",
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("STEP export failed: {:?}", e)),
                }
            }
        }
    }

    // 10. Handle CAD IGES Solid Export with native file dialog
    if actions.export_iges {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("CAD IGES Solid (*.igs, *.iges)", &["igs", "iges"])
                .set_file_name(format!("{}.igs", name))
                .save_file()
            {
                match mesh.export_iges_file(&path) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported CAD Solid IGES to: {}",
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("IGES export failed: {:?}", e)),
                }
            }
        }
    }

    if actions.export_step_assembly || actions.export_iges_assembly {
        let mut combined = geo_kernel::Mesh::new();
        let mut body_count = 0usize;
        for (_, node) in &mut state.scene.nodes {
            if !node.visible {
                continue;
            }
            if let graph_engine::NodeData::Mesh {
                base_mesh,
                modifier_stack,
                ..
            } = &mut node.data
            {
                let eval = evaluate_mesh_for_export(base_mesh, modifier_stack);
                let mut vmap = std::collections::HashMap::with_capacity(eval.vertices.len());
                for (vk, v) in &eval.vertices {
                    let wp = node.world_matrix.transform_point3(v.position);
                    vmap.insert(vk, combined.add_vertex(wp));
                }
                for fk in eval.faces.keys() {
                    let fv: Vec<_> = eval
                        .face_vertices(fk)
                        .into_iter()
                        .filter_map(|vk| vmap.get(&vk).copied())
                        .collect();
                    if fv.len() >= 3 {
                        let _ = combined.add_face(&fv);
                    }
                }
                body_count += 1;
            }
        }
        if body_count > 0 {
            combined.update_normals();
            if actions.export_step_assembly {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("CAD STEP Assembly (*.step, *.stp)", &["step", "stp"])
                    .set_file_name("assembly.step")
                    .save_file()
                {
                    match combined.export_step_file(&path) {
                        Ok(()) => state.set_status_message(format!(
                            "Exported Multi-Body STEP ({} bodies) to: {}",
                            body_count,
                            path.display()
                        )),
                        Err(e) => {
                            state.set_status_message(format!("STEP assembly export failed: {:?}", e))
                        }
                    }
                }
            } else if let Some(path) = rfd::FileDialog::new()
                .add_filter("CAD IGES Assembly (*.igs, *.iges)", &["igs", "iges"])
                .set_file_name("assembly.igs")
                .save_file()
            {
                match combined.export_iges_file(&path) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported Multi-Body IGES ({} bodies) to: {}",
                        body_count,
                        path.display()
                    )),
                    Err(e) => {
                        state.set_status_message(format!("IGES assembly export failed: {:?}", e))
                    }
                }
            }
        } else {
            state.set_status_message("No visible meshes to export in assembly.");
        }
    }

    // 9b. Handle SubD-to-NURBS STEP Export with native file dialog
    if actions.export_subd_nurbs_step {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    "SubD-to-NURBS CAD STEP Solid (*.step, *.stp)",
                    &["step", "stp"],
                )
                .set_file_name(format!("{}_nurbs.step", name))
                .save_file()
            {
                match mesh.export_subd_nurbs_step_file(&path) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported Continuous SubD-to-NURBS STEP Solid to: {}",
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("SubD NURBS STEP export failed: {:?}", e)),
                }
            }
        }
    }

    // 10. Handle Pixar OpenUSD ASCII Export with native file dialog
    if actions.export_usd {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Pixar OpenUSD (*.usda, *.usd)", &["usda", "usd"])
            .set_file_name("scene.usda")
            .save_file()
        {
            match graph_engine::export_scene_to_usda_file(&state.scene, &path) {
                Ok(()) => state.set_status_message(format!(
                    "Exported Pixar OpenUSD Scene to: {}",
                    path.display()
                )),
                Err(e) => state.set_status_message(format!("OpenUSD export failed: {}", e)),
            }
        }
    }


    if actions.export_gcode {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("3D Printer G-code (*.gcode)", &["gcode"])
                .set_file_name(format!("{}.gcode", name))
                .save_file()
            {
                let settings = geo_kernel::SlicerSettings::default();
                match mesh.export_gcode_file(&path, &settings) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported 3D Print G-code to: {}",
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("G-code export failed: {}", e)),
                }
            }
        }
    }

    // 12. Handle Autodesk FBX Export
    if actions.export_fbx {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Autodesk FBX (*.fbx)", &["fbx"])
                .set_file_name(format!("{}.fbx", name))
                .save_file()
            {
                match mesh.save_fbx(&path, &name) {
                    Ok(()) => state.set_status_message(format!("Exported FBX to: {}", path.display())),
                    Err(e) => state.set_status_message(format!("FBX export failed: {}", e)),
                }
            }
        }
    }


    if actions.export_alembic {
        if let Some((name, mesh)) = get_active_mesh(state) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Alembic Point Cache (*.abc)", &["abc"])
                .set_file_name(format!("{}.abc", name))
                .save_file()
            {
                let cache = geo_kernel::io::AlembicCache::new(
                    &mesh,
                    &name,
                    24.0,
                    vec![mesh.vertices.values().map(|v| v.position).collect()],
                );
                match cache.save(&path) {
                    Ok(()) => state.set_status_message(format!(
                        "Exported Alembic Point Cache to: {}",
                        path.display()
                    )),
                    Err(e) => state.set_status_message(format!("Alembic export failed: {}", e)),
                }
            }
        }
    }

}

pub(super) fn get_active_mesh(state: &AppState) -> Option<(String, Mesh)> {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                return Some((node.name.clone(), base_mesh.clone()));
            }
        }
    }
    state.scene.nodes.values().find_map(|node| {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            Some((node.name.clone(), base_mesh.clone()))
        } else {
            None
        }
    })
}

pub(super) fn get_active_model_name(state: &AppState) -> String {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            return node.name.clone();
        }
    }
    "PlumbModel".to_string()
}


fn evaluate_mesh_for_export(
    base_mesh: &Mesh,
    modifier_stack: &mut geo_kernel::ModifierStack,
) -> Mesh {
    if modifier_stack.modifiers().is_empty() {
        return base_mesh.clone();
    }
    let input = geo_kernel::geometry_payload::GeometryPayload::from_half_edge(base_mesh.clone());
    if let Ok(payload) = modifier_stack.evaluate_payload(&input) {
        if let Ok(he) = payload.to_half_edge_cow() {
            return (*he).clone();
        }
    }
    modifier_stack.evaluate(base_mesh).unwrap_or(base_mesh).clone()
}
