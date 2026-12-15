use app::state::AppState;
use app::ui::actions::{execute_ui_actions, UiActions};
use app::ui::theme::ThemeTokens;

use super::right_studio::draw_sculptor_right_studio;
use super::top_bar::draw_sculptor_top_bar;

/// Top-level Sculptor UI frame entry point invoked via `StudioAppDelegate`.
pub fn draw_sculptor_frame(state: &mut AppState) {
    let mut actions = UiActions::default();
    draw_sculptor_ui(state, &mut actions);
    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::preferences::draw_preferences_dialog(state);
    crate::manual::draw_sculptor_manual(state);
    execute_ui_actions(state, actions);
    crate::overlays::draw_sculptor_overlays(state);
    crate::sculpt_stroke_mode::draw_and_handle_modal_and_drag_rect(state);
    crate::sculpt_cursor_3d::draw_sculpt_3d_surface_cursor(state);
}

pub fn draw_sculptor_ui(state: &mut AppState, actions: &mut UiActions) {
    draw_sculptor_top_bar(state, actions);
    draw_sculptor_bottom_bar(state);
    draw_sculptor_right_studio(state, actions);
}


fn draw_sculptor_bottom_bar(state: &AppState) {
    let ctx = state.egui_ctx.clone();
    let tokens = ThemeTokens::from_preset(state.current_theme);
    egui::TopBottomPanel::bottom("sculptor_status_bar")
        .frame(tokens.header_frame())
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                let mode_lbl = if state.interaction_mode == app::types::InteractionMode::Sculpt {
                    "SCULPT"
                } else {
                    "ORBIT"
                };
                ui.label(
                    egui::RichText::new(format!(
                        "{}  |  Brush: {:?}  |  R: {:.2}  |  Str: {:.2}  |  DynTopo: {}  |  Tab: Sculpt/Orbit  |  Alt+Drag: Orbit  |  Space: Radial HUD",
                        mode_lbl,
                        state.sculpt_settings.brush,
                        state.sculpt_settings.radius,
                        state.sculpt_settings.strength,
                        if state.dyntopo.enabled { "ON" } else { "OFF" },
                    ))
                    .small()
                    .color(tokens.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{:.0} FPS", state.fps))
                            .small()
                            .color(tokens.text_muted),
                    );
                });
            });
        });
}
