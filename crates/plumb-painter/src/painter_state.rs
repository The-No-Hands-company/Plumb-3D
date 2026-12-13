//! Isolated domain state for Plumb Painter (never leaked into shared `AppState`).

use std::sync::{Mutex, OnceLock};

use app::state::AppState;
use geo_kernel::{PaintChannel, PaintTexture};
use graph_engine::NodeData;

use crate::layer_stack::LayerStack;

/// Persistent domain state owned exclusively by `plumb-painter`.
pub struct PainterSession {
    pub stack: LayerStack,
    pub normal_strength: f32,
    pub export_stem: String,
    pub last_synced_revision: u64,
    pub last_canvas_hash: u64,
    pub preview_texture: Option<egui::TextureHandle>,
    pub preview_revision: u64,
}

impl Default for PainterSession {
    fn default() -> Self {
        Self {
            stack: LayerStack::new(1024, 1024),
            normal_strength: 2.0,
            export_stem: "prop".to_string(),
            last_synced_revision: 0,
            last_canvas_hash: 0,
            preview_texture: None,
            preview_revision: 0,
        }
    }
}

static SESSION: OnceLock<Mutex<PainterSession>> = OnceLock::new();

/// Runs a closure with exclusive mutable access to the active [`PainterSession`].
pub fn with_session<R>(f: impl FnOnce(&mut PainterSession) -> R) -> R {
    let lock = SESSION.get_or_init(|| Mutex::new(PainterSession::default()));
    let mut guard = match lock.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    f(&mut guard)
}

/// Resets the layer stack to a fresh canvas size and syncs the active channel to `AppState`.
pub fn reset_canvas(state: &mut AppState, width: usize, height: usize) {
    let active_channel = state.texture_paint_brush.channel;
    with_session(|session| {
        session.stack = LayerStack::new(width, height);
        session.preview_revision = 0;
        sync_active_channel_to_viewport(state, session, active_channel);
    });
    state.set_status_message(format!("Canvas reset to {width}x{height} PBR layers"));
}

/// Copies the composited active channel from the layer stack into `AppState::paint_textures`
/// so 3D viewport strokes paint onto the current flattened result.
pub fn sync_active_channel_to_viewport(
    state: &mut AppState,
    session: &mut PainterSession,
    channel: PaintChannel,
) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let composited = session.stack.composite_channel(channel);
    session.last_canvas_hash = quick_texture_hash(&composited);
    state.paint_textures.insert(sel_id, composited);
    session.last_synced_revision = session.stack.revision;
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh {
            cached_render_mesh, ..
        } = &mut node.data
        {
            *cached_render_mesh = None;
        }
    }
    state.scene.mark_dirty(sel_id);
}

/// Pulls any direct 3D viewport brush edits back into the active painter layer.
pub fn pull_viewport_paint_into_active_layer(state: &AppState, session: &mut PainterSession) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(painted) = state.paint_textures.get(&sel_id) else {
        return;
    };
    let hash = quick_texture_hash(painted);
    if hash == session.last_canvas_hash {
        return;
    }
    session.last_canvas_hash = hash;
    let channel = state.texture_paint_brush.channel;
    if let Some(layer) = session.stack.active_layer_mut() {
        *layer.channel_mut(channel) = painted.clone();
        session.stack.mark_dirty();
    }
}

/// Updates the 2D UV preview thumbnail texture when the layer stack revision changes.
pub fn refresh_preview_texture(
    ctx: &egui::Context,
    session: &mut PainterSession,
    channel: PaintChannel,
) {
    if session.preview_revision == session.stack.revision && session.preview_texture.is_some() {
        return;
    }
    let tex = session.stack.composite_channel(channel);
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

fn quick_texture_hash(tex: &PaintTexture) -> u64 {
    let mut h: u64 = 14_695_981_039_346_656_037;
    let step = (tex.data.len() / 256).max(1);
    for px in tex.data.iter().step_by(step) {
        let packed = u32::from_le_bytes(*px) as u64;
        h ^= packed;
        h = h.wrapping_mul(1_099_511_628_211);
    }
    h
}
