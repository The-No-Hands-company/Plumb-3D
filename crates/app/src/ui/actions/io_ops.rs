use core_math::Transform;
use geo_kernel::Mesh;
use graph_engine::{NodeData, SceneNode};
use std::path::Path;

use super::UiActions;
use crate::state::AppState;

pub fn handle_io_ops(state: &mut AppState, actions: &mut UiActions) {
    // 1. Save Plumb Project (.plmb)
    if actions.export_plmb {
        if let Some(ref path) = state.project_file_path.clone() {
            save_current_project_to(state, path);
        } else {
            actions.export_plmb_as = true;
        }
    }

    // 2. Save Plumb Project As (.plmb) with native OS file dialog
    if actions.export_plmb_as {
        let default_name = get_active_model_name(state);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Plumb 3D Project (*.plmb)", &["plmb"])
            .set_file_name(format!("{}.plmb", default_name))
            .save_file()
        {
            save_current_project_to(state, &path);
            state.project_file_path = Some(path);
        }
    }

    // 3. Open Plumb Project (.plmb) with native OS file dialog
    if actions.trigger_open_plmb {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Plumb 3D Project (*.plmb)", &["plmb"])
            .pick_file()
        {
            open_plmb_file(state, &path);
        }
    }

    // 4. Universal Import 3D Model Dialog
    if actions.trigger_import_dialog {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Supported 3D Models (*.plmb, *.obj, *.stl, *.ply, *.gltf, *.glb, *.fbx, *.abc, *.usda, *.step, *.stp, *.igs, *.iges, *.svg)",
                &["plmb", "obj", "stl", "ply", "gltf", "glb", "fbx", "abc", "usda", "step", "stp", "igs", "iges", "svg"],
            )
            .pick_file()
        {
            import_model_from_file(state, &path);
        }
    }

    // 5. Handle glTF 2.0 Export with native file dialog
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

    // 7. Handle STL Export (3D Printing) with native file dialog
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

    // 11. Handle Pixar OpenUSD Import with native file dialog
    if actions.import_usd {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Pixar OpenUSD (*.usda, *.usd)", &["usda", "usd"])
            .pick_file()
        {
            match graph_engine::import_scene_from_usda_file(&path, &mut state.scene) {
                Ok(nodes) => {
                    if let Some(&first) = nodes.first() {
                        state.selected_node = Some(first);
                    }
                    state.sync_gpu_meshes();
                    state.set_status_message(format!(
                        "Imported {} nodes from USDA: {}",
                        nodes.len(),
                        path.display()
                    ));
                }
                Err(err) => {
                    state.set_status_message(format!("Failed to import USDA: {}", err));
                }
            }
        }
    }

    // 11. Handle Direct 3D Print CAM Slicer G-code Export with native file dialog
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

    // 13. Handle Autodesk FBX Import
    if actions.import_fbx {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Autodesk FBX (*.fbx)", &["fbx"])
            .pick_file()
        {
            match geo_kernel::mesh::Mesh::load_fbx(&path) {
                Ok(mesh) => {
                    let node_name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("ImportedFBX");
                    insert_mesh_into_scene(state, node_name, mesh);
                    state.set_status_message(format!("Imported FBX model: {}", path.display()));
                }
                Err(err) => {
                    state.set_status_message(format!("Failed to import FBX: {}", err));
                }
            }
        }
    }

    // 14. Handle Alembic Point Cache Export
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

    // In-memory imports (for programmatic samples or drag-and-drop bytes)
    handle_direct_memory_imports(state, actions);
}

#[derive(serde::Serialize, serde::Deserialize)]
struct CadLinksSidecar {
    scene_unit: String,
    linked_sketches: Vec<(String, geo_kernel::Sketch, String, f32)>,
}

fn sidecar_path_for(path: &Path) -> std::path::PathBuf {
    let mut p = path.to_path_buf().into_os_string();
    p.push(".cad.json");
    std::path::PathBuf::from(p)
}

fn save_current_project_to(state: &mut AppState, path: &Path) {
    if let Some((name, mesh)) = get_active_mesh(state) {
        let bytes = mesh.to_plmb(&name);
        if geo_kernel::io::write_bytes_atomic(path, &bytes).is_ok() {
            let mut linked_sketches = Vec::new();
            for link in state.sketch_solid_links.values() {
                if let Some(sk_node) = state.scene.nodes.get(link.sketch_id) {
                    if let NodeData::Sketch { sketch, .. } = &sk_node.data {
                        let op_tag = match link.op {
                            crate::state::SketchFeatureOp::Revolve => "revolve",
                            _ => "extrude",
                        };
                        linked_sketches.push((
                            sk_node.name.clone(),
                            sketch.clone(),
                            op_tag.to_string(),
                            link.depth,
                        ));
                    }
                }
            }
            let sidecar = CadLinksSidecar {
                scene_unit: state.unit_suffix().to_string(),
                linked_sketches,
            };
            if let Ok(json) = serde_json::to_string_pretty(&sidecar) {
                let _ = geo_kernel::io::write_str_atomic(&sidecar_path_for(path), &json);
            }
            state.set_status_message(format!("Saved project to: {}", path.display()));
        }
    }
}

/// Loads a `.plmb` project file into the active scene and refreshes GPU meshes.
pub fn open_plmb_file(state: &mut AppState, path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    let Ok((imported_mesh, meta)) = Mesh::from_plmb(&bytes) else {
        return false;
    };
    state.scene.nodes.clear();
    state.gpu_mesh_cache.clear();
    state.sketch_solid_links.clear();
    state.modal_edit = None;
    state.numeric_transform = None;
    state.measure_tool = Default::default();
    state.section_cut = Default::default();
    state.selected_vertices.clear();
    state.selected_edges.clear();
    state.selected_faces.clear();

    let node_name = if !meta.model_name.is_empty() {
        meta.model_name
    } else {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("PlumbModel")
            .to_string()
    };

    let id = state.scene.add_node(SceneNode::new_mesh(
        node_name,
        Transform::IDENTITY,
        imported_mesh,
    ));
    state.selected_node = Some(id);
    if let Ok(json) = std::fs::read_to_string(sidecar_path_for(path)) {
        if let Ok(sidecar) = serde_json::from_str::<CadLinksSidecar>(&json) {
            state.scene_unit = match sidecar.scene_unit.as_str() {
                "mm" => geo_kernel::UnitType::Mm,
                "cm" => geo_kernel::UnitType::Cm,
                "in" => geo_kernel::UnitType::In,
                _ => geo_kernel::UnitType::M,
            };
            for (sk_name, sk, op_tag, depth) in sidecar.linked_sketches {
                let sk_id = state.scene.add_node(SceneNode::new_sketch(
                    sk_name,
                    Transform::IDENTITY,
                    sk,
                ));
                let op = if op_tag == "revolve" {
                    crate::state::SketchFeatureOp::Revolve
                } else {
                    crate::state::SketchFeatureOp::Extrude
                };
                state.sketch_solid_links.insert(
                    id,
                    crate::state::SketchSolidLink {
                        sketch_id: sk_id,
                        depth,
                        op,
                    },
                );
            }
        }
    }
    state.project_file_path = Some(path.to_path_buf());
    state.welcome_hub.show_dialog = false;
    state.sync_gpu_meshes();
    state.set_status_message(format!("Opened project: {}", path.display()));
    true
}

/// Saves the active project (or handoff `.plmb` snapshot) and launches a sibling Plumb Studio app.
pub fn handoff_to_app(state: &mut AppState, target_bin: &str) {
    let handoff_path = if let Some(ref existing) = state.project_file_path {
        existing.clone()
    } else {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());
        let dir = std::path::PathBuf::from(home).join(".plumb3d").join("handoff");
        let _ = std::fs::create_dir_all(&dir);
        dir.join("active_session.plmb")
    };

    save_current_project_to(state, &handoff_path);
    state.project_file_path = Some(handoff_path.clone());

    let sibling_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(target_bin)))
        .filter(|p| p.exists());

    let program = sibling_exe
        .as_deref()
        .unwrap_or_else(|| Path::new(target_bin));

    match std::process::Command::new(program)
        .arg("--open")
        .arg(&handoff_path)
        .spawn()
    {
        Ok(_) => state.set_status_message(format!("Sent active model to {}!", target_bin)),
        Err(e) => state.set_status_message(format!(
            "Saved {}, but could not launch {}: {}",
            handoff_path.display(),
            target_bin,
            e
        )),
    }
}

fn get_active_mesh(state: &AppState) -> Option<(String, Mesh)> {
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

fn get_active_model_name(state: &AppState) -> String {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            return node.name.clone();
        }
    }
    "PlumbModel".to_string()
}

pub fn import_model_from_file(state: &mut AppState, path: &Path) {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let file_stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("ImportedMesh");

    match ext.as_str() {
        "plmb" => {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok((mesh, meta)) = Mesh::from_plmb(&bytes) {
                    insert_mesh_into_scene(state, &meta.model_name, mesh);
                    state.set_status_message(format!("Loaded .plmb: {}", path.display()));
                }
            }
        }
        "svg" => {
            if let Ok(src) = std::fs::read_to_string(path) {
                let splines = geo_kernel::io::import_svg_paths(&src, 0.01);
                let count = splines.len();
                for (idx, sp) in splines.into_iter().enumerate() {
                    let cname = if count == 1 {
                        file_stem.to_string()
                    } else {
                        format!("{}_{}", file_stem, idx + 1)
                    };
                    let curve_node = graph_engine::SceneNode::new_curve(
                        &cname,
                        core_math::Transform::IDENTITY,
                        sp,
                    );
                    let id = state.scene.add_node(curve_node);
                    state.selected_node = Some(id);
                }
                state.sync_gpu_meshes();
                state.set_status_message(format!("Imported {} SVG curve(s): {}", count, path.display()));
            }
        }
        "obj" => match std::fs::read(path) {
            Ok(bytes) => {
                let src = String::from_utf8_lossy(&bytes);
                match Mesh::from_obj(&src) {
                    Ok(mesh) => {
                        let v_count = mesh.vertices.len();
                        let f_count = mesh.faces.len();
                        insert_mesh_into_scene(state, file_stem, mesh);
                        state.set_status_message(format!(
                            "Imported OBJ: {} ({} verts, {} faces)",
                            path.display(),
                            v_count,
                            f_count
                        ));
                    }
                    Err(err) => {
                        state.set_status_message(format!(
                            "OBJ import failed ({}): {}",
                            path.display(),
                            err
                        ));
                    }
                }
            }
            Err(err) => {
                state.set_status_message(format!("Failed to read OBJ ({}): {}", path.display(), err));
            }
        },
        "stl" => {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(mesh) = Mesh::from_stl(&bytes) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported STL: {}", path.display()));
                }
            }
        }
        "ply" => {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(mesh) = Mesh::from_ply(&bytes) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported PLY: {}", path.display()));
                }
            }
        }
        "gltf" => {
            if let Ok(src) = std::fs::read_to_string(path) {
                if let Ok(mesh) = Mesh::from_gltf(&src) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported glTF: {}", path.display()));
                }
            }
        }
        "glb" => {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(mesh) = Mesh::from_glb(&bytes) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported GLB: {}", path.display()));
                }
            }
        }
        "fbx" => {
            match Mesh::load_fbx(path) {
                Ok(mesh) => {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported FBX: {}", path.display()));
                }
                Err(e) => state.set_status_message(format!("FBX import failed: {}", e)),
            }
        }
        "abc" => {
            match geo_kernel::io::AlembicCache::load(path)
                .and_then(|c| c.to_mesh_at_frame(0.0))
            {
                Ok(mesh) => {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state.set_status_message(format!("Imported Alembic: {}", path.display()));
                }
                Err(e) => state.set_status_message(format!("Alembic import failed: {}", e)),
            }
        }
        "usda" => {
            match graph_engine::usda::import_scene_from_usda_file(path, &mut state.scene) {
                Ok(ids) => {
                    if let Some(&first_id) = ids.first() {
                        state.selected_node = Some(first_id);
                    }
                    state.sync_gpu_meshes();
                    state.set_status_message(format!(
                        "Imported {} USD node(s): {}",
                        ids.len(),
                        path.display()
                    ));
                }
                Err(e) => state.set_status_message(format!("USDA import failed: {}", e)),
            }
        }
        "step" | "stp" => {
            if let Ok(src) = std::fs::read_to_string(path) {
                if let Ok(mesh) = Mesh::from_step_str(&src) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state
                        .set_status_message(format!("Imported STEP CAD Solid: {}", path.display()));
                }
            }
        }
        "igs" | "iges" => {
            if let Ok(src) = std::fs::read_to_string(path) {
                if let Ok(mesh) = Mesh::from_iges_str(&src) {
                    insert_mesh_into_scene(state, file_stem, mesh);
                    state
                        .set_status_message(format!("Imported IGES CAD Solid: {}", path.display()));
                }
            }
        }
        _ => {
            state.set_status_message(format!("Unsupported file format: .{}", ext));
        }
    }
}

fn insert_mesh_into_scene(state: &mut AppState, name: &str, mesh: Mesh) {
    state.selected_vertices.clear();
    state.selected_edges.clear();
    state.selected_faces.clear();
    let id = state
        .scene
        .add_node(SceneNode::new_mesh(name, Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
}

fn handle_direct_memory_imports(state: &mut AppState, actions: &mut UiActions) {
    if let Some(obj_src) = actions.import_obj_text.take() {
        if let Ok(mesh) = Mesh::from_obj(&obj_src) {
            insert_mesh_into_scene(state, "ImportedOBJ", mesh);
        }
    }
    if let Some(gltf_json) = actions.import_gltf_text.take() {
        if let Ok(mesh) = Mesh::from_gltf(&gltf_json) {
            insert_mesh_into_scene(state, "ImportedGLTF", mesh);
        }
    }
    if let Some(stl_data) = actions.import_stl_bytes.take() {
        if let Ok(mesh) = Mesh::from_stl(&stl_data) {
            insert_mesh_into_scene(state, "ImportedSTL", mesh);
        }
    }
    if let Some(ply_data) = actions.import_ply_bytes.take() {
        if let Ok(mesh) = Mesh::from_ply(&ply_data) {
            insert_mesh_into_scene(state, "ImportedPLY", mesh);
        }
    }
    if let Some(plmb_data) = actions.import_plmb_bytes.take() {
        if let Ok((mesh, meta)) = Mesh::from_plmb(&plmb_data) {
            insert_mesh_into_scene(state, &meta.model_name, mesh);
        }
    }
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
