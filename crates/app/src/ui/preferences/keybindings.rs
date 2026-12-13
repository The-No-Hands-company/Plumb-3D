use crate::types::*;

/// Configurable keybinding definition with category, description, and conflict tracking.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeybindingEntry {
    pub action_id: String,
    pub category: String,
    pub description: String,
    pub key: String,
    pub default_key: String,
}

impl KeybindingEntry {
    pub fn new(action_id: &str, category: &str, description: &str, key: &str) -> Self {
        Self {
            action_id: action_id.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            key: key.to_string(),
            default_key: key.to_string(),
        }
    }
}

/// Returns the factory default keybinding map across all DCC operational domains.
pub fn default_keybindings() -> Vec<KeybindingEntry> {
    vec![
        // Modeling
        KeybindingEntry::new("model.extrude", "Modeling", "Extrude Region / Faces", "E"),
        KeybindingEntry::new("model.inset", "Modeling", "Inset Polygons", "I"),
        KeybindingEntry::new(
            "model.bevel",
            "Modeling",
            "Bevel Edges / Vertices",
            "Ctrl+B",
        ),
        KeybindingEntry::new("model.loop_cut", "Modeling", "Loop Cut and Slide", "Ctrl+R"),
        KeybindingEntry::new(
            "model.knife",
            "Modeling",
            "Interactive Knife Topology Cut",
            "K",
        ),
        KeybindingEntry::new(
            "model.delete",
            "Modeling",
            "Delete / Dissolve Sub-Elements",
            "X",
        ),
        KeybindingEntry::new("model.bridge", "Modeling", "Bridge Edge Loops", "Alt+B"),
        KeybindingEntry::new("model.subdivide", "Modeling", "Subdivide Selected", "W"),
        KeybindingEntry::new("model.numeric_transform", "Modeling", "Precision Numeric Transform", "G"),
        KeybindingEntry::new("model.measure", "CAD", "2-Point Measure Tape", "Shift+M"),
        KeybindingEntry::new("model.section_cut", "CAD", "Live Section Cut", "Alt+X"),
        // Navigation & Gizmo
        KeybindingEntry::new(
            "nav.translate",
            "Navigation",
            "Translate Manipulator Gizmo",
            "G",
        ),
        KeybindingEntry::new("nav.rotate", "Navigation", "Rotate Manipulator Gizmo", "R"),
        KeybindingEntry::new("nav.scale", "Navigation", "Scale Manipulator Gizmo", "S"),
        KeybindingEntry::new(
            "nav.frame_selected",
            "Navigation",
            "Frame / Focus Selected Object",
            "Numpad .",
        ),
        // Selection
        KeybindingEntry::new("select.box", "Selection", "Box Selection Mode", "B"),
        KeybindingEntry::new(
            "select.circle",
            "Selection",
            "Circle / Paint Selection Brush",
            "C",
        ),
        KeybindingEntry::new(
            "select.lasso",
            "Selection",
            "Lasso Selection Mode",
            "Shift+Space",
        ),
        KeybindingEntry::new(
            "select.invert",
            "Selection",
            "Invert Current Selection",
            "Ctrl+I",
        ),
        KeybindingEntry::new("select.all", "Selection", "Select / Deselect All", "A"),
        // General & Interface
        KeybindingEntry::new(
            "general.mode_toggle",
            "General",
            "Toggle Object / Edit Mode",
            "Tab",
        ),
        KeybindingEntry::new(
            "general.palette",
            "General",
            "Omnipresent Command Palette",
            "F3",
        ),
        KeybindingEntry::new(
            "general.help",
            "General",
            "In-Software Help Reference Manual",
            "F1",
        ),
        KeybindingEntry::new(
            "general.snap",
            "General",
            "Toggle Snapping to Grid/Vertices",
            "Shift+Tab",
        ),
        KeybindingEntry::new("general.undo", "General", "Undo Last Action", "Ctrl+Z"),
        KeybindingEntry::new("general.redo", "General", "Redo Action", "Ctrl+Y"),
        KeybindingEntry::new("general.save", "General", "Save Project File", "Ctrl+S"),
        KeybindingEntry::new(
            "general.render",
            "General",
            "Render Production Viewport",
            "F12",
        ),
    ]
}

/// Standard startup primitive for Plumb Sculptor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SculptorPrimitive {
    #[default]
    ClaySphere,
    PlumbBob,
}

/// Persistent preferences state for user customization and personal layout.
#[derive(Debug, Clone)]
pub struct PreferencesState {
    pub show_dialog: bool,
    pub active_tab: usize,
    pub ui_density: UiDensity,
    pub keymap_style: KeymapStyle,
    pub show_viewport_hints: bool,
    pub sculptor_default_primitive: SculptorPrimitive,
    pub undo_depth_limit: usize,
    pub custom_workspace_name: String,
    pub keybindings: Vec<KeybindingEntry>,
    pub keybinding_filter: String,
    pub editing_binding_idx: Option<usize>,
}

fn keybindings_path() -> std::path::PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".plumb3d").join("keybindings.json")
}

pub fn save_keybindings_to_disk(entries: &[KeybindingEntry]) -> Result<(), String> {
    let path = keybindings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(entries).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn load_keybindings_from_disk() -> Vec<KeybindingEntry> {
    let path = keybindings_path();
    if let Ok(json) = std::fs::read_to_string(&path) {
        if let Ok(entries) = serde_json::from_str::<Vec<KeybindingEntry>>(&json) {
            if !entries.is_empty() {
                return entries;
            }
        }
    }
    default_keybindings()
}

impl Default for PreferencesState {
    fn default() -> Self {
        Self {
            show_dialog: false,
            active_tab: 0,
            ui_density: UiDensity::Comfortable,
            keymap_style: KeymapStyle::PlumbStandard,
            show_viewport_hints: true,
            sculptor_default_primitive: SculptorPrimitive::ClaySphere,
            undo_depth_limit: 64,
            custom_workspace_name: String::new(),
            keybindings: load_keybindings_from_disk(),
            keybinding_filter: String::new(),
            editing_binding_idx: None,
        }
    }
}
