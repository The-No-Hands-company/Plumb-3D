use core_math::{Mat4, Quat, Vec3};
use render_viewport::{CameraProjection, ReferenceImageDrawItem};
use std::sync::Arc;

use crate::state::AppState;
use crate::types::ReferenceImagePreset;

/// Loads a reference image from disk into `state.reference_image_textures` and returns its
/// `(width, height)` in pixels.
pub fn load_reference_image_file(
    state: &mut AppState,
    path_str: &str,
) -> Result<(u32, u32), String> {
    let img = image::open(path_str).map_err(|e| format!("Failed to open image: {}", e))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let bind_group = Arc::new(
        state
            .renderer
            .create_reference_texture_bind_group(w, h, rgba.as_raw()),
    );
    state
        .reference_image_textures
        .insert(path_str.to_string(), bind_group);
    Ok((w, h))
}

/// Adds a new viewport reference image plane with automatic aspect ratio and preset orientation.
pub fn add_reference_image_from_path(
    state: &mut AppState,
    path_str: String,
    preset: ReferenceImagePreset,
) -> Result<u64, String> {
    let (w, h) = load_reference_image_file(state, &path_str)?;
    let aspect = if h > 0 { w as f32 / h as f32 } else { 1.0 };
    let height_m = 2.0_f32;
    let width_m = (height_m * aspect).clamp(0.1, 20.0);

    let name = std::path::Path::new(&path_str)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Reference")
        .to_string();

    let id = state.next_reference_image_id;
    state.next_reference_image_id += 1;

    let pos = match preset {
        ReferenceImagePreset::Front => [0.0, height_m * 0.5, -1.5],
        ReferenceImagePreset::Back => [0.0, height_m * 0.5, 1.5],
        ReferenceImagePreset::Right => [-1.5, height_m * 0.5, 0.0],
        ReferenceImagePreset::Left => [1.5, height_m * 0.5, 0.0],
        ReferenceImagePreset::Top => [0.0, -0.05, 0.0],
        ReferenceImagePreset::Bottom => [0.0, 2.0, 0.0],
        ReferenceImagePreset::Custom => [0.0, height_m * 0.5, 0.0],
    };

    state.reference_images.push(crate::types::ReferenceImagePlane {
        id,
        name,
        path: path_str,
        preset,
        position: pos,
        rotation_deg: preset.default_rotation_deg(),
        size: [width_m, height_m],
        opacity: 0.55,
        ortho_only: false,
        show_in_front: false,
        visible: true,
    });
    state.selected_reference_image = Some(id);
    Ok(id)
}

/// Renders all visible viewport reference image planes (non-selectable, excluded from F12 renders).
pub(super) fn render_reference_planes_pass(state: &mut AppState, view: &wgpu::TextureView) {
    if state.reference_images.is_empty() {
        return;
    }

    let is_ortho = state.camera.projection == CameraProjection::Orthographic;
    let missing_paths: Vec<String> = state
        .reference_images
        .iter()
        .filter(|r| r.visible && !state.reference_image_textures.contains_key(&r.path))
        .map(|r| r.path.clone())
        .collect();

    for path in missing_paths {
        let _ = load_reference_image_file(state, &path);
    }

    let mut draw_items = Vec::with_capacity(state.reference_images.len());
    for img in &state.reference_images {
        if !img.visible || (img.ortho_only && !is_ortho) {
            continue;
        }
        let Some(bg) = state.reference_image_textures.get(&img.path) else {
            continue;
        };
        let rot = Quat::from_euler(
            core_math::EulerRot::YXZ,
            img.rotation_deg[1].to_radians(),
            img.rotation_deg[0].to_radians(),
            img.rotation_deg[2].to_radians(),
        );
        let scale = Vec3::new(img.size[0].max(0.01), img.size[1].max(0.01), 1.0);
        let model = Mat4::from_scale_rotation_translation(
            scale,
            rot,
            Vec3::from_array(img.position),
        );
        draw_items.push(ReferenceImageDrawItem {
            model_matrix: model.to_cols_array_2d(),
            opacity: img.opacity,
            show_in_front: img.show_in_front,
            texture_bind_group: bg.as_ref(),
        });
    }

    if !draw_items.is_empty() {
        state
            .renderer
            .render_reference_images(view, &state.depth_view, &draw_items);
    }
}
