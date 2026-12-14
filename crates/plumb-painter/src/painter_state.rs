//! Isolated domain state for Plumb Painter (never leaked into shared `AppState`).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

use app::state::AppState;
use geo_kernel::{PaintChannel, PaintTexture};
use graph_engine::NodeData;

use crate::brush_alphas::{BrushAlphaStamp, CustomAlphaImage};
use crate::export::{generate_normal_map_from_height, pack_orm_texture};
use crate::high_to_low::{bake_high_to_low_normal_texture, load_high_poly_mesh};
use crate::history::PainterHistory;
use crate::layer_stack::LayerStack;
use crate::mask_stack::MaskStack;
use crate::material_brush::MaterialBrushPreset;
use crate::mesh_maps::{bake_mesh_maps, BakedMeshMaps};
use crate::shader_fill::{ShaderFillParams, ShaderPatternKind};
use crate::stabilizer::StrokeStabilizer;
use crate::stencil::StencilDecal;
use crate::tile_history::SparseTileHistory;
use crate::udim_set::UdimTileSet;
use crate::weathering_brush::WeatheringBrushKind;
use crate::world_brush::WorldPositionCache;

/// Persistent domain state owned exclusively by `plumb-painter`.
pub struct PainterSession {
    pub stack: LayerStack,
    pub udim_tiles: UdimTileSet,
    pub history: PainterHistory,
    pub tile_history: SparseTileHistory,
    pub stabilizer: StrokeStabilizer,
    pub baked_maps: Option<BakedMeshMaps>,
    pub baked_high_to_low_normal: Option<PaintTexture>,
    pub emissive_map: Option<PaintTexture>,
    pub skew_map: Option<PaintTexture>,
    pub active_shader_fill: Option<ShaderPatternKind>,
    pub shader_params: ShaderFillParams,
    pub gpu_canvas: Option<render_viewport::GpuBrushCanvas>,
    pub pbr_gpu: Option<render_viewport::GpuPbrComputePipeline>,
    pub layer_array_gpu: Option<render_viewport::GpuLayerArrayCompositor>,
    pub gpu_resident_mode: bool,
    pub world_cache: Option<WorldPositionCache>,
    pub use_world_projection: bool,
    pub show_cage_preview: bool,
    pub show_mask_editor: bool,
    pub show_node_graph_editor: bool,
    pub show_asset_shelf: bool,
    pub show_udim_atlas: bool,
    pub live_bloom: bool,
    pub curve_mode: bool,
    pub curve_points: Vec<core_math::Vec3>,
    pub editable_mask_stack: MaskStack,
    pub active_node_preset: graph_engine::material_presets::BuiltInPreset,
    pub cage_distance: f32,
    pub normal_strength: f32,
    pub export_stem: String,
    pub editing_mask: bool,
    pub editing_skew: bool,
    pub multi_channel_brush: bool,
    pub active_stamp: BrushAlphaStamp,
    pub custom_alpha: Option<CustomAlphaImage>,
    pub active_material_brush: Option<MaterialBrushPreset>,
    pub active_weathering: Option<WeatheringBrushKind>,
    pub stencil: Option<StencilDecal>,
    pub show_stencil_overlay: bool,
    pub triplanar_fill: bool,
    pub triplanar_scale: f32,
    pub show_uv_canvas: bool,
    pub show_uv_wireframe: bool,
    pub mask_strength: f32,
    pub mask_contrast: f32,
    pub last_synced_revision: u64,
    pub last_live_pbr_revision: u64,
    pub last_canvas_hash: u64,
    pub preview_texture: Option<egui::TextureHandle>,
    pub preview_revision: u64,
}

impl Default for PainterSession {
    fn default() -> Self {
        Self {
            stack: LayerStack::new(1024, 1024),
            udim_tiles: UdimTileSet::new(1024, 1024),
            history: PainterHistory::default(),
            tile_history: SparseTileHistory::default(),
            stabilizer: StrokeStabilizer::default(),
            baked_maps: None,
            baked_high_to_low_normal: None,
            emissive_map: None,
            skew_map: None,
            active_shader_fill: None,
            shader_params: ShaderFillParams::default(),
            gpu_canvas: None,
            pbr_gpu: None,
            layer_array_gpu: None,
            gpu_resident_mode: false,
            world_cache: None,
            use_world_projection: true,
            show_cage_preview: false,
            show_mask_editor: false,
            show_node_graph_editor: false,
            show_asset_shelf: true,
            show_udim_atlas: false,
            live_bloom: true,
            curve_mode: false,
            curve_points: Vec::new(),
            editable_mask_stack: MaskStack::default(),
            active_node_preset: graph_engine::material_presets::BuiltInPreset::Gold,
            cage_distance: 0.25,
            normal_strength: 2.0,
            export_stem: "prop".to_string(),
            editing_mask: false,
            editing_skew: false,
            multi_channel_brush: true,
            active_stamp: BrushAlphaStamp::SoftRound,
            custom_alpha: None,
            active_material_brush: None,
            active_weathering: None,
            stencil: None,
            show_stencil_overlay: true,
            triplanar_fill: false,
            triplanar_scale: 1.5,
            show_uv_canvas: false,
            show_uv_wireframe: true,
            mask_strength: 1.25,
            mask_contrast: 1.4,
            last_synced_revision: 0,
            last_live_pbr_revision: 0,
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

/// Resets the layer stack to a fresh canvas size and syncs full PBR to the viewport.
pub fn reset_canvas(state: &mut AppState, width: usize, height: usize) {
    let active_channel = state.texture_paint_brush.channel;
    with_session(|session| {
        session.history.clear();
        session.tile_history.clear();
        session.stabilizer.reset();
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
        "Baked AO, Curvature, World Normal, Position, Thickness & ID maps ({size}x{size})"
    ));
}

/// Loads a high-poly mesh from `path` and bakes its normal map onto the active low-poly mesh.
pub fn bake_high_to_low_from_file(state: &mut AppState, path: &std::path::Path) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a low-poly mesh before baking high→low normal");
        return;
    };
    let Some(low_mesh) = state.scene.nodes.get(sel_id).and_then(|node| {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            Some(base_mesh.clone())
        } else {
            None
        }
    }) else {
        state.set_status_message("Selected node is not a mesh");
        return;
    };
    let high_mesh = match load_high_poly_mesh(path) {
        Ok(m) => m,
        Err(err) => {
            state.set_status_message(err);
            return;
        }
    };
    let size = with_session(|session| {
        let dim = session.stack.width.clamp(128, 1024) as u32;
        let normal = bake_high_to_low_normal_texture(
            &low_mesh,
            &high_mesh,
            dim,
            session.cage_distance,
            4,
            session.skew_map.as_ref(),
        );
        session.baked_high_to_low_normal = Some(normal);
        session.last_live_pbr_revision = 0;
        sync_full_pbr_to_viewport(state, session);
        dim
    });
    state.set_status_message(format!(
        "Baked high→low normal map ({size}x{size}) from {}",
        path.display()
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

fn bind_mem_pbr_to_node(
    state: &mut AppState,
    sel_id: graph_engine::NodeId,
    albedo_key: String,
    normal_key: String,
    orm_key: String,
    emissive: f32,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    Some(albedo_key.as_str()).hash(&mut hasher);
    Some(normal_key.as_str()).hash(&mut hasher);
    Some(orm_key.as_str()).hash(&mut hasher);
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { materials, .. } = &mut node.data {
            if materials.is_empty() {
                materials.push(graph_engine::Material::default());
            }
            if let Some(mat) = materials.first_mut() {
                mat.albedo_texture_path = Some(albedo_key);
                mat.normal_texture_path = Some(normal_key);
                mat.roughness_metallic_texture_path = Some(orm_key);
                mat.base_color = [1.0, 1.0, 1.0, 1.0];
                mat.metallic = 1.0;
                mat.roughness = 1.0;
                mat.emissive = emissive;
            }
        }
    }
    state.scene.mark_dirty(sel_id);
    hasher.finish()
}

fn emissive_for(session: &PainterSession) -> f32 {
    if session.emissive_map.is_some() {
        session.shader_params.emissive_boost.max(0.5)
    } else {
        0.0
    }
}

/// Binds the persistent GPU compute PBR storage textures directly into the viewport
/// with zero CPU compositing or texture re-upload.
pub fn sync_gpu_resident_pbr_to_viewport(state: &mut AppState, session: &mut PainterSession) {
    let (Some(sel_id), Some(ref pbr_gpu)) = (state.selected_node, &session.pbr_gpu) else {
        return;
    };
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

/// Uploads composited Albedo, Sobel Normal, and ORM maps straight to GPU memory
/// (zero disk I/O / zero temp PNG encoding) and binds them onto `materials[0]`.
pub fn sync_full_pbr_to_viewport(state: &mut AppState, session: &mut PainterSession) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    if session.last_live_pbr_revision == session.stack.revision {
        return;
    }
    let rev = session.stack.revision;
    let mut maps = session.stack.composite_all();
    if session.show_udim_atlas && session.udim_tiles.tiles.len() > 1 {
        let active_id = session.udim_tiles.active_tile;
        session.udim_tiles.tiles.insert(active_id, session.stack.clone());
        maps.albedo = crate::udim_atlas_sync::composite_udim_preview_atlas(&session.udim_tiles);
    }
    if let Some(ref emi) = session.emissive_map {
        if session.live_bloom {
            crate::udim_atlas_sync::apply_emissive_bloom_to_albedo(
                &mut maps.albedo,
                emi,
                session.shader_params.emissive_boost,
                0.75,
            );
        } else {
            let len = maps.albedo.data.len().min(emi.data.len());
            for i in 0..len {
                maps.albedo.data[i][0] = maps.albedo.data[i][0].saturating_add(emi.data[i][0]);
                maps.albedo.data[i][1] = maps.albedo.data[i][1].saturating_add(emi.data[i][1]);
                maps.albedo.data[i][2] = maps.albedo.data[i][2].saturating_add(emi.data[i][2]);
            }
        }
    }
    let normal = session
        .baked_high_to_low_normal
        .clone()
        .unwrap_or_else(|| generate_normal_map_from_height(&maps.height, session.normal_strength));
    let orm = pack_orm_texture(
        session.baked_maps.as_ref().map(|b| &b.ao),
        &maps.roughness,
        &maps.metallic,
    );

    let (_a_tex, a_view) = state.renderer.create_texture_from_rgba(
        maps.albedo.width as u32,
        maps.albedo.height as u32,
        maps.albedo.as_rgba8_slice(),
        "Painter Live Albedo",
    );
    let (_n_tex, n_view) = state.renderer.create_texture_from_rgba(
        normal.width as u32,
        normal.height as u32,
        normal.as_rgba8_slice(),
        "Painter Live Normal",
    );
    let (_r_tex, r_view) = state.renderer.create_texture_from_rgba(
        orm.width as u32,
        orm.height as u32,
        orm.as_rgba8_slice(),
        "Painter Live ORM",
    );
    let bg = state
        .renderer
        .create_pbr_texture_bind_group(&a_view, &n_view, &r_view);

    let emissive = emissive_for(session);
    session.last_live_pbr_revision = rev;
    let hash = bind_mem_pbr_to_node(
        state,
        sel_id,
        format!("mem://plumb_painter/albedo/{rev}"),
        format!("mem://plumb_painter/normal/{rev}"),
        format!("mem://plumb_painter/orm/{rev}"),
        emissive,
    );
    state.gpu_texture_bind_groups.clear();
    state.gpu_texture_bind_groups.insert(hash, bg);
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
