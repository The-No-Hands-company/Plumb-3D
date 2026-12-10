use core_math::Transform;
use geo_kernel::Mesh;
use graph_engine::SceneNode;
use std::path::Path;
use super::super::UiActions;
use crate::state::AppState;

pub(super) fn handle_import_3d(state: &mut AppState, actions: &mut UiActions) {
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


    handle_direct_memory_imports(state, actions);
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

