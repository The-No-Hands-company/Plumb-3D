//! GPU-resident PBR, Filter/Mask compute dispatch, full-channel readback,
//! and multi-tile Albedo+Normal+ORM UDIM `Texture2dArray` sync.

use app::state::AppState;

use crate::export::{generate_normal_map_from_height, pack_orm_texture};
use crate::painter_state::{bind_mem_pbr_to_node, emissive_for, PainterSession};

/// Binds the persistent GPU compute PBR storage textures directly into the viewport
/// and registers 3-array UDIM `texture_2d_array` pipelines when multi-tile UDIMs exist.
pub fn sync_gpu_resident_pbr_to_viewport(state: &mut AppState, session: &mut PainterSession) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let (w, h) = (session.stack.width as u32, session.stack.height as u32);
    if session.filter_gpu.is_none() {
        session.filter_gpu = Some(render_viewport::GpuFilterAndMaskPass::new(
            &state.renderer.device,
            w,
            h,
        ));
    }
    if session.udim_tiles.tiles.len() > 1 {
        let arrays = session.udim_arrays_gpu.get_or_insert_with(|| {
            [
                render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
                render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
                render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
            ]
        });
        for (&tile_id, tile_stack) in &session.udim_tiles.tiles {
            let (slot, _alloc, _evicted) =
                session.extra_shelf.virtual_udim_pages.touch_tile(tile_id.raw());
            let comp = tile_stack.composite_all();
            let norm = generate_normal_map_from_height(&comp.height, session.normal_strength);
            let orm = pack_orm_texture(
                session.baked_maps.as_ref().map(|b| &b.ao),
                &comp.roughness,
                &comp.metallic,
            );
            arrays[0].upload_tile(&state.renderer.queue, slot as u32, comp.albedo.as_rgba8_slice());
            arrays[1].upload_tile(&state.renderer.queue, slot as u32, norm.as_rgba8_slice());
            arrays[2].upload_tile(&state.renderer.queue, slot as u32, orm.as_rgba8_slice());
        }
        if let Some(gpu_mesh) = state.gpu_mesh_cache.get(&sel_id) {
            let udim_bg = state.renderer.create_udim_texture_bind_group(
                &arrays[0].view,
                &arrays[1].view,
                &arrays[2].view,
            );
            state.renderer.set_udim_bind_group_for_mesh(gpu_mesh, udim_bg);
        }
    } else {
        state.renderer.clear_udim_bind_groups();
    }

    let Some(ref pbr_gpu) = session.pbr_gpu else {
        return;
    };
    if let Some(ref filter_gpu) = session.filter_gpu {
        if let Some(layer) = session.stack.layers.get(session.stack.active_index) {
            if let Some(first_filter) = layer.filters.first() {
                let (mode, a, b, c) = match first_filter.kind {
                    crate::filter_stack::LayerFilterKind::Invert => (1, 0.0, 0.0, 0.0),
                    crate::filter_stack::LayerFilterKind::Levels {
                        black,
                        white,
                        gamma,
                    } => (2, black, white, gamma),
                    crate::filter_stack::LayerFilterKind::Hsl {
                        sat_scale,
                        light_offset,
                    } => (3, 0.0, sat_scale, light_offset),
                    _ => (0, 1.0, 0.0, 0.0),
                };
                filter_gpu.dispatch(
                    &state.renderer.device,
                    &state.renderer.queue,
                    &pbr_gpu.albedo_view,
                    &pbr_gpu.albedo_view,
                    mode,
                    a,
                    b,
                    c,
                );
            }
            if layer.mask_enabled {
                if let Some(ref mask_tex) = layer.mask {
                    let (_m_tex, m_view) = state.renderer.create_texture_from_rgba(
                        mask_tex.width as u32,
                        mask_tex.height as u32,
                        mask_tex.as_rgba8_slice(),
                        "Painter GPU Layer Mask",
                    );
                    filter_gpu.dispatch(
                        &state.renderer.device,
                        &state.renderer.queue,
                        &pbr_gpu.albedo_view,
                        &m_view,
                        4,
                        1.0,
                        0.0,
                        0.0,
                    );
                }
            }
        }
    }
    let bg = pbr_gpu.create_viewport_bind_group(&state.renderer);
    let emissive = emissive_for(session);
    let hash = bind_mem_pbr_to_node(
        state,
        sel_id,
        "mem://plumb_painter/gpu_resident/albedo".to_string(),
        "mem://plumb_painter/gpu_resident/normal".to_string(),
        "mem://plumb_painter/gpu_resident/orm".to_string(),
        emissive,
    );
    state.gpu_texture_bind_groups.clear();
    state.gpu_texture_bind_groups.insert(hash, bg);
}

/// Lazily reads back Albedo, Height, Roughness, and Metallic from `pbr_gpu` into the active layer.
pub fn sync_gpu_readback_to_active_layer(
    state: &AppState,
    session: &mut PainterSession,
) -> Result<(), String> {
    let Some(ref pbr_gpu) = session.pbr_gpu else {
        return Ok(());
    };
    let albedo = pbr_gpu.readback_albedo_rgba(&state.renderer.device, &state.renderer.queue)?;
    let height = pbr_gpu.readback_height_rgba(&state.renderer.device, &state.renderer.queue)?;
    let orm = pbr_gpu.readback_orm_rgba(&state.renderer.device, &state.renderer.queue)?;
    let Some(layer) = session.stack.active_layer_mut() else {
        return Ok(());
    };
    for (i, &px) in albedo.as_chunks::<4>().0.iter().enumerate() {
        if let Some(dst) = layer.albedo.data.get_mut(i) {
            *dst = px;
        }
    }
    for (i, &px) in height.as_chunks::<4>().0.iter().enumerate() {
        if let Some(dst) = layer.height.data.get_mut(i) {
            *dst = px;
        }
    }
    for (i, &px) in orm.as_chunks::<4>().0.iter().enumerate() {
        if let Some(dst) = layer.roughness.data.get_mut(i) {
            *dst = [px[1], px[1], px[1], 255];
        }
        if let Some(dst) = layer.metallic.data.get_mut(i) {
            *dst = [px[2], px[2], px[2], 255];
        }
    }
    session.stack.mark_dirty();
    Ok(())
}
