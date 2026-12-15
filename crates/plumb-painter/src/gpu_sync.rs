//! GPU-resident PBR, Filter/Mask compute dispatch, and UDIM `Texture2dArray` sync.

use app::state::AppState;

use crate::painter_state::{bind_mem_pbr_to_node, emissive_for, PainterSession};

/// Binds the persistent GPU compute PBR storage textures directly into the viewport
/// and dispatches GPU filter/mask + UDIM array updates without CPU compositing roundtrips.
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
        let arr = session.udim_array_gpu.get_or_insert_with(|| {
            render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8)
        });
        for (slot, (&_tile_id, tile_stack)) in session.udim_tiles.tiles.iter().take(8).enumerate() {
            let comp = tile_stack.composite_all();
            arr.upload_tile(&state.renderer.queue, slot as u32, comp.albedo.as_rgba8_slice());
        }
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
