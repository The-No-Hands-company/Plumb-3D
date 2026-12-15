//! Flow-aligned QuadriFlow auto-retopology + 1-click Sculpt-to-Painter `.plmb` bridge.

use std::path::PathBuf;

use app::commands::SculptStrokeCommand;
use app::state::AppState;
use geo_kernel::QuadriflowSettings;
use graph_engine::NodeData;

/// Runs 4-RoSy curvature-aligned QuadriFlow retopology + Smart UV projection on the active sculpt.
pub fn run_quadflow_auto_retopo(state: &mut AppState, target_quads: usize) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("QuadFlow: Select a mesh first");
        return;
    };
    let mut cmd_opt: Option<Box<dyn graph_engine::Command>> = None;
    let mut summary = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            let old_mesh = base_mesh.clone();
            let settings = QuadriflowSettings {
                target_quads: target_quads.clamp(128, 32_000),
                ..Default::default()
            };
            match base_mesh.retopologize_quadriflow(&settings) {
                Ok(mut retopo) => {
                    retopo.update_normals();
                    retopo.smart_uv_project(45.0, 0.02);
                    summary = format!(
                        "QuadFlow Retopo: {} faces, {} verts (UVs projected)",
                        retopo.faces.len(),
                        retopo.vertices.len()
                    );
                    *base_mesh = retopo.clone();
                    cmd_opt = Some(Box::new(SculptStrokeCommand {
                        node_id: sel_id,
                        brush_name: "QuadFlow Auto-Retopo".to_string(),
                        old_mesh,
                        new_mesh: retopo,
                    }));
                }
                Err(err) => {
                    summary = format!("QuadFlow failed: {err:?}");
                }
            }
        }
    }
    if let Some(cmd) = cmd_opt {
        state.execute_command(cmd);
    }
    state.sculpt_bvh_cache.remove(&sel_id);
    state.sync_gpu_meshes();
    if !summary.is_empty() {
        state.set_status_message(summary);
    }
}

/// Packages the active sculpt (optionally auto-retopologized + UV'd) into a `.plmb` handoff
/// and launches `plumb-painter` directly on it.
pub fn send_sculpt_to_painter(state: &mut AppState, retopo_quads: Option<usize>) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Send to Painter: Select a sculpt mesh first");
        return;
    };
    let Some((name, mut mesh)) = state.scene.nodes.get(sel_id).and_then(|n| {
        if let NodeData::Mesh { base_mesh, .. } = &n.data {
            Some((n.name.clone(), base_mesh.clone()))
        } else {
            None
        }
    }) else {
        return;
    };

    let high_mesh = mesh.clone();
    let mut baked_normal_note = String::new();
    if let Some(q) = retopo_quads {
        let settings = QuadriflowSettings {
            target_quads: q.clamp(128, 32_000),
            ..Default::default()
        };
        if let Ok(retopo) = mesh.retopologize_quadriflow(&settings) {
            mesh = retopo;
        }
    }
    mesh.update_normals();
    mesh.smart_uv_project(45.0, 0.02);

    if retopo_quads.is_some() {
        let norm_rgba = mesh.bake_normal_map_high_to_low(&high_mesh, 1024, 1024, 0.25, 8);
        if let Some(img) = image::RgbaImage::from_raw(1024, 1024, norm_rgba) {
            let norm_path = prepare_handoff_path(&name).with_extension("normal.png");
            if img.save(&norm_path).is_ok() {
                baked_normal_note = format!(" + baked normal {}", norm_path.display());
            }
        }
    }

    let handoff_path = prepare_handoff_path(&name);
    let bytes = mesh.to_plmb(&name);
    if let Err(err) = geo_kernel::io::write_bytes_atomic(&handoff_path, &bytes) {
        state.set_status_message(format!("Handoff write failed: {err:?}"));
        return;
    }

    match spawn_plumb_painter(&handoff_path) {
        Ok(()) => state.set_status_message(format!(
            "Sent {} ({} faces){} -> Plumb Painter",
            name,
            mesh.faces.len(),
            baked_normal_note,
        )),
        Err(err) => state.set_status_message(format!(
            "Saved {}{} ({err})",
            handoff_path.display(),
            baked_normal_note,
        )),
    }
}

fn prepare_handoff_path(name: &str) -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("plumb3d").join("handoff");
    let _ = std::fs::create_dir_all(&dir);
    let safe: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    dir.join(format!("{safe}_to_painter.plmb"))
}

fn spawn_plumb_painter(handoff_path: &PathBuf) -> Result<(), String> {
    let home_bin = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".local/share/plumb3d/plumb-painter"));
    let sibling_bin = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("plumb-painter")));
    let bin = home_bin
        .filter(|p| p.is_file())
        .or_else(|| sibling_bin.filter(|p| p.is_file()))
        .unwrap_or_else(|| PathBuf::from("plumb-painter"));
    std::process::Command::new(bin)
        .arg(handoff_path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not launch plumb-painter: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quadflow_retopo_and_uv_handoff_bytes_should_succeed() {
        let mut cube = geo_kernel::primitives::create_cube(1.2);
        cube.smart_uv_project(45.0, 0.02);
        let bytes = cube.to_plmb("SculptProp");
        assert!(!bytes.is_empty());
        let retopo = cube.retopologize_quadriflow(&QuadriflowSettings {
            target_quads: 24,
            ..Default::default()
        });
        assert!(retopo.is_ok());
    }
}
