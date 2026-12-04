//! Modal tool overlays (Knife, Loop Cut, Extrude, Bevel, Inset, Crease, Kitbash).

mod inset_crease;
mod knife_extrude;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    if knife_extrude::render(state, width, height) {
        return;
    }
    inset_crease::render(state, width, height);
}
