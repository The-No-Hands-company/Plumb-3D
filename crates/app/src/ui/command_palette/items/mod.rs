use crate::types::InteractionMode;
mod modeling_core;
mod modeling_ext;

use crate::state::AppState;
use crate::ui::actions::UiActions;
use crate::ui::theme::ThemePreset;
use crate::ui::workspaces::WorkspaceTemplate;
use render_viewport::ViewportShadingMode;

#[derive(Clone, Copy)]
pub enum PaletteAction {
    TriggerAction(fn(&mut AppState, &mut UiActions)),
    SetWorkspace(WorkspaceTemplate),
    SetTheme(ThemePreset),
    SetInteractionMode(InteractionMode),
    SetShading(ViewportShadingMode),
    ToggleWireframe,
    ToggleGrid,
    ToggleMeasure,
    ToggleSnap,
    OpenWelcomeHub,
    OpenPreferences,
    OpenHelp(usize),
}

#[derive(Clone, Copy)]
pub struct PaletteItem {
    pub name: &'static str,
    pub category: &'static str,
    pub shortcut: &'static str,
    pub keywords: &'static [&'static str],
    pub action: PaletteAction,
}


pub use modeling_core::MODELING_COMMANDS;
pub use modeling_ext::MODELING_EXT_COMMANDS;

pub static COMMAND_LIST: std::sync::LazyLock<Vec<PaletteItem>> = std::sync::LazyLock::new(|| {
    let mut v = Vec::with_capacity(MODELING_COMMANDS.len() + MODELING_EXT_COMMANDS.len());
    v.extend_from_slice(MODELING_COMMANDS);
    v.extend_from_slice(MODELING_EXT_COMMANDS);
    v
});
