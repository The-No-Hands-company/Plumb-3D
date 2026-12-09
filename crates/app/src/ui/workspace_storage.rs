//! Persistent workspace layout storage, dock presets, and full UI customization snapshots.

use crate::state::AppState;
use crate::types::{InspectorTab, InteractionMode, PanelSide};
use crate::ui::docking::DockTab;
use crate::ui::theme::{apply_theme, ThemePreset};
use egui_dock::{DockState, NodeIndex};
use render_viewport::ViewportShadingMode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Built-in Free-Form Docking arrangements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockPreset {
    Classic,
    LeftHanded,
    DualUv,
    NodeStudio,
    Minimal,
}

impl DockPreset {
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::LeftHanded,
        Self::DualUv,
        Self::NodeStudio,
        Self::Minimal,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Classic => "Classic DCC",
            Self::LeftHanded => "Left-Handed",
            Self::DualUv => "Dual 3D + UV",
            Self::NodeStudio => "Node Studio",
            Self::Minimal => "Minimal Canvas",
        }
    }
}

/// Complete serialized snapshot of a customized UI workspace layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedWorkspaceLayout {
    pub name: String,
    pub theme: ThemePreset,
    pub docking_enabled: bool,
    pub dock_state: Option<DockState<DockTab>>,
    pub interaction_mode: InteractionMode,
    pub shading_name: String,
    pub show_outliner: bool,
    pub show_inspector: bool,
    pub show_left_toolbar: bool,
    pub show_viewport_hud: bool,
    pub show_status_bar: bool,
    pub show_uv_editor: bool,
    pub show_node_editor: bool,
    pub timeline_expanded: bool,
    pub show_wireframe: bool,
    pub inspector_tab: InspectorTab,
    pub outliner_side: PanelSide,
    pub inspector_side: PanelSide,
}

/// On-disk workspace store persisted at `~/.config/plumb3d/workspaces.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceStore {
    pub default_layout: Option<String>,
    pub layouts: Vec<SavedWorkspaceLayout>,
}

fn shading_to_str(mode: ViewportShadingMode) -> &'static str {
    match mode {
        ViewportShadingMode::Studio => "Studio",
        ViewportShadingMode::MatCapRedWax => "MatCapRedWax",
        ViewportShadingMode::MatCapClay => "MatCapClay",
        ViewportShadingMode::MatCapChrome => "MatCapChrome",
        ViewportShadingMode::MatCapCustom => "MatCapCustom",
        ViewportShadingMode::NormalInspection => "NormalInspection",
        ViewportShadingMode::Zebra => "Zebra",
        ViewportShadingMode::GaussianCurvature => "GaussianCurvature",
        ViewportShadingMode::MeanCurvature => "MeanCurvature",
        ViewportShadingMode::Pbr => "Pbr",
        ViewportShadingMode::Rendered => "Rendered",
    }
}

fn str_to_shading(s: &str) -> ViewportShadingMode {
    match s {
        "MatCapRedWax" => ViewportShadingMode::MatCapRedWax,
        "MatCapClay" => ViewportShadingMode::MatCapClay,
        "MatCapChrome" => ViewportShadingMode::MatCapChrome,
        "MatCapCustom" => ViewportShadingMode::MatCapCustom,
        "NormalInspection" => ViewportShadingMode::NormalInspection,
        "Zebra" => ViewportShadingMode::Zebra,
        "GaussianCurvature" => ViewportShadingMode::GaussianCurvature,
        "MeanCurvature" => ViewportShadingMode::MeanCurvature,
        "Pbr" => ViewportShadingMode::Pbr,
        "Rendered" => ViewportShadingMode::Rendered,
        _ => ViewportShadingMode::Studio,
    }
}

pub fn store_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/plumb3d/workspaces.json"))
}

impl WorkspaceStore {
    pub fn load_from_disk() -> Self {
        let Some(path) = store_path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_to_disk(&self) {
        let Some(path) = store_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

pub fn build_dock_state(preset: DockPreset) -> DockState<DockTab> {
    let mut ds = DockState::new(vec![DockTab::Viewport]);
    match preset {
        DockPreset::Classic => {
            let [_l, center] = ds.main_surface_mut().split_left(
                NodeIndex::root(),
                0.19,
                vec![DockTab::Outliner, DockTab::History],
            );
            let [center_pane, _r] = ds.main_surface_mut().split_right(
                center,
                0.76,
                vec![DockTab::Inspector],
            );
            ds.main_surface_mut().split_below(
                center_pane,
                0.72,
                vec![DockTab::NodeEditor, DockTab::UvEditor, DockTab::ScriptConsole],
            );
        }
        DockPreset::LeftHanded => {
            let [_l, center] = ds.main_surface_mut().split_left(
                NodeIndex::root(),
                0.24,
                vec![DockTab::Inspector],
            );
            ds.main_surface_mut().split_right(
                center,
                0.78,
                vec![DockTab::Outliner, DockTab::History],
            );
        }
        DockPreset::DualUv => {
            let [left, _right] = ds.main_surface_mut().split_right(
                NodeIndex::root(),
                0.55,
                vec![DockTab::UvEditor, DockTab::Inspector],
            );
            ds.main_surface_mut().split_left(
                left,
                0.24,
                vec![DockTab::Outliner],
            );
        }
        DockPreset::NodeStudio => {
            let [top, _bottom] = ds.main_surface_mut().split_below(
                NodeIndex::root(),
                0.55,
                vec![DockTab::NodeEditor, DockTab::ScriptConsole, DockTab::Timeline],
            );
            ds.main_surface_mut().split_right(
                top,
                0.76,
                vec![DockTab::Inspector, DockTab::Outliner],
            );
        }
        DockPreset::Minimal => {}
    }
    ds
}

pub fn apply_dock_preset(state: &mut AppState, preset: DockPreset) {
    state.docking_state.dock_state = build_dock_state(preset);
    state.docking_state.is_enabled = true;
}

pub fn capture_layout(state: &AppState, name: String) -> SavedWorkspaceLayout {
    let dock_state = serde_json::to_value(&state.docking_state.dock_state)
        .ok()
        .and_then(|v| serde_json::from_value::<DockState<DockTab>>(v).ok());
    SavedWorkspaceLayout {
        name,
        theme: state.current_theme,
        docking_enabled: state.docking_state.is_enabled,
        dock_state,
        interaction_mode: state.interaction_mode,
        shading_name: shading_to_str(state.viewport_shading).to_string(),
        show_outliner: state.show_outliner,
        show_inspector: state.show_inspector,
        show_left_toolbar: state.show_left_toolbar,
        show_viewport_hud: state.show_viewport_hud,
        show_status_bar: state.show_status_bar,
        show_uv_editor: state.show_uv_editor,
        show_node_editor: state.show_node_editor,
        timeline_expanded: state.timeline_expanded,
        show_wireframe: state.show_wireframe,
        inspector_tab: state.inspector_tab,
        outliner_side: state.outliner_side,
        inspector_side: state.inspector_side,
    }
}

pub fn apply_saved_layout(state: &mut AppState, layout: &SavedWorkspaceLayout) {
    state.current_theme = layout.theme;
    apply_theme(&state.egui_ctx, layout.theme);
    state.docking_state.is_enabled = layout.docking_enabled;
    if let Some(ref ds) = layout.dock_state {
        state.docking_state.dock_state = ds.clone();
    }
    state.interaction_mode = layout.interaction_mode;
    state.viewport_shading = str_to_shading(&layout.shading_name);
    state.show_outliner = layout.show_outliner;
    state.show_inspector = layout.show_inspector;
    state.show_left_toolbar = layout.show_left_toolbar;
    state.show_viewport_hud = layout.show_viewport_hud;
    state.show_status_bar = layout.show_status_bar;
    state.show_uv_editor = layout.show_uv_editor;
    state.show_node_editor = layout.show_node_editor;
    state.timeline_expanded = layout.timeline_expanded;
    state.show_wireframe = layout.show_wireframe;
    state.inspector_tab = layout.inspector_tab;
    state.outliner_side = layout.outliner_side;
    state.inspector_side = layout.inspector_side;
}

pub fn save_current_layout(state: &mut AppState, name: String, set_default: bool) {
    let snap = capture_layout(state, name.clone());
    if let Some(existing) = state.workspace_store.layouts.iter_mut().find(|l| l.name == name) {
        *existing = snap;
    } else {
        state.workspace_store.layouts.push(snap);
    }
    if set_default {
        state.workspace_store.default_layout = Some(name);
    }
    state.workspace_store.save_to_disk();
}

pub fn load_default_startup_layout(state: &mut AppState) {
    let store = WorkspaceStore::load_from_disk();
    if let Some(ref def_name) = store.default_layout {
        if let Some(layout) = store.layouts.iter().find(|l| &l.name == def_name).cloned() {
            apply_saved_layout(state, &layout);
        }
    }
    state.workspace_store = store;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dock_presets_build_cleanly() {
        for preset in DockPreset::ALL {
            assert!(!preset.label().is_empty());
            let ds = build_dock_state(preset);
            assert!(ds.main_surface().len() >= 1);
        }
    }

    #[test]
    fn test_saved_layout_json_roundtrip() {
        let layout = SavedWorkspaceLayout {
            name: "MyLayout".into(),
            theme: ThemePreset::BlenderDark,
            docking_enabled: true,
            dock_state: None,
            interaction_mode: InteractionMode::Edit,
            shading_name: "Pbr".into(),
            show_outliner: true,
            show_inspector: true,
            show_left_toolbar: false,
            show_viewport_hud: false,
            show_status_bar: true,
            show_uv_editor: true,
            show_node_editor: false,
            timeline_expanded: false,
            show_wireframe: true,
            inspector_tab: InspectorTab::Modifiers,
            outliner_side: PanelSide::Right,
            inspector_side: PanelSide::Left,
        };
        let store = WorkspaceStore {
            default_layout: Some("MyLayout".into()),
            layouts: vec![layout],
        };
        let json = serde_json::to_string(&store).unwrap();
        let decoded: WorkspaceStore = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.default_layout.as_deref(), Some("MyLayout"));
        assert_eq!(decoded.layouts.len(), 1);
        assert_eq!(decoded.layouts[0].outliner_side, PanelSide::Right);
        assert!(decoded.layouts[0].docking_enabled);
    }
}
