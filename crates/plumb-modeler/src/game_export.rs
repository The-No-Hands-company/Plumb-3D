//! One-click Game-Ready Prop Export pipeline for `plumb-modeler`.
//!
//! Runs the complete asset-prep loop on the active mesh node:
//! 1. Bake `local_transform.scale` into vertex positions and reset scale to `(1, 1, 1)`.
//! 2. Evaluate & collapse enabled modifiers into the exported mesh.
//! 3. Auto Smart UV Project when UVs are uninitialized/uniform.
//! 4. Ground `Y = 0` so the prop sits flush on game terrain (e.g. PlumbWorld).
//! 5. Save binary glTF 2.0 (`.glb`) with multi-material slots and embedded PNG textures
//!    (converting `.exr`, `.hdr`, `.jpg`, `.webp`, `.tga`, `.bmp` automatically).

use app::state::AppState;
use core_math::Vec3;
use geo_kernel::io::glb_scene::GlbMaterialSpec;
use graph_engine::NodeData;
use std::io::Cursor;

fn load_texture_as_png(path: &str) -> Option<Vec<u8>> {
    let img = image::open(path).ok()?;
    let rgba = img.to_rgba8();
    let mut buf = Vec::new();
    let mut cursor = Cursor::new(&mut buf);
    rgba.write_to(&mut cursor, image::ImageFormat::Png).ok()?;
    Some(buf)
}

/// Prepares a standalone game-ready copy of the selected mesh node and writes it to a `.glb` file.
pub fn export_selected_game_ready_glb(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Game-Ready Export: Select a mesh object first.");
        return;
    };

    let (obj_name, scale, mut mesh, mat_data) = {
        let Some(node) = state.scene.nodes.get_mut(sel_id) else {
            return;
        };
        let scale = node.local_transform.scale;
        let obj_name = node.name.clone();
        let NodeData::Mesh {
            base_mesh,
            modifier_stack,
            materials,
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
        let mat_data = materials.clone();
        (obj_name, scale, mesh, mat_data)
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

    // 5. Encode PBR materials + embedded PNG textures and export full GLB
    let encoded_textures: Vec<(Option<Vec<u8>>, Option<Vec<u8>>)> = mat_data
        .iter()
        .map(|m| {
            let albedo = m.albedo_texture_path.as_deref().and_then(load_texture_as_png);
            let normal = m.normal_texture_path.as_deref().and_then(load_texture_as_png);
            (albedo, normal)
        })
        .collect();
    let specs: Vec<GlbMaterialSpec<'_>> = mat_data
        .iter()
        .zip(encoded_textures.iter())
        .map(|(m, (albedo_png, normal_png))| GlbMaterialSpec {
            name: m.name.as_str(),
            base_color_factor: m.base_color,
            metallic_factor: m.metallic,
            roughness_factor: m.roughness,
            base_color_png: albedo_png.as_deref(),
            normal_png: normal_png.as_deref(),
        })
        .collect();

    let mat_count = specs.len();
    let tex_count: usize = encoded_textures
        .iter()
        .map(|(a, n)| usize::from(a.is_some()) + usize::from(n.is_some()))
        .sum();
    let glb_bytes = if specs.is_empty() {
        mesh.to_glb(&obj_name)
    } else {
        mesh.to_glb_full(&obj_name, &specs, &[], &[])
    };
    if let Err(err) = std::fs::write(&path, glb_bytes) {
        state.set_status_message(format!("Game-Ready Export failed: {err}"));
    } else {
        state.set_status_message(format!(
            "Exported game-ready GLB ({mat_count} mat, {tex_count} embedded tex · Scale baked · UV · Y=0): {}",
            path.display()
        ));
    }
}
