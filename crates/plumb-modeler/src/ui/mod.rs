//! Modeler UI owned by `plumb-modeler`.

pub mod align_dialog;
pub mod collab_dialog;
pub mod command_palette;
pub mod context_menu;
pub mod inspector;
pub mod manual;
pub mod outliner;
pub mod top_menu;

use app::scripting::console::draw_script_console;
use app::state::AppState;
use app::ui::actions::{execute_ui_actions, UiActions};

/// Top-level Modeler UI frame entry point invoked via `StudioAppDelegate`.
pub fn draw_modeler_frame(state: &mut AppState) {
    let mut actions = UiActions::default();

    top_menu::draw_top_menu(state, &mut actions);
    if state.show_status_bar {
        app::ui::timeline::draw_status_bar(state);
    }

    if state.docking_state.is_enabled {
        if state.interaction_mode == app::types::InteractionMode::Sculpt {
            state.interaction_mode = app::types::InteractionMode::Object;
        }
        app::ui::docking::draw_dock_area(state, &mut actions);
    } else {
        app::ui::timeline::draw_timeline(state, &mut actions);
        outliner::draw_modeler_outliner(state, &mut actions);
        inspector::draw_modeler_inspector(state, &mut actions);
        app::ui::uv_editor::draw_uv_editor(state, &mut actions);
        app::ui::node_editor::draw_node_editor(state);
        draw_script_console(state);
    }

    align_dialog::draw_align_dialog(state, &mut actions);
    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::bake_dialog::draw_bake_dialog(state);
    app::ui::print_inspector::draw_print_inspector(state);
    collab_dialog::draw_collab_dialog(state);
    manual::draw_modeler_manual(state);
    context_menu::draw_modeler_context_menu(state, &mut actions);

    if state.preferences.show_viewport_hints {
        app::ui::viewport_hints::draw_viewport_hints(state);
    }
    command_palette::draw_modeler_command_palette(state, &mut actions);
    app::ui::history_panel::draw_history_window(state);
    app::ui::welcome_hub::draw_welcome_hub(state, &mut actions);
    app::ui::preferences::draw_preferences_dialog(state);

    app::ui::overlays::pie_menu_overlay::render(state, &mut actions);
    execute_ui_actions(state, actions);
    app::ui::overlays::draw_overlays(state);
}
