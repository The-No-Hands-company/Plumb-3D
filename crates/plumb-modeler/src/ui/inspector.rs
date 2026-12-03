//! Modeler-Native Inspector wrapper (filters out Sculptor-only tabs).

use app::state::AppState;
use app::types::InteractionMode;
use app::ui::actions::UiActions;

/// Renders Plumb Modeler's Property & Engineering Inspector, keeping Modeler focused on Object/Edit/Sketch modes.
pub fn draw_modeler_inspector(state: &mut AppState, actions: &mut UiActions) {
    if state.interaction_mode == InteractionMode::Sculpt {
        state.interaction_mode = InteractionMode::Object;
    }
    app::ui::inspector::draw_inspector(state, actions);
}
