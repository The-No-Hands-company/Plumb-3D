//! Dedicated UI panels for Plumb Painter using shared `ThemeTokens`.

mod asset_shelf;
mod brush_cursor_3d;
mod brush_panel;
mod cage_preview;
mod curve_overlay;
mod export_panel;
mod layer_panel;
mod mask_editor;
mod node_brush_ui;
mod node_graph_window;
mod shelf_tabs;
mod stencil_overlay;
mod top_bar;
mod user_shelf_items;
mod uv_canvas;

use app::state::AppState;
use app::types::InteractionMode;
use core_math::Transform;
use geo_kernel::primitives::create_cube;
use graph_engine::{NodeData, SceneNode};

use crate::painter_state::{
    bake_active_mesh_maps, pull_viewport_paint_into_active_layer,
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, sync_gpu_resident_pbr_to_viewport,
    with_session, PainterSession,
};
use crate::stroke_3d::{apply_unified_3d_dab, Dab3dParams};

/// Draws the full Plumb Painter studio frame inside the shared `app` shell.
pub fn draw_painter_frame(state: &mut AppState) {
    let active_channel = state.texture_paint_brush.channel;
    let ctx = state.egui_ctx.clone();
    let pointer_down = ctx.input(|i| i.pointer.primary_down());
    let pointer_pressed = ctx.input(|i| i.pointer.primary_pressed());
    let pointer_released = ctx.input(|i| i.pointer.primary_released());
    let over_ui = ctx.is_pointer_over_area();

    if state.interaction_mode == InteractionMode::TexturePaint && pointer_down && !over_ui {
        if let (Some(sel_id), Some((world_hit, _))) = (state.selected_node, state.last_sculpt_hit) {
            let mesh_and_hit = state.scene.nodes.get(sel_id).and_then(|node| {
                let NodeData::Mesh { base_mesh, .. } = &node.data else {
                    return None;
                };
                let local_hit = node.world_matrix.inverse().transform_point3(world_hit);
                Some((base_mesh.clone(), local_hit))
            });
            if let Some((mesh, local_hit)) = mesh_and_hit {
                let is_curve_or_pick = with_session(|s| {
                    if s.extra_shelf.picking_material_id && pointer_pressed {
                        if let Some(uv) = crate::stroke_3d::find_closest_uv_on_mesh(&mesh, local_hit) {
                            if let Some(ref maps) = s.baked_maps {
                                let px = ((uv.x.rem_euclid(1.0)) * (maps.material_id.width.saturating_sub(1)) as f32).round() as usize;
                                let py = ((uv.y.rem_euclid(1.0)) * (maps.material_id.height.saturating_sub(1)) as f32).round() as usize;
                                let rgb = maps.material_id.get_pixel(px, py);
                                let mask = crate::smart_masks::generate_id_color_mask(
                                    &maps.material_id,
                                    [rgb[0], rgb[1], rgb[2]],
                                    s.extra_shelf.id_pick_tolerance,
                                );
                                s.history.record(&s.stack);
                                if let Some(layer) = s.stack.active_layer_mut() {
                                    layer.mask = Some(mask);
                                    layer.mask_enabled = true;
                                    s.stack.mark_dirty();
                                }
                                s.extra_shelf.picking_material_id = false;
                                s.last_live_pbr_revision = 0;
                                sync_full_pbr_to_viewport(state, s);
                            }
                        }
                        return true;
                    }
                    if s.curve_mode && pointer_pressed {
                        s.curve_points.push(local_hit);
                    }
                    s.curve_mode
                });
                if is_curve_or_pick {
                    // Curve mode collects anchor points on click; skip freehand dab
                } else {
                let pressure = if state.stylus_pressure_active {
                    state.stylus_pressure.clamp(0.05, 1.0)
                } else {
                    1.0
                };
                let col = state.texture_paint_brush.color;
                let color_rgba = [
                    (col[0].clamp(0.0, 1.0) * 255.0) as u8,
                    (col[1].clamp(0.0, 1.0) * 255.0) as u8,
                    (col[2].clamp(0.0, 1.0) * 255.0) as u8,
                    (col[3].clamp(0.0, 1.0) * 255.0) as u8,
                ];
                let radius_uv =
                    (state.texture_paint_brush.radius * 0.12 * (0.35 + 0.65 * pressure))
                        .clamp(0.005, 0.25);
                let strength = (state.texture_paint_brush.strength * pressure).clamp(0.01, 1.0);
                let blend_mode = state.texture_paint_brush.blend_mode;
                let symmetry = [
                    state.texture_paint_brush.symmetry_x,
                    state.texture_paint_brush.symmetry_y,
                    state.texture_paint_brush.symmetry_z,
                ];
                with_session(|session| {
                    let params = Dab3dParams {
                        local_hit,
                        radius_uv,
                        strength,
                        color_rgba,
                        blend_mode,
                        channel: active_channel,
                        editing_mask: session.editing_mask,
                        symmetry,
                        weathering: session.active_weathering,
                        stamp: session.active_stamp,
                        custom_alpha: session.custom_alpha.clone(),
                        material_brush: session.active_material_brush,
                        submesh_filter: session.extra_shelf.active_submesh_slot.map(|s| s as u32),
                    };
                    if apply_unified_3d_dab(&mesh, session, &params) {
                        let canvas = session.gpu_canvas.get_or_insert_with(|| {
                            render_viewport::GpuBrushCanvas::new(
                                &state.renderer.device,
                                session.stack.width as u32,
                                session.stack.height as u32,
                            )
                        });
                        if let Some(uv) = crate::stroke_3d::find_closest_uv_on_mesh(&mesh, local_hit)
                        {
                            let uv_arr = [uv.x.rem_euclid(1.0), uv.y.rem_euclid(1.0)];
                            canvas.stamp_dab(
                                &state.renderer.device,
                                &state.renderer.queue,
                                uv_arr,
                                radius_uv,
                                strength,
                                col,
                            );
                            let pbr_gpu = session.pbr_gpu.get_or_insert_with(|| {
                                let pipe = render_viewport::GpuPbrComputePipeline::new(
                                    &state.renderer.device,
                                    session.stack.width as u32,
                                    session.stack.height as u32,
                                );
                                let maps = session.stack.composite_all();
                                let orm = crate::export::pack_orm_texture(
                                    session.baked_maps.as_ref().map(|b| &b.ao),
                                    &maps.roughness,
                                    &maps.metallic,
                                );
                                pipe.seed_from_rgba(
                                    &state.renderer.device,
                                    &state.renderer.queue,
                                    maps.albedo.as_rgba8_slice(),
                                    maps.height.as_rgba8_slice(),
                                    orm.as_rgba8_slice(),
                                    session.normal_strength,
                                );
                                pipe
                            });
                            pbr_gpu.stamp_pbr_dab(
                                &state.renderer.device,
                                &state.renderer.queue,
                                uv_arr,
                                radius_uv,
                                strength,
                                col,
                                0.65,
                                session.normal_strength,
                            );
                            if session.use_world_projection {
                                let w = session.stack.width;
                                let h = session.stack.height;
                                let submesh_f = session.extra_shelf.active_submesh_slot.map(|s| s as u32);
                                let wb = session.world_brush_gpu.get_or_insert_with(|| {
                                    let cache = session.world_cache.get_or_insert_with(|| {
                                        crate::world_brush::WorldPositionCache::build_filtered(
                                            &mesh,
                                            w,
                                            h,
                                            submesh_f,
                                        )
                                    });
                                    let pos_buf: Vec<[f32; 4]> = cache
                                        .positions
                                        .iter()
                                        .map(|op| op.map_or([0.0; 4], |p| [p.x, p.y, p.z, 1.0]))
                                        .collect();
                                    render_viewport::GpuWorldBrushPass::new(
                                        &state.renderer.device,
                                        w as u32,
                                        h as u32,
                                        &pos_buf,
                                    )
                                });
                                let alpha_slice = session
                                    .custom_alpha
                                    .as_ref()
                                    .filter(|a| a.width == 64 && a.height == 64)
                                    .map(|a| a.data.as_slice());
                                let (rough_f, metal_f) = session
                                    .active_catalog_id
                                    .and_then(|id| session.catalog.get(id))
                                    .map_or((0.5, 0.0), |m| {
                                        (m.roughness as f32 / 255.0, m.metallic as f32 / 255.0)
                                    });
                                wb.stamp_pbr(
                                    &state.renderer.device,
                                    &state.renderer.queue,
                                    &pbr_gpu.albedo_view,
                                    &pbr_gpu.height_view,
                                    &pbr_gpu.orm_view,
                                    [local_hit.x, local_hit.y, local_hit.z],
                                    (state.texture_paint_brush.radius * 0.015).clamp(0.02, 1.5),
                                    strength,
                                    col,
                                    symmetry,
                                    rough_f,
                                    metal_f,
                                    0.65,
                                    session.multi_channel_brush,
                                    alpha_slice,
                                );
                            }
                        }
                        if session.gpu_resident_mode {
                            sync_gpu_resident_pbr_to_viewport(state, session);
                        } else {
                            sync_full_pbr_to_viewport(state, session);
                        }
                    }
                });
                }
            }
        }
    } else if pointer_released {
        with_session(|session| {
            session.stabilizer.reset();
            session.stabilizer_3d = None;
        });
    }

    with_session(|session| {
        pull_viewport_paint_into_active_layer(state, session);
        refresh_preview_texture(&ctx, session, active_channel);
    });

    top_bar::draw_top_bar(state);
    asset_shelf::draw_asset_shelf(state);
    brush_panel::draw_brush_panel(state);
    layer_panel::draw_layer_and_export_panel(state);
    uv_canvas::draw_uv_canvas_window(state);
    mask_editor::draw_mask_stack_window(state);
    node_graph_window::draw_node_graph_window(state);
    cage_preview::draw_cage_preview_overlay(state);
    curve_overlay::draw_curve_preview_overlay(state);
    stencil_overlay::draw_stencil_overlay(state);
    brush_cursor_3d::draw_surface_brush_cursor_and_dnd(state);
}

/// Initializes a UV-unwrapped starter prop box and bakes mesh maps immediately on launch.
pub fn reset_painter_canvas(state: &mut AppState) {
    let mut mesh = create_cube(1.4);
    mesh.generate_box_uv();
    let node_id =
        state
            .scene
            .add_node(SceneNode::new_mesh("PaintedCrate", Transform::IDENTITY, mesh));
    state.selected_node = Some(node_id);
    state.selected_nodes.clear();
    state.selected_nodes.insert(node_id);
    state.interaction_mode = InteractionMode::TexturePaint;
    let active_channel = state.texture_paint_brush.channel;
    with_session(|session| {
        session.export_stem = "painted_crate".to_string();
        sync_active_channel_to_viewport(state, session, active_channel);
        sync_full_pbr_to_viewport(state, session);
    });
    bake_active_mesh_maps(state);
    state.scene.mark_dirty(node_id);
    state.set_status_message(
        "Plumb Painter ready — drag on the crate to paint live PBR textures",
    );
}

fn refresh_preview_texture(
    ctx: &egui::Context,
    session: &mut PainterSession,
    channel: geo_kernel::PaintChannel,
) {
    if session.preview_revision == session.stack.revision && session.preview_texture.is_some() {
        return;
    }
    let tex = if session.editing_mask {
        session
            .stack
            .active_layer_mut()
            .and_then(|l| l.mask.clone())
            .unwrap_or_else(|| {
                geo_kernel::PaintTexture::new(
                    session.stack.width,
                    session.stack.height,
                    [255, 255, 255, 255],
                )
            })
    } else {
        session.stack.composite_channel(channel)
    };
    let preview_size = 192usize;
    let mut pixels = Vec::with_capacity(preview_size * preview_size * 4);
    for py in 0..preview_size {
        let sy = (py * tex.height / preview_size).min(tex.height.saturating_sub(1));
        for px in 0..preview_size {
            let sx = (px * tex.width / preview_size).min(tex.width.saturating_sub(1));
            pixels.extend_from_slice(&tex.get_pixel(sx, sy));
        }
    }
    let color_img = egui::ColorImage::from_rgba_unmultiplied([preview_size, preview_size], &pixels);
    let handle = ctx.load_texture(
        "plumb_painter_channel_preview",
        color_img,
        egui::TextureOptions::LINEAR,
    );
    session.preview_texture = Some(handle);
    session.preview_revision = session.stack.revision;
}
