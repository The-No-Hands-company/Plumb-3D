//! Keyboard Shortcuts for Digital Sculpting Mode

use winit::keyboard::KeyCode;

use crate::state::AppState;
use crate::types::*;

pub fn handle_sculpt_key(state: &mut AppState, key_code: KeyCode) -> bool {
    if state.interaction_mode != InteractionMode::Sculpt {
        return false;
    }

    match key_code {
        KeyCode::KeyD => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Draw;
            state.set_status_message("Brush: Draw [D]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyC => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Clay;
            state.set_status_message("Brush: Clay [C]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyB => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::ClayBuildup;
            state.set_status_message("Brush: Clay Buildup [B]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyI => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Inflate;
            state.set_status_message("Brush: Inflate [I]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyF => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Flatten;
            state.set_status_message("Brush: Flatten [F]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyS => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Scrape;
            state.set_status_message("Brush: Scrape [S]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyP => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Polish;
            state.set_status_message("Brush: Polish [P]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyG => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Grab;
            state.set_status_message("Brush: Grab [G]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyK => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::SnakeHook;
            state.set_status_message("Brush: Snake Hook [K]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyM => {
            state.sculpt_settings.brush = geo_kernel::SculptBrush::Mask;
            state.set_status_message("Brush: Mask [M]");
            state.window.request_redraw();
            true
        }
        KeyCode::KeyX => {
            state.sculpt_symmetry_x = !state.sculpt_symmetry_x;
            state.set_status_message(if state.sculpt_symmetry_x {
                "Symmetry X: ON"
            } else {
                "Symmetry X: OFF"
            });
            state.window.request_redraw();
            true
        }
        KeyCode::BracketLeft => {
            state.sculpt_settings.radius = (state.sculpt_settings.radius - 0.05).max(0.05);
            state.set_status_message(format!("Brush Radius: {:.2}", state.sculpt_settings.radius));
            state.window.request_redraw();
            true
        }
        KeyCode::BracketRight => {
            state.sculpt_settings.radius = (state.sculpt_settings.radius + 0.05).min(3.0);
            state.set_status_message(format!("Brush Radius: {:.2}", state.sculpt_settings.radius));
            state.window.request_redraw();
            true
        }
        KeyCode::Minus => {
            state.sculpt_settings.strength = (state.sculpt_settings.strength - 0.05).max(0.01);
            state.set_status_message(format!(
                "Brush Strength: {:.2}",
                state.sculpt_settings.strength
            ));
            state.window.request_redraw();
            true
        }
        KeyCode::Equal => {
            state.sculpt_settings.strength = (state.sculpt_settings.strength + 0.05).min(2.0);
            state.set_status_message(format!(
                "Brush Strength: {:.2}",
                state.sculpt_settings.strength
            ));
            state.window.request_redraw();
            true
        }
        _ => false,
    }
}
