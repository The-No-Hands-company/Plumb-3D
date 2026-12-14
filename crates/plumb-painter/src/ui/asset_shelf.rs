//! Bottom-docked Multi-Tab Asset Shelf (`Materials (3,150)` | `Alphas` | `Decals` | `Smart Materials`).

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::brush_alphas::BrushAlphaStamp;
use crate::material_catalog::{fill_layer_with_catalog_material, MaterialCategory};
use crate::material_preview::render_material_sphere_thumbnail;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};

pub(super) fn draw_asset_shelf(state: &mut AppState) {
    let show = with_session(|s| s.show_asset_shelf);
    if !show {
        return;
    }
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let mut fill_id: Option<usize> = None;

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
                        (1, "Alphas"),
                        (2, "Decals"),
                        (3, "Smart Mats"),
                    ] {
                        ui.selectable_value(&mut session.shelf_tab, idx, lbl);
                    }
                    ui.separator();

                    if session.shelf_tab == 0 {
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
                                .selectable_label(session.catalog_category == Some(cat), cat.label())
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
                });

                ui.add_space(4.0);
                match session.shelf_tab {
                    0 => draw_materials_tab(ui, &ctx, state, session, &mut fill_id),
                    1 => draw_alphas_tab(ui, session),
                    2 => {
                        ui.horizontal(|ui| {
                            ui.label(
                                session.stencil.as_ref().map_or_else(
                                    || "No decal loaded — use Brush Panel → Load Decal…".to_string(),
                                    |st| format!("Active Decal: {} ({:.0}°)", st.label, st.rotation_rad.to_degrees()),
                                ),
                            );
                        });
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            ui.label("Smart Materials: save/load .pmat recipes from File → Save/Load Smart Material (.pmat)...");
                        });
                    }
                }
            });
        });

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
                let resp = cell_ui.add(btn).on_hover_text(&mat.name);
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

fn draw_alphas_tab(ui: &mut egui::Ui, session: &mut crate::painter_state::PainterSession) {
    ui.horizontal_wrapped(|ui| {
        for stamp in BrushAlphaStamp::ALL {
            if ui
                .selectable_label(session.custom_alpha.is_none() && session.active_stamp == stamp, stamp.label())
                .clicked()
            {
                session.active_stamp = stamp;
                session.custom_alpha = None;
            }
        }
        if let Some(ref custom) = session.custom_alpha {
            ui.label(format!("Custom: {}", custom.label));
        }
    });
}
