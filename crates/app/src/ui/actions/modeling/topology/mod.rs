//! Mesh topology action dispatchers.

mod cut_and_bevel;
mod dissolve_and_shape;

use crate::state::AppState;
use crate::ui::UiActions;

pub fn handle_topology_actions(state: &mut AppState, actions: &mut UiActions) {
    cut_and_bevel::handle_cut_and_bevel_actions(state, actions);
    dissolve_and_shape::handle_dissolve_and_shape_actions(state, actions);
}
