//! Application preferences state, keybinding persistence, and dialog UI.

mod dialog;
mod keybindings;

pub use dialog::{apply_ui_density, draw_preferences_dialog};
pub use keybindings::{
    default_keybindings, load_keybindings_from_disk, save_keybindings_to_disk, KeybindingEntry,
    PreferencesState, SculptorPrimitive,
};
