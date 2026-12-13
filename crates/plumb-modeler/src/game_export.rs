//! One-click Game-Ready Prop Export pipeline for `plumb-modeler`.
//!
//! Runs the complete asset-prep loop on the active mesh node:
//! 1. Bake `local_transform.scale` into vertex positions and reset scale to `(1, 1, 1)`.
//! 2. Evaluate & collapse enabled modifiers into the exported mesh.
//! 3. Auto Smart UV Project when UVs are uninitialized/uniform.
//! 4. Ground `Y = 0` so the prop sits flush on game terrain (e.g. PlumbWorld).
//! 5. Save binary glTF 2.0 (`.glb`) with materials.

use app::state::AppState;
use core_math::Vec3;
use graph_engine::NodeData;

/// Prepares a standalone game-ready copy of the selected mesh node and writes it to a `.glb` file.
pub fn export_selected_game_ready_glb(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Game-Ready Export: Select a mesh object first.");
        return;
    };
    let (obj_name, scale, mut mesh) = {
        let Some(node) = state.scene.nodes.get_mut(sel_id) else {
            return;
        };
        let scale = node.local_transform.scale;
        let obj_name = node.name.clone();
        let NodeData::Mesh {
            base_mesh,
            modifier_stack,
            ..
        } = &mut node.data
        else {
            state.set_status_message("Game-Ready Export: Selected object is not a mesh.");
            return;
        };
        let mesh = match modifier_stack.evaluate(base_mesh) {
            Ok(m) => m.clone(),
            Err(err) => {
                state.set_status_message(format!("Game-Ready Export modifier error: {err:?}"));
                return;
            }
        };
        (obj_name, scale, mesh)
    };

    let default_name = format!("{}_game_ready.glb", obj_name.replace(' ', "_"));
    let Some(path) = rfd::FileDialog::new()
        .add_filter("Binary glTF", &["glb"])
        .set_file_name(&default_name)
        .save_file()
    else {
        return;
    };

    // 2. Bake object scale into vertices
    if (scale - Vec3::ONE).length_squared() > 1e-6 {
        for v in mesh.vertices.values_mut() {
            v.position *= scale;
        }
    }

    // 3. Auto Smart UV Project if UVs are missing/uniform
    let has_uv_spread = mesh.vertices.values().any(|v| v.uv.length_squared() > 1e-6);
    if !has_uv_spread {
        mesh.smart_uv_project(66.0, 0.02);
    }

    // 4. Ground Y=0 (sit flush on terrain)
    let min_y = mesh
        .vertices
        .values()
        .map(|v| v.position.y)
        .fold(f32::INFINITY, f32::min);
    if min_y.is_finite() && min_y.abs() > 1e-5 {
        for v in mesh.vertices.values_mut() {
            v.position.y -= min_y;
        }
    }
    mesh.update_normals();

    // 5. Export GLB
    let glb_bytes = mesh.to_glb(&obj_name);
    if let Err(err) = std::fs::write(&path, glb_bytes) {
        state.set_status_message(format!("Game-Ready Export failed: {err}"));
    } else {
        state.set_status_message(format!(
            "Exported game-ready GLB (Scale baked · UV checked · Y=0): {}",
            path.display()
        ));
    }
}
