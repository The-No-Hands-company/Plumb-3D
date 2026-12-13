//! Menu-first top bar for Plumb Painter (`File`, `Canvas`, `Presets`, `View`, Undo/Redo).

use app::state::AppState;
use app::types::InteractionMode;
use app::ui::actions::{import_model_from_file, open_plmb_file};
use app::ui::theme::{ThemePreset, ThemeTokens};
use render_viewport::ViewportShadingMode;

use crate::export::MapExportFormat;
use crate::layer_stack::ProceduralFillPreset;
use crate::painter_state::{
    bake_active_mesh_maps, reset_canvas, sync_active_channel_to_viewport,
    sync_full_pbr_to_viewport, with_session,
};
use crate::ui::export_panel::{trigger_glb_export, trigger_pbr_map_export};

pub(super) fn draw_top_bar(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let mut pending_fill: Option<ProceduralFillPreset> = None;
    let mut pending_resize: Option<usize> = None;
    let mut pending_export_maps: Option<MapExportFormat> = None;
    let mut pending_export_glb = false;
    let mut pending_open = false;
    let mut pending_bake = false;
    let mut pending_undo = false;
    let mut pending_redo = false;

    let (can_undo, can_redo, has_baked) = with_session(|s| {
        (
            s.history.can_undo(),
            s.history.can_redo(),
            s.baked_maps.is_some(),
        )
    });

    egui::TopBottomPanel::top("plumb_painter_top_bar")
        .exact_height(30.0)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(8.0, 4.0)),
        )
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("PLUMB PAINTER")
                        .strong()
                        .color(egui::Color32::from_rgb(255, 165, 100)),
                );
                ui.separator();

                ui.menu_button("File", |ui| {
                    if ui.button("Open Model / Scene...").clicked() {
                        pending_open = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export PBR + ORM Maps (PNG)...").clicked() {
                        pending_export_maps = Some(MapExportFormat::Png);
                        ui.close_menu();
                    }
                    if ui.button("Export PBR + ORM Maps (EXR)...").clicked() {
                        pending_export_maps = Some(MapExportFormat::Exr);
                        ui.close_menu();
                    }
                    if ui.button("Export Game-Ready GLB...").clicked() {
                        pending_export_glb = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Canvas", |ui| {
                    if ui.button("Bake Mesh Maps (AO / Curvature / Normal)").clicked() {
                        pending_bake = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    for res in [512usize, 1024, 2048] {
                        if ui.button(format!("New {res}x{res} PBR Canvas")).clicked() {
                            pending_resize = Some(res);
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Presets", |ui| {
                    for preset in ProceduralFillPreset::ALL {
                        if ui.button(preset.label()).clicked() {
                            pending_fill = Some(preset);
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Shading: PBR Lit").clicked() {
                        state.viewport_shading = ViewportShadingMode::Pbr;
                        ui.close_menu();
                    }
                    if ui.button("Shading: Studio").clicked() {
                        state.viewport_shading = ViewportShadingMode::Studio;
                        ui.close_menu();
                    }
                    if ui.button("Reset Orbit Camera").clicked() {
                        state.camera = render_viewport::ViewportCamera::default();
                        ui.close_menu();
                    }
                    ui.checkbox(&mut state.show_wireframe, "Wireframe Overlay");
                });

                ui.separator();
                if ui
                    .add_enabled(can_undo, egui::Button::new("Undo"))
                    .clicked()
                {
                    pending_undo = true;
                }
                if ui
                    .add_enabled(can_redo, egui::Button::new("Redo"))
                    .clicked()
                {
                    pending_redo = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mode_label = if state.interaction_mode == InteractionMode::TexturePaint {
                        "Mode: Paint"
                    } else {
                        "Mode: View"
                    };
                    if ui.button(mode_label).clicked() {
                        state.interaction_mode =
                            if state.interaction_mode == InteractionMode::TexturePaint {
                                InteractionMode::Object
                            } else {
                                InteractionMode::TexturePaint
                            };
                    }
                    let maps_txt = if has_baked { "Maps: Baked" } else { "Maps: None" };
                    ui.label(
                        egui::RichText::new(maps_txt)
                            .small()
                            .color(if has_baked {
                                egui::Color32::from_rgb(100, 215, 145)
                            } else {
                                tokens.text_muted
                            }),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "Pressure: {:.0}%",
                            state.stylus_pressure * 100.0
                        ))
                        .small()
                        .color(tokens.text_muted),
                    );
                });
            });
        });

    if pending_undo || pending_redo {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            let changed = if pending_undo {
                session.history.undo(&mut session.stack)
            } else {
                session.history.redo(&mut session.stack)
            };
            if changed {
                session.preview_revision = 0;
                sync_active_channel_to_viewport(state, session, ch);
                sync_full_pbr_to_viewport(state, session);
            }
        });
    }
    if pending_bake {
        bake_active_mesh_maps(state);
    }
    if pending_open {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("3D Models & Scenes", &["plmb", "obj", "glb", "gltf", "stl"])
            .pick_file()
        {
            if path.extension().and_then(|e| e.to_str()) == Some("plmb") {
                open_plmb_file(state, &path);
            } else {
                import_model_from_file(state, &path);
            }
            state.interaction_mode = InteractionMode::TexturePaint;
            bake_active_mesh_maps(state);
        }
    }
    if let Some(res) = pending_resize {
        reset_canvas(state, res, res);
    }
    if let Some(preset) = pending_fill {
        let active_channel = state.texture_paint_brush.channel;
        with_session(|session| {
            session.history.record(&session.stack);
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.apply_procedural_fill(preset);
                session.stack.mark_dirty();
            }
            sync_active_channel_to_viewport(state, session, active_channel);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message(format!("Applied preset: {}", preset.label()));
    }
    if let Some(fmt) = pending_export_maps {
        trigger_pbr_map_export(state, fmt);
    }
    if pending_export_glb {
        trigger_glb_export(state);
    }
}
