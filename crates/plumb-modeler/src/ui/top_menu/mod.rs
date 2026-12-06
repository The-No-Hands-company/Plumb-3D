pub mod menus_cad_tools;
pub mod menus_file_edit;
pub mod menus_high_poly;
pub mod menus_view;
pub mod quick_controls;
pub mod render_menu;

pub use menus_cad_tools::*;
pub use menus_file_edit::*;
pub use menus_high_poly::*;
pub use menus_view::*;
pub use quick_controls::*;
pub use render_menu::*;

use app::state::AppState;
use app::ui::actions::UiActions;

pub fn draw_top_menu(state: &mut AppState, actions: &mut UiActions) {
    let ctx = state.egui_ctx.clone();

    // 1. Application Main Menu Bar
    egui::TopBottomPanel::top("top_app_menu_bar").show(&ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("Search (F3)")
                    .on_hover_text("Open Omnipresent Command Palette (F3 / Ctrl+K)")
                    .clicked()
                {
                    state.command_palette.is_open = true;
                    state.command_palette.focus_requested = false;
                }
                if ui
                    .selectable_label(state.welcome_hub.show_dialog, "Welcome")
                    .on_hover_text("Open Welcome & Project Templates Hub (F2)")
                    .clicked()
                {
                    state.welcome_hub.show_dialog = !state.welcome_hub.show_dialog;
                }
                if ui
                    .selectable_label(state.show_help_dialog, "Help (F1)")
                    .on_hover_text("Open User Manual & Shortcuts (F1)")
                    .clicked()
                {
                    state.show_help_dialog = !state.show_help_dialog;
                }
                if ui
                    .button("Render (F12)")
                    .on_hover_text("Open Production Path Tracer")
                    .clicked()
                {
                    state.production_render.show_dialog = true;
                    app::ui::render_dialog::start_production_render(state);
                }

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    draw_file_menu(state, actions, ui);
                    draw_edit_menu(state, actions, ui);
                    draw_add_menu(state, actions, ui);
                    draw_high_poly_menu(state, ui);
                    if matches!(
                        state.app_profile,
                        app::types::AppProfile::Cad | app::types::AppProfile::CompleteSuite
                    ) {
                        draw_cad_tools_menu(state, actions, ui);
                    }
                    draw_render_menu(state, ui);
                    draw_window_menu(state, ui);
                    draw_help_menu(state, ui);

                    if state.app_profile != app::types::AppProfile::Sculptor {
                        ui.separator();
                        app::ui::workspaces::draw_workspace_bar(state, ui);
                    }
                });
            });
        });
    });

    // 2. Viewport Ribbon / Mode Header Bar (Plasticity / Blender 4.x Style)
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::TopBottomPanel::top("viewport_ribbon_header")
        .frame(tokens.header_frame())
        .show(&ctx, |ui| {
            draw_quick_controls(state, ui);
        });
}
