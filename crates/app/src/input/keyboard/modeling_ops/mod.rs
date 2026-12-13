//! Keyboard shortcuts for mesh modeling, bevel, extrude, and curve editing.

mod extrude_and_bevel;
mod mesh_and_curve_keys;

use crate::state::AppState;
use winit::keyboard::KeyCode;

pub fn handle_modeling_key(state: &mut AppState, key_code: KeyCode) -> bool {
    if let Some(handled) = extrude_and_bevel::handle_extrude_and_bevel_key(state, key_code) {
        return handled;
    }
    mesh_and_curve_keys::handle_mesh_and_curve_key(state, key_code)
}
