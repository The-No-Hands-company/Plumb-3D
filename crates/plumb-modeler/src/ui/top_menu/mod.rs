pub mod menus_file_edit;
pub mod menus_high_poly;
pub mod menus_view;
pub mod quick_controls;
pub mod render_menu;

pub use menus_file_edit::*;
pub use menus_high_poly::*;
pub use menus_view::*;
pub use quick_controls::*;
pub use render_menu::*;

use app::state::AppState;
use app::ui::actions::UiActions;
use crate::ui::high_poly_studio::{is_high_poly_studio_open, toggle_high_poly_studio};

pub fn draw_top_menu(state: &mut AppState, actions: &mut UiActions) {
    let ctx = state.egui_ctx.clone();

    // 1. Clean, Uncluttered Application Menu Bar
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
                    .selectable_label(is_high_poly_studio_open(), "Pipeline Studio")
                    .on_hover_text("Toggle High-Poly, Meshlet & Mandelbulb Pipeline Studio")
                    .clicked()
                {
                    toggle_high_poly_studio();
                }

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    draw_file_menu(state, actions, ui);
                    draw_edit_menu(state, actions, ui);
                    draw_add_menu(state, actions, ui);
                    draw_high_poly_menu(state, ui);
                    ui.menu_button("Workspace", |ui| {
                        app::ui::workspaces::draw_workspace_bar(state, ui);
                    });
                    draw_render_menu(state, ui);
                    draw_window_menu(state, ui);
                    draw_help_menu(state, ui);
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
