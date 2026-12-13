use core_math::Transform;
use geo_kernel::Mesh;
use graph_engine::{NodeData, SceneNode};
use std::path::Path;
use super::super::UiActions;
use super::export_eval::{get_active_mesh, get_active_model_name};
use super::import_3d::import_model_from_file;
use crate::state::AppState;

pub(super) fn handle_project_io(state: &mut AppState, actions: &mut UiActions) {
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

