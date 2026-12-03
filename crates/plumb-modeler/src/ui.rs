//! Modeler UI entry point owned by `plumb-modeler`.

use app::state::AppState;

/// Top-level Modeler UI frame entry point invoked via `StudioAppDelegate`.
pub fn draw_modeler_frame(state: &mut AppState) {
    app::ui::draw_ui(state);
}
