//! Modeler-Native Inspector wrapper (keeps Modeler focused on Object/Edit/Curve modes).

use app::state::AppState;
use app::types::InteractionMode;
use app::ui::actions::UiActions;

/// Renders Plumb Modeler's Property Inspector, keeping Modeler focused on Object/Edit/Curve modes.
pub fn draw_modeler_inspector(state: &mut AppState, actions: &mut UiActions) {
    if matches!(
        state.interaction_mode,
        InteractionMode::Sculpt | InteractionMode::Sketch
    ) {
        state.interaction_mode = InteractionMode::Object;
    }
    app::ui::inspector::draw_inspector(state, actions);
}
