//! Renders user-imported library items (`~/.local/share/plumb3d/library/`) directly inside
//! the Asset Shelf tabs (`Materials`, `Alphas`, `Decals`, `Smart Mats`).

use app::state::AppState;
use geo_kernel::PaintTexture;

use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, PainterSession,
};
use crate::smart_material::{instantiate_smart_material, SmartMaterialManifest};
use crate::user_library::UserMaterialSet;

pub(super) fn draw_user_alphas_row(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut PainterSession,
) {
    if session.extra_shelf.user_lib.alphas.is_empty() {
        return;
    }
    let items = session.extra_shelf.user_lib.alphas.clone();
    for (idx, alpha) in items.iter().enumerate() {
        let key = format!("user_alpha_{idx}_{}", alpha.label);
        let tex = session
            .extra_shelf
            .user_thumbs
            .entry(key.clone())
            .or_insert_with(|| {
                let mut rgba = Vec::with_capacity(alpha.width * alpha.height * 4);
                for &v in &alpha.data {
                    let b = (v.clamp(0.0, 1.0) * 255.0) as u8;
                    rgba.extend_from_slice(&[b, b, b, 255]);
                }
                let img = egui::ColorImage::from_rgba_unmultiplied(
                    [alpha.width.max(1), alpha.height.max(1)],
                    &rgba,
                );
                ctx.load_texture(key, img, egui::TextureOptions::LINEAR)
            });
        if ui
            .add(egui::ImageButton::new((tex.id(), egui::vec2(28.0, 28.0))))
            .on_hover_text(format!("User Alpha: {}", alpha.label))
            .clicked()
        {
            session.custom_alpha = Some(alpha.clone());
            session.extra_shelf.active_alpha_id = None;
        }
    }
    ui.separator();
}

pub(super) fn draw_user_decals_row(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut PainterSession,
    stamp_decal: &mut bool,
) {
    if session.extra_shelf.user_lib.decals.is_empty() {
        return;
    }
    let items = session.extra_shelf.user_lib.decals.clone();
    for (idx, decal) in items.iter().enumerate() {
        let key = format!("user_decal_{idx}_{}", decal.label);
        let tex = session
            .extra_shelf
            .user_thumbs
            .entry(key.clone())
            .or_insert_with(|| {
                let img = egui::ColorImage::from_rgba_unmultiplied(
                    [decal.image.width.max(1), decal.image.height.max(1)],
                    decal.image.as_rgba8_slice(),
                );
                ctx.load_texture(key, img, egui::TextureOptions::LINEAR)
            });
        let resp = ui
            .add(egui::ImageButton::new((tex.id(), egui::vec2(28.0, 28.0))))
            .on_hover_text(format!("User Decal: {} (Double-click to stamp)", decal.label));
        if resp.clicked() {
            session.stencil = Some(decal.clone());
            session.show_stencil_overlay = true;
            session.extra_shelf.active_decal_id = None;
        }
        if resp.double_clicked() {
            *stamp_decal = true;
        }
    }
    ui.separator();
}

pub(super) fn draw_user_smart_mats_row(
    ui: &mut egui::Ui,
    session: &mut PainterSession,
    apply_manifest: &mut Option<SmartMaterialManifest>,
) {
    if session.extra_shelf.user_lib.smart_mats.is_empty() {
        return;
    }
    for manifest in &session.extra_shelf.user_lib.smart_mats {
        if ui
            .small_button(format!("★ {}", manifest.name))
            .on_hover_text("Apply user .pmat Smart Material")
            .clicked()
        {
            *apply_manifest = Some(manifest.clone());
        }
    }
    ui.separator();
}

pub(super) fn draw_user_materials_row(
    ui: &mut egui::Ui,
    session: &mut PainterSession,
    apply_set: &mut Option<UserMaterialSet>,
) {
    if session.extra_shelf.user_lib.materials.is_empty() {
        return;
    }
    for set in &session.extra_shelf.user_lib.materials {
        if ui
            .small_button(format!("★ {}", set.name))
            .on_hover_text(format!("Load user PBR material set: {}", set.albedo_path.display()))
            .clicked()
        {
            *apply_set = Some(set.clone());
        }
    }
    ui.separator();
}

pub(super) fn apply_user_material_set(
    state: &mut AppState,
    session: &mut PainterSession,
    set: &UserMaterialSet,
) {
    let ch = state.texture_paint_brush.channel;
    let (w, h) = (session.stack.width, session.stack.height);
    session.history.record(&session.stack);
    if let Some(layer) = session.stack.active_layer_mut() {
        if let Some(tex) = load_resized_rgba(&set.albedo_path, w, h) {
            layer.albedo = tex;
        }
        if let Some(ref rp) = set.roughness_path {
            if let Some(tex) = load_resized_rgba(rp, w, h) {
                layer.roughness = tex;
            }
        }
        if let Some(ref mp) = set.metallic_path {
            if let Some(tex) = load_resized_rgba(mp, w, h) {
                layer.metallic = tex;
            }
        }
        session.stack.mark_dirty();
    }
    if let Some(ref np) = set.normal_path {
        session.baked_high_to_low_normal = load_resized_rgba(np, w, h);
    }
    session.preview_revision = 0;
    session.last_live_pbr_revision = 0;
    sync_active_channel_to_viewport(state, session, ch);
    sync_full_pbr_to_viewport(state, session);
    state.set_status_message(format!("Loaded user material set: {}", set.name));
}

pub(super) fn apply_user_smart_manifest(
    state: &mut AppState,
    session: &mut PainterSession,
    manifest: &SmartMaterialManifest,
) {
    let ch = state.texture_paint_brush.channel;
    session.history.record(&session.stack);
    session.stack = instantiate_smart_material(
        manifest,
        session.stack.width,
        session.stack.height,
        session.baked_maps.as_ref(),
    );
    session.emissive_map = None;
    session.stack.mark_dirty();
    session.preview_revision = 0;
    session.last_live_pbr_revision = 0;
    sync_active_channel_to_viewport(state, session, ch);
    sync_full_pbr_to_viewport(state, session);
    state.set_status_message(format!("Applied user Smart Material: {}", manifest.name));
}

fn load_resized_rgba(path: &std::path::Path, w: usize, h: usize) -> Option<PaintTexture> {
    let img = image::open(path).ok()?;
    let resized = img.resize_exact(
        w.max(1) as u32,
        h.max(1) as u32,
        image::imageops::FilterType::Triangle,
    );
    let rgba = resized.to_rgba8();
    let data = rgba.pixels().map(|p| p.0).collect();
    Some(PaintTexture {
        width: w.max(1),
        height: h.max(1),
        data,
    })
}
