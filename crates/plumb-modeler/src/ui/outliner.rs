//! Modeler-Native Scene Outliner wrapper.

use app::state::AppState;
use app::ui::actions::UiActions;

/// Renders Plumb Modeler's Scene Outliner panel.
pub fn draw_modeler_outliner(state: &mut AppState, actions: &mut UiActions) {
    app::ui::outliner::draw_outliner(state, actions);
}
