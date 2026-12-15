//! Bottom-docked Multi-Tab Asset Shelf (`Materials (3,150)` | `Alphas` | `Decals` | `Smart Materials`).

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::material_catalog::{fill_layer_with_catalog_material, MaterialCategory};
use crate::material_preview::render_material_sphere_thumbnail;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::smart_material::instantiate_smart_material;
use crate::smart_material_catalog::to_manifest;
use crate::stencil::project_stencil_onto_texture;

use super::shelf_tabs::{
    draw_alphas_header, draw_alphas_strip, draw_decals_header, draw_decals_strip,
    draw_smart_mats_header, draw_smart_mats_strip,
};
use super::user_shelf_items::{
    apply_user_material_set, apply_user_smart_manifest, draw_user_alphas_row,
    draw_user_decals_row, draw_user_materials_row, draw_user_smart_mats_row,
};

pub(super) fn draw_asset_shelf(state: &mut AppState) {
    let show = with_session(|s| s.show_asset_shelf);
    if !show {
        return;
    }
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let mut fill_id: Option<usize> = None;
    let mut stamp_decal = false;
    let mut apply_smart_id: Option<usize> = None;
    let mut apply_user_mat: Option<crate::user_library::UserMaterialSet> = None;
    let mut apply_user_smat: Option<crate::smart_material::SmartMaterialManifest> = None;

    egui::TopBottomPanel::bottom("plumb_painter_asset_shelf")
        .exact_height(108.0)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(10.0, 6.0)),
        )
        .show(&ctx, |ui| {
            with_session(|session| {
                ui.horizontal(|ui| {
                    for (idx, lbl) in [
                        (0usize, "Materials (3,150)"),
                        (1, "Alphas (120)"),
                        (2, "Decals (120)"),
                        (3, "Smart Mats (120)"),
                    ] {
                        ui.selectable_value(&mut session.shelf_tab, idx, lbl);
                    }
                    ui.separator();

                    match session.shelf_tab {
                        0 => {
                            ui.add(
                                egui::TextEdit::singleline(&mut session.catalog_query)
                                    .desired_width(140.0)
                                    .hint_text("Search 3,150 materials..."),
                            );
                            if ui
                                .selectable_label(session.catalog_category.is_none(), "All")
                                .clicked()
                            {
                                session.catalog_category = None;
                            }
                            for cat in MaterialCategory::ALL {
                                if ui
                                    .selectable_label(
                                        session.catalog_category == Some(cat),
                                        cat.label(),
                                    )
                                    .clicked()
                                {
                                    session.catalog_category = Some(cat);
                                }
                            }
                            if let Some(active_id) = session.active_catalog_id {
                                if ui.small_button("Fill Active Layer").clicked() {
                                    fill_id = Some(active_id);
                                }
                            }
                        }
                        1 => draw_alphas_header(ui, session),
                        2 => draw_decals_header(ui, session, &mut stamp_decal),
                        _ => draw_smart_mats_header(ui, session, &mut apply_smart_id),
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let lib_count = session.extra_shelf.user_lib.alphas.len()
                            + session.extra_shelf.user_lib.decals.len()
                            + session.extra_shelf.user_lib.smart_mats.len()
                            + session.extra_shelf.user_lib.materials.len();
                        if ui
                            .small_button(format!("Refresh Lib ({lib_count})"))
                            .on_hover_text(format!(
                                "Scan {}",
                                session.extra_shelf.user_lib.root.display()
                            ))
                            .clicked()
                        {
                            session.extra_shelf.refresh_user_library();
                        }
                    });
                });

                ui.add_space(4.0);
                match session.shelf_tab {
                    0 => {
                        ui.horizontal(|ui| {
                            draw_user_materials_row(ui, session, &mut apply_user_mat);
                            draw_materials_tab(ui, &ctx, state, session, &mut fill_id);
                        });
                    }
                    1 => {
                        ui.horizontal(|ui| {
                            draw_user_alphas_row(ui, &ctx, session);
                            draw_alphas_strip(ui, &ctx, session);
                        });
                    }
                    2 => {
                        ui.horizontal(|ui| {
                            draw_user_decals_row(ui, &ctx, session, &mut stamp_decal);
                            draw_decals_strip(ui, &ctx, session, &mut stamp_decal);
                        });
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            draw_user_smart_mats_row(ui, session, &mut apply_user_smat);
                            draw_smart_mats_strip(ui, &ctx, session, &mut apply_smart_id);
                        });
                    }
                }
            });
        });

    if stamp_decal {
        let ch = state.texture_paint_brush.channel;
        let blend = state.texture_paint_brush.blend_mode;
        let label = with_session(|session| {
            let Some(stencil) = session.stencil.clone() else {
                return String::new();
            };
            session.history.record(&session.stack);
            if let Some(layer) = session.stack.active_layer_mut() {
                project_stencil_onto_texture(layer.channel_mut(ch), &stencil, blend);
                session.stack.mark_dirty();
                session.preview_revision = 0;
                session.last_live_pbr_revision = 0;
            }
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
            stencil.label
        });
        if !label.is_empty() {
            state.set_status_message(format!("Stamped decal {label}"));
        }
    }

    if let Some(sid) = apply_smart_id {
        let ch = state.texture_paint_brush.channel;
        let name = with_session(|session| {
            let Some(item) = session.extra_shelf.smart_mats.get(sid).cloned() else {
                return String::new();
            };
            session.history.record(&session.stack);
            let manifest = to_manifest(&item);
            session.stack = instantiate_smart_material(
                &manifest,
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
            item.name
        });
        if !name.is_empty() {
            state.set_status_message(format!("Applied Smart Material: {name}"));
        }
    }

    if let Some(ref set) = apply_user_mat {
        with_session(|session| apply_user_material_set(state, session, set));
    }
    if let Some(ref manifest) = apply_user_smat {
        with_session(|session| apply_user_smart_manifest(state, session, manifest));
    }

    if let Some(mat_id) = fill_id {
        let ch = state.texture_paint_brush.channel;
        let name = with_session(|session| {
            let Some(mat) = session.catalog.get(mat_id).cloned() else {
                return String::new();
            };
            session.history.record(&session.stack);
            let emi = session
                .stack
                .active_layer_mut()
                .and_then(|layer| fill_layer_with_catalog_material(layer, &mat));
            session.emissive_map = emi;
            session.stack.mark_dirty();
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
            mat.name
        });
        if !name.is_empty() {
            state.set_status_message(format!("Filled active layer with {name}"));
        }
    }
}

fn draw_materials_tab(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    state: &mut AppState,
    session: &mut crate::painter_state::PainterSession,
    fill_id: &mut Option<usize>,
) {
    let query_lower = session.catalog_query.to_ascii_lowercase();
    let filtered_ids: Vec<usize> = session
        .catalog
        .iter()
        .filter(|m| {
            session.catalog_category.is_none_or(|c| m.category == c)
                && (query_lower.is_empty() || m.name.to_ascii_lowercase().contains(&query_lower))
        })
        .map(|m| m.id)
        .collect();

    let item_w = 64.0_f32;
    let total_w = (filtered_ids.len() as f32) * item_w;
    egui::ScrollArea::horizontal()
        .id_salt("plumb_painter_catalog_scroll")
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(total_w.max(ui.available_width()), 62.0),
                egui::Sense::hover(),
            );
            let start_idx =
                ((viewport.min.x / item_w).floor().max(0.0) as usize).min(filtered_ids.len());
            let end_idx =
                (((viewport.max.x / item_w).ceil().max(0.0) as usize) + 1).min(filtered_ids.len());

            for (slot, &mat_id) in filtered_ids[start_idx..end_idx].iter().enumerate() {
                let idx = start_idx + slot;
                let mat = &session.catalog[mat_id];
                let tex = session.catalog_thumbs.entry(mat_id).or_insert_with(|| {
                    let pixels = render_material_sphere_thumbnail(
                        mat.base_rgba,
                        mat.roughness,
                        mat.metallic,
                        36,
                    );
                    let img = egui::ColorImage::from_rgba_unmultiplied([36, 36], &pixels);
                    ctx.load_texture(format!("cat_thumb_{mat_id}"), img, egui::TextureOptions::LINEAR)
                });
                let x = rect.min.x + (idx as f32) * item_w;
                let cell_rect = egui::Rect::from_min_size(
                    egui::pos2(x, rect.min.y),
                    egui::vec2(item_w - 4.0, 60.0),
                );
                let mut cell_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(cell_rect)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                );
                let active = session.active_catalog_id == Some(mat_id);
                let btn = egui::ImageButton::new((tex.id(), egui::vec2(34.0, 34.0))).selected(active);
                let resp = cell_ui
                    .add(btn)
                    .interact(egui::Sense::click_and_drag())
                    .on_hover_text(format!("{} (Drag onto 3D mesh or double-click)", mat.name));
                if resp.drag_started() {
                    session.extra_shelf.dragging_material_id = Some(mat_id);
                }
                if resp.clicked() {
                    session.active_catalog_id = Some(mat_id);
                    session.active_material_brush = None;
                    state.texture_paint_brush.color = [
                        mat.base_rgba[0] as f32 / 255.0,
                        mat.base_rgba[1] as f32 / 255.0,
                        mat.base_rgba[2] as f32 / 255.0,
                        1.0,
                    ];
                }
                if resp.double_clicked() {
                    *fill_id = Some(mat_id);
                }
                let short = mat.name.split(" — ").next().unwrap_or(&mat.name);
                cell_ui.label(egui::RichText::new(short).size(9.5));
            }
        });
}
