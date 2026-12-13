//! Dedicated UI panels for Plumb Painter using shared `ThemeTokens`.

mod brush_panel;
mod export_panel;
mod layer_panel;
mod top_bar;
mod uv_canvas;

use app::state::AppState;
use app::types::InteractionMode;
use core_math::Transform;
use geo_kernel::primitives::create_cube;
use graph_engine::SceneNode;

use crate::painter_state::{
    bake_active_mesh_maps, pull_viewport_paint_into_active_layer, refresh_preview_texture,
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};

/// Draws the full Plumb Painter studio frame inside the shared `app` shell.
pub fn draw_painter_frame(state: &mut AppState) {
    let active_channel = state.texture_paint_brush.channel;
    let ctx = state.egui_ctx.clone();

    with_session(|session| {
        pull_viewport_paint_into_active_layer(state, session);
        refresh_preview_texture(&ctx, session, active_channel);
    });

    top_bar::draw_top_bar(state);
    brush_panel::draw_brush_panel(state);
    layer_panel::draw_layer_and_export_panel(state);
    uv_canvas::draw_uv_canvas_window(state);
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
