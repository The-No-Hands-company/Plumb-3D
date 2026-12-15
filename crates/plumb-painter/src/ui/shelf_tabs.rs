//! Searchable, thumbnail-cached `Alphas (120)`, `Decals (120)`, and `Smart Mats (120)` shelf tabs.

use crate::alpha_catalog::{generate_alpha_image, render_alpha_thumbnail, AlphaCategory};
use crate::brush_alphas::BrushAlphaStamp;
use crate::decal_catalog::{generate_decal_stencil, render_decal_thumbnail, DecalCategory};
use crate::painter_state::PainterSession;
use crate::smart_material_catalog::{render_smart_material_thumbnail, SmartMatCategory};

pub(super) fn draw_alphas_header(ui: &mut egui::Ui, session: &mut PainterSession) {
    ui.add(
        egui::TextEdit::singleline(&mut session.extra_shelf.alpha_query)
            .desired_width(120.0)
            .hint_text("Search 120 alphas..."),
    );
    if ui
        .selectable_label(session.extra_shelf.alpha_category.is_none(), "All")
        .clicked()
    {
        session.extra_shelf.alpha_category = None;
    }
    for cat in AlphaCategory::ALL {
        if ui
            .selectable_label(session.extra_shelf.alpha_category == Some(cat), cat.label())
            .clicked()
        {
            session.extra_shelf.alpha_category = Some(cat);
        }
    }
    ui.separator();
    for stamp in [BrushAlphaStamp::SoftRound, BrushAlphaStamp::HardRound] {
        let sel = session.custom_alpha.is_none() && session.active_stamp == stamp;
        if ui.selectable_label(sel, stamp.label()).clicked() {
            session.active_stamp = stamp;
            session.custom_alpha = None;
            session.extra_shelf.active_alpha_id = None;
        }
    }
}

pub(super) fn draw_alphas_strip(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut PainterSession,
) {
    let q = session.extra_shelf.alpha_query.to_ascii_lowercase();
    let ids: Vec<usize> = session
        .extra_shelf
        .alphas
        .iter()
        .filter(|a| {
            session.extra_shelf.alpha_category.is_none_or(|c| a.category == c)
                && (q.is_empty() || a.name.to_ascii_lowercase().contains(&q))
        })
        .map(|a| a.id)
        .collect();

    let item_w = 64.0_f32;
    let total_w = (ids.len() as f32) * item_w;
    egui::ScrollArea::horizontal()
        .id_salt("plumb_painter_alphas_scroll")
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(total_w.max(ui.available_width()), 62.0),
                egui::Sense::hover(),
            );
            let start = ((viewport.min.x / item_w).floor().max(0.0) as usize).min(ids.len());
            let end = (((viewport.max.x / item_w).ceil().max(0.0) as usize) + 1).min(ids.len());

            for (slot, &aid) in ids[start..end].iter().enumerate() {
                let idx = start + slot;
                let item = &session.extra_shelf.alphas[aid];
                let tex = session.extra_shelf.alpha_thumbs.entry(aid).or_insert_with(|| {
                    let pixels = render_alpha_thumbnail(item, 36);
                    let img = egui::ColorImage::from_rgba_unmultiplied([36, 36], &pixels);
                    ctx.load_texture(format!("alpha_thumb_{aid}"), img, egui::TextureOptions::LINEAR)
                });
                let cell = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + (idx as f32) * item_w, rect.min.y),
                    egui::vec2(item_w - 4.0, 60.0),
                );
                let mut cell_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(cell)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                );
                let active = session.extra_shelf.active_alpha_id == Some(aid);
                let resp = cell_ui
                    .add(egui::ImageButton::new((tex.id(), egui::vec2(34.0, 34.0))).selected(active))
                    .on_hover_text(&item.name);
                if resp.clicked() {
                    session.extra_shelf.active_alpha_id = Some(aid);
                    session.custom_alpha = Some(generate_alpha_image(item, 64));
                }
                let short = item.name.split(' ').next().unwrap_or(&item.name);
                cell_ui.label(egui::RichText::new(short).size(9.5));
            }
        });
}

pub(super) fn draw_decals_header(
    ui: &mut egui::Ui,
    session: &mut PainterSession,
    stamp_decal: &mut bool,
) {
    ui.add(
        egui::TextEdit::singleline(&mut session.extra_shelf.decal_query)
            .desired_width(120.0)
            .hint_text("Search 120 decals..."),
    );
    if ui
        .selectable_label(session.extra_shelf.decal_category.is_none(), "All")
        .clicked()
    {
        session.extra_shelf.decal_category = None;
    }
    for cat in DecalCategory::ALL {
        if ui
            .selectable_label(session.extra_shelf.decal_category == Some(cat), cat.label())
            .clicked()
        {
            session.extra_shelf.decal_category = Some(cat);
        }
    }
    if session.stencil.is_some() && ui.small_button("Stamp Decal").clicked() {
        *stamp_decal = true;
    }
}

pub(super) fn draw_decals_strip(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut PainterSession,
    stamp_decal: &mut bool,
) {
    let q = session.extra_shelf.decal_query.to_ascii_lowercase();
    let ids: Vec<usize> = session
        .extra_shelf
        .decals
        .iter()
        .filter(|d| {
            session.extra_shelf.decal_category.is_none_or(|c| d.category == c)
                && (q.is_empty() || d.name.to_ascii_lowercase().contains(&q))
        })
        .map(|d| d.id)
        .collect();

    let item_w = 64.0_f32;
    let total_w = (ids.len() as f32) * item_w;
    egui::ScrollArea::horizontal()
        .id_salt("plumb_painter_decals_scroll")
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(total_w.max(ui.available_width()), 62.0),
                egui::Sense::hover(),
            );
            let start = ((viewport.min.x / item_w).floor().max(0.0) as usize).min(ids.len());
            let end = (((viewport.max.x / item_w).ceil().max(0.0) as usize) + 1).min(ids.len());

            for (slot, &did) in ids[start..end].iter().enumerate() {
                let idx = start + slot;
                let item = &session.extra_shelf.decals[did];
                let tex = session.extra_shelf.decal_thumbs.entry(did).or_insert_with(|| {
                    let pixels = render_decal_thumbnail(item, 36);
                    let img = egui::ColorImage::from_rgba_unmultiplied([36, 36], &pixels);
                    ctx.load_texture(format!("decal_thumb_{did}"), img, egui::TextureOptions::LINEAR)
                });
                let cell = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + (idx as f32) * item_w, rect.min.y),
                    egui::vec2(item_w - 4.0, 60.0),
                );
                let mut cell_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(cell)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                );
                let active = session.extra_shelf.active_decal_id == Some(did);
                let resp = cell_ui
                    .add(egui::ImageButton::new((tex.id(), egui::vec2(34.0, 34.0))).selected(active))
                    .on_hover_text(&item.name);
                if resp.clicked() {
                    session.extra_shelf.active_decal_id = Some(did);
                    session.stencil = Some(generate_decal_stencil(item, 128));
                    session.show_stencil_overlay = true;
                }
                if resp.double_clicked() {
                    *stamp_decal = true;
                }
                let short = item.name.split(' ').next().unwrap_or(&item.name);
                cell_ui.label(egui::RichText::new(short).size(9.5));
            }
        });
}

pub(super) fn draw_smart_mats_header(
    ui: &mut egui::Ui,
    session: &mut PainterSession,
    apply_smart_id: &mut Option<usize>,
) {
    ui.add(
        egui::TextEdit::singleline(&mut session.extra_shelf.smart_mat_query)
            .desired_width(120.0)
            .hint_text("Search 120 smart mats..."),
    );
    if ui
        .selectable_label(session.extra_shelf.smart_mat_category.is_none(), "All")
        .clicked()
    {
        session.extra_shelf.smart_mat_category = None;
    }
    for cat in SmartMatCategory::ALL {
        if ui
            .selectable_label(session.extra_shelf.smart_mat_category == Some(cat), cat.label())
            .clicked()
        {
            session.extra_shelf.smart_mat_category = Some(cat);
        }
    }
    if let Some(id) = session.extra_shelf.active_smart_mat_id {
        if ui.small_button("Apply Smart Mat").clicked() {
            *apply_smart_id = Some(id);
        }
    }
}

pub(super) fn draw_smart_mats_strip(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut PainterSession,
    apply_smart_id: &mut Option<usize>,
) {
    let q = session.extra_shelf.smart_mat_query.to_ascii_lowercase();
    let ids: Vec<usize> = session
        .extra_shelf
        .smart_mats
        .iter()
        .filter(|m| {
            session.extra_shelf.smart_mat_category.is_none_or(|c| m.category == c)
                && (q.is_empty() || m.name.to_ascii_lowercase().contains(&q))
        })
        .map(|m| m.id)
        .collect();

    let item_w = 64.0_f32;
    let total_w = (ids.len() as f32) * item_w;
    egui::ScrollArea::horizontal()
        .id_salt("plumb_painter_smart_mats_scroll")
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(total_w.max(ui.available_width()), 62.0),
                egui::Sense::hover(),
            );
            let start = ((viewport.min.x / item_w).floor().max(0.0) as usize).min(ids.len());
            let end = (((viewport.max.x / item_w).ceil().max(0.0) as usize) + 1).min(ids.len());

            for (slot, &sid) in ids[start..end].iter().enumerate() {
                let idx = start + slot;
                let item = &session.extra_shelf.smart_mats[sid];
                let tex = session.extra_shelf.smart_mat_thumbs.entry(sid).or_insert_with(|| {
                    let pixels = render_smart_material_thumbnail(item, 36);
                    let img = egui::ColorImage::from_rgba_unmultiplied([36, 36], &pixels);
                    ctx.load_texture(format!("smat_thumb_{sid}"), img, egui::TextureOptions::LINEAR)
                });
                let cell = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + (idx as f32) * item_w, rect.min.y),
                    egui::vec2(item_w - 4.0, 60.0),
                );
                let mut cell_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(cell)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                );
                let active = session.extra_shelf.active_smart_mat_id == Some(sid);
                let resp = cell_ui
                    .add(egui::ImageButton::new((tex.id(), egui::vec2(34.0, 34.0))).selected(active))
                    .interact(egui::Sense::click_and_drag())
                    .on_hover_text(format!("{} (Drag onto 3D mesh or double-click)", item.name));
                if resp.drag_started() {
                    session.extra_shelf.dragging_smart_mat_id = Some(sid);
                }
                if resp.clicked() {
                    session.extra_shelf.active_smart_mat_id = Some(sid);
                }
                if resp.double_clicked() {
                    *apply_smart_id = Some(sid);
                }
                let short = item.name.split(" (").next().unwrap_or(&item.name);
                cell_ui.label(egui::RichText::new(short).size(9.5));
            }
        });
}
