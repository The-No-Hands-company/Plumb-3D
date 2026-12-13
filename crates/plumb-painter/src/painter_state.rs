//! Isolated domain state for Plumb Painter (never leaked into shared `AppState`).

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use app::state::AppState;
use geo_kernel::{PaintChannel, PaintTexture};
use graph_engine::NodeData;

use crate::brush_alphas::{BrushAlphaStamp, CustomAlphaImage};
use crate::export::write_live_pbr_preview_maps;
use crate::history::PainterHistory;
use crate::layer_stack::LayerStack;
use crate::material_brush::MaterialBrushPreset;
use crate::mesh_maps::{bake_mesh_maps, BakedMeshMaps};
use crate::stencil::StencilDecal;
use crate::udim_set::UdimTileSet;

/// Persistent domain state owned exclusively by `plumb-painter`.
pub struct PainterSession {
    pub stack: LayerStack,
    pub udim_tiles: UdimTileSet,
    pub history: PainterHistory,
    pub baked_maps: Option<BakedMeshMaps>,
    pub normal_strength: f32,
    pub export_stem: String,
    pub editing_mask: bool,
    pub multi_channel_brush: bool,
    pub active_stamp: BrushAlphaStamp,
    pub custom_alpha: Option<CustomAlphaImage>,
    pub active_material_brush: Option<MaterialBrushPreset>,
    pub stencil: Option<StencilDecal>,
    pub triplanar_fill: bool,
    pub triplanar_scale: f32,
    pub show_uv_canvas: bool,
    pub show_uv_wireframe: bool,
    pub mask_strength: f32,
    pub mask_contrast: f32,
    pub last_synced_revision: u64,
    pub last_live_pbr_revision: u64,
    pub last_canvas_hash: u64,
    pub live_cache_dir: PathBuf,
    pub preview_texture: Option<egui::TextureHandle>,
    pub preview_revision: u64,
}

impl Default for PainterSession {
    fn default() -> Self {
        Self {
            stack: LayerStack::new(1024, 1024),
            udim_tiles: UdimTileSet::new(1024, 1024),
            history: PainterHistory::default(),
            baked_maps: None,
            normal_strength: 2.0,
            export_stem: "prop".to_string(),
            editing_mask: false,
            multi_channel_brush: true,
            active_stamp: BrushAlphaStamp::SoftRound,
            custom_alpha: None,
            active_material_brush: None,
            stencil: None,
            triplanar_fill: false,
            triplanar_scale: 1.5,
            show_uv_canvas: false,
            show_uv_wireframe: true,
            mask_strength: 1.25,
            mask_contrast: 1.4,
            last_synced_revision: 0,
            last_live_pbr_revision: 0,
            last_canvas_hash: 0,
            live_cache_dir: std::env::temp_dir().join("plumb_painter_live_pbr"),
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

/// Resets the layer stack to a fresh canvas size and syncs full PBR to the viewport.
pub fn reset_canvas(state: &mut AppState, width: usize, height: usize) {
    let active_channel = state.texture_paint_brush.channel;
    with_session(|session| {
        session.history.clear();
        session.stack = LayerStack::new(width, height);
        session.baked_maps = None;
        session.preview_revision = 0;
        session.last_live_pbr_revision = 0;
        sync_active_channel_to_viewport(state, session, active_channel);
        sync_full_pbr_to_viewport(state, session);
    });
    state.set_status_message(format!("Canvas reset to {width}x{height} PBR layers"));
}

/// Bakes AO, Curvature, and World Normal maps from the active mesh into `session.baked_maps`.
pub fn bake_active_mesh_maps(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a mesh before baking mesh maps");
        return;
    };
    let Some(mesh) = state.scene.nodes.get(sel_id).and_then(|node| {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            Some(base_mesh.clone())
        } else {
            None
        }
    }) else {
        state.set_status_message("Selected node is not a mesh");
        return;
    };
    let size = with_session(|session| {
        let bake_dim = session.stack.width.clamp(128, 512);
        let baked = bake_mesh_maps(&mesh, bake_dim, bake_dim);
        session.baked_maps = Some(baked);
        session.last_live_pbr_revision = 0;
        sync_full_pbr_to_viewport(state, session);
        bake_dim
    });
    state.set_status_message(format!(
        "Baked AO, Curvature & World Normal maps ({size}x{size})"
    ));
}

/// Copies the composited active channel (or mask) into `AppState::paint_textures`
/// so 3D viewport strokes paint onto the current surface.
pub fn sync_active_channel_to_viewport(
    state: &mut AppState,
    session: &mut PainterSession,
    channel: PaintChannel,
) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let canvas = if session.editing_mask {
        session
            .stack
            .active_layer_mut()
            .and_then(|l| l.mask.clone())
            .unwrap_or_else(|| {
                PaintTexture::new(session.stack.width, session.stack.height, [255, 255, 255, 255])
            })
    } else {
        session.stack.composite_channel(channel)
    };
    session.last_canvas_hash = quick_texture_hash(&canvas);
    state.paint_textures.insert(sel_id, canvas);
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

/// Writes composited Albedo, Sobel Normal, and ORM maps to the live cache and binds
/// them onto the selected mesh's material slot for full GPU PBR lighting.
pub fn sync_full_pbr_to_viewport(state: &mut AppState, session: &mut PainterSession) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    if session.last_live_pbr_revision == session.stack.revision {
        return;
    }
    let rev = session.stack.revision;
    let Ok((albedo_p, normal_p, orm_p)) = write_live_pbr_preview_maps(
        &session.stack,
        session.baked_maps.as_ref(),
        &session.live_cache_dir,
        rev,
        session.normal_strength,
    ) else {
        return;
    };
    session.last_live_pbr_revision = rev;

    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { materials, .. } = &mut node.data {
            if materials.is_empty() {
                materials.push(graph_engine::Material::default());
            }
            if let Some(mat) = materials.first_mut() {
                mat.albedo_texture_path = Some(albedo_p.to_string_lossy().into_owned());
                mat.normal_texture_path = Some(normal_p.to_string_lossy().into_owned());
                mat.roughness_metallic_texture_path = Some(orm_p.to_string_lossy().into_owned());
                mat.base_color = [1.0, 1.0, 1.0, 1.0];
                mat.metallic = 1.0;
                mat.roughness = 1.0;
            }
        }
    }
    state.scene.mark_dirty(sel_id);
}

/// Pulls any direct 3D viewport brush edits back into the active painter layer or mask.
pub fn pull_viewport_paint_into_active_layer(state: &mut AppState, session: &mut PainterSession) {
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
    let editing_mask = session.editing_mask;
    let brush_rgb = state.texture_paint_brush.color;

    if let Some(layer) = session.stack.active_layer_mut() {
        if editing_mask {
            layer.mask = Some(painted.clone());
            layer.mask_enabled = true;
        } else {
            *layer.channel_mut(channel) = painted.clone();
            // Multi-channel brush subtly stamps roughness & height response on albedo edits
            if session.multi_channel_brush && channel == PaintChannel::Albedo {
                let rough_byte = ((1.0 - brush_rgb[1] * 0.25).clamp(0.15, 0.95) * 255.0) as u8;
                let idx_step = (layer.roughness.data.len() / 2048).max(1);
                for (i, px) in painted.data.iter().enumerate().step_by(idx_step) {
                    if px[3] > 200 && i < layer.roughness.data.len() {
                        layer.roughness.data[i][0] = rough_byte;
                        layer.roughness.data[i][1] = rough_byte;
                        layer.roughness.data[i][2] = rough_byte;
                    }
                }
            }
        }
        session.stack.mark_dirty();
    }
    sync_full_pbr_to_viewport(state, session);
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
    let tex = if session.editing_mask {
        session
            .stack
            .active_layer_mut()
            .and_then(|l| l.mask.clone())
            .unwrap_or_else(|| {
                PaintTexture::new(session.stack.width, session.stack.height, [255, 255, 255, 255])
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
