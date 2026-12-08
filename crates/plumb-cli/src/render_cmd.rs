use core_math::{Transform, Vec3};
use geo_kernel::Mesh;
use graph_engine::{SceneGraph, SceneNode};
use render_pathtracer::{PathtracerCamera, PathTracerScene, RenderBuffer};
use std::path::Path;

/// Renders a multi-view turntable contact sheet PNG of `mesh` using the CPU path tracer.
pub fn render_contact_sheet(
    mesh: &Mesh,
    out_path: &Path,
    views: usize,
    tile_size: u32,
    samples: u32,
) -> Result<(), String> {
    if mesh.vertices.is_empty() || mesh.faces.is_empty() {
        return Err("Cannot render an empty mesh".to_string());
    }

    let mut min_p = Vec3::splat(f32::INFINITY);
    let mut max_p = Vec3::splat(f32::NEG_INFINITY);
    for v in mesh.vertices.values() {
        min_p = min_p.min(v.position);
        max_p = max_p.max(v.position);
    }
    let center = (min_p + max_p) * 0.5;
    let extent = (max_p - min_p).length().max(0.1);
    let dist = extent * 1.45;

    let mut scene_graph = SceneGraph::new();
    let mut node = SceneNode::new_mesh("Asset", Transform::default(), mesh.clone());
    node.local_transform.translation = Vec3::new(0.0, -min_p.y, 0.0);
    scene_graph.add_node(node);
    scene_graph.update_transforms();

    let pt_scene = PathTracerScene::from_scene_graph_with_floor(&scene_graph, true);
    let shifted_center = center + Vec3::new(0.0, -min_p.y, 0.0);

    let views = views.clamp(1, 16);
    let cols = if views <= 1 {
        1
    } else if views <= 4 {
        2
    } else {
        4
    };
    let rows = views.div_ceil(cols);
    let sheet_w = tile_size * cols as u32;
    let sheet_h = tile_size * rows as u32;
    let mut sheet = image::RgbaImage::new(sheet_w, sheet_h);

    for v_idx in 0..views {
        let angle = (v_idx as f32 / views as f32) * std::f32::consts::TAU + 0.35;
        let elev = 0.35_f32;
        let cam_pos = shifted_center
            + Vec3::new(
                dist * angle.cos() * elev.cos(),
                dist * elev.sin(),
                dist * angle.sin() * elev.cos(),
            );
        let camera = PathtracerCamera::new(
            cam_pos,
            shifted_center,
            Vec3::Y,
            40.0_f32.to_radians(),
            1.0,
        );
        let mut buf = RenderBuffer::new(tile_size, tile_size);
        for _ in 0..samples.clamp(1, 128) {
            buf.render_sample_pass(&pt_scene, &camera, 4, None);
        }
        let rgba = buf.to_rgba8_filmic();
        let tile = image::RgbaImage::from_raw(tile_size, tile_size, rgba)
            .ok_or("Failed to construct tile image buffer")?;
        let col = (v_idx % cols) as u32;
        let row = (v_idx / cols) as u32;
        image::imageops::overlay(
            &mut sheet,
            &tile,
            (col * tile_size) as i64,
            (row * tile_size) as i64,
        );
    }

    sheet
        .save(out_path)
        .map_err(|e| format!("Failed to save contact sheet {}: {e}", out_path.display()))
}
