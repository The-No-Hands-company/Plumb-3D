//! Keyboard Shortcuts for Digital Sculpting Mode

use winit::keyboard::KeyCode;

use app::state::AppState;
use app::types::*;

pub fn handle_sculpt_key(state: &mut AppState, key_code: KeyCode) -> bool {
    if key_code == KeyCode::Tab && !state.shift_pressed {
        state.interaction_mode = if state.interaction_mode == InteractionMode::Sculpt {
            state.is_sculpting = false;
            state.set_status_message("Orbit Mode (Free Camera) [Tab]");
            InteractionMode::Object
        } else {
            state.set_status_message("Sculpt Mode [Tab]");
            InteractionMode::Sculpt
        };
        state.window.request_redraw();
        return true;
    }

    if state.interaction_mode != InteractionMode::Sculpt {
        return false;
    }

    match key_code {
        // Spacebar: Instant Quick Radial HUD
        KeyCode::Space => {
            state.sculpt_radial_hud_active = !state.sculpt_radial_hud_active;
            if state.sculpt_radial_hud_active {
                state.sculpt_radial_hud_pos = state.last_mouse_pos.unwrap_or((
                    state.surface_config.width as f64 * 0.5,
                    state.surface_config.height as f64 * 0.5,
                ));
            }
            state.window.request_redraw();
            true
        }
        KeyCode::Escape if state.sculpt_radial_hud_active => {
            state.sculpt_radial_hud_active = false;
            state.window.request_redraw();
            true
        }
        // Alt+F / Alt+Shift+F: On-Canvas Modal Radius / Strength Resize
        KeyCode::KeyF if state.alt_pressed => {
            crate::sculpt_stroke_mode::trigger_modal_resize(state, state.shift_pressed);
            state.window.request_redraw();
            true
        }
        // Multiresolution Navigation (PgUp/PgDn + Ctrl/Shift+D) & Draw Brush
        KeyCode::PageUp => {
            crate::overlays::sculpt_multires_hud::multires_step_up(state);
            true
        }
        KeyCode::PageDown => {
            crate::overlays::sculpt_multires_hud::multires_step_down(state);
            true
        }
        KeyCode::KeyY => {
            state.sculpt_transpose_active = !state.sculpt_transpose_active;
            state.set_status_message(if state.sculpt_transpose_active {
                "Transpose Gizmo: ON (Mask-Weighted Move/Rotate/Scale) [Y]"
            } else {
                "Transpose Gizmo: OFF [Y]"
            });
            state.window.request_redraw();
            true
        }
        KeyCode::KeyD => {
            if state.ctrl_pressed {
                crate::overlays::sculpt_multires_hud::multires_subdivide(state);
                true
            } else if state.shift_pressed {
                crate::overlays::sculpt_multires_hud::multires_step_down(state);
                true
            } else if state.sculpt_multires_levels.len() > 1
                && state.sculpt_multires_level < state.sculpt_multires_levels.len()
            {
                crate::overlays::sculpt_multires_hud::multires_step_up(state);
                true
            } else {
                state.sculpt_settings.brush = geo_kernel::SculptBrush::Draw;
                state.set_status_message("Brush: Draw [D]");
                state.window.request_redraw();
                true
            }
        }
        // LazyMouse Leash Stabilizer Toggle (Shift+L)
        KeyCode::KeyL if state.shift_pressed => {
            state.sculpt_lazy_mouse.enabled = !state.sculpt_lazy_mouse.enabled;
            state.set_status_message(if state.sculpt_lazy_mouse.enabled {
                format!(
                    "LazyMouse Leash: ON (Radius: {:.2}) [Shift+L]",
                    state.sculpt_lazy_mouse.radius
                )
            } else {
                "LazyMouse Leash: OFF [Shift+L]".to_string()
            });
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
            if state.shift_pressed {
                state.sculpt_show_facesets = !state.sculpt_show_facesets;
                state.set_status_message(if state.sculpt_show_facesets {
                    "Face Sets (Polygroups) Overlay: ON [Shift+F]"
                } else {
                    "Face Sets (Polygroups) Overlay: OFF [Shift+F]"
                });
                state.window.request_redraw();
                true
            } else {
                state.sculpt_settings.brush = geo_kernel::SculptBrush::Flatten;
                state.set_status_message("Brush: Flatten [F]");
                state.window.request_redraw();
                true
            }
        }
        KeyCode::KeyS => {
            if state.shift_pressed {
                state.sculpt_stencil_enabled = !state.sculpt_stencil_enabled;
                state.set_status_message(if state.sculpt_stencil_enabled {
                    "Stencil Projection: ON [Shift+S]"
                } else {
                    "Stencil Projection: OFF [Shift+S]"
                });
                state.window.request_redraw();
                true
            } else {
                state.sculpt_settings.brush = geo_kernel::SculptBrush::Scrape;
                state.set_status_message("Brush: Scrape [S]");
                state.window.request_redraw();
                true
            }
        }
        KeyCode::KeyW if state.ctrl_pressed => {
            crate::overlays::sculpt_facesets_overlay::create_faceset_from_mask(state);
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
            if state.alt_pressed {
                crate::overlays::sculpt_facesets_overlay::clear_mask(state);
                true
            } else {
                state.sculpt_settings.brush = geo_kernel::SculptBrush::Mask;
                state.set_status_message("Brush: Mask [M]");
                state.window.request_redraw();
                true
            }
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

#[cfg(test)]
mod tests {
    #[test]
    fn test_sculpt_key_shortcuts_brush_mapping() {
        assert_eq!(geo_kernel::SculptBrush::Draw as u32, 0);
    }
}
