use crate::state::AppState;
use crate::types::*;
use crate::ui::theme::ThemePreset;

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

/// Applies interface spacing and typography scale based on [`UiDensity`].
pub fn apply_ui_density(ctx: &egui::Context, density: UiDensity) {
    let mut style = (*ctx.style()).clone();
    match density {
        UiDensity::Compact => {
            style.spacing.item_spacing = egui::vec2(5.0, 3.0);
            style.spacing.button_padding = egui::vec2(6.0, 3.0);
            style.spacing.window_margin = egui::Margin::same(6.0);
        }
        UiDensity::Comfortable => {
            style.spacing.item_spacing = egui::vec2(8.0, 5.0);
            style.spacing.button_padding = egui::vec2(10.0, 5.0);
            style.spacing.window_margin = egui::Margin::same(10.0);
        }
    }
    ctx.set_style(style);
}

/// Draws the comprehensive Preferences & Customization modal dialog.
pub fn draw_preferences_dialog(state: &mut AppState) {
    if !state.preferences.show_dialog {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let mut close = false;

    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::Window::new("Plumb 3D -- Preferences & Customization")
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(640.0, 500.0))
        .collapsible(false)
        .resizable(false)
        .frame(tokens.floating_frame(&ctx, egui::Margin::same(14.0)))
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.preferences.active_tab, 0, "Interface & Density");
                ui.selectable_value(&mut state.preferences.active_tab, 1, "Keymap Navigation");
                ui.selectable_value(&mut state.preferences.active_tab, 2, "Workspaces");
                ui.selectable_value(&mut state.preferences.active_tab, 3, "System & Undo");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            match state.preferences.active_tab {
                0 => {
                    // Interface & Density Tab
                    ui.label(egui::RichText::new("UI Density & Screen Scaling").strong().size(13.0));
                    ui.horizontal(|ui| {
                        if ui.selectable_value(&mut state.preferences.ui_density, UiDensity::Comfortable, "Comfortable (Standard)").clicked() {
                            apply_ui_density(&state.egui_ctx, UiDensity::Comfortable);
                        }
                        if ui.selectable_value(&mut state.preferences.ui_density, UiDensity::Compact, "Compact (Power / Laptop)").clicked() {
                            apply_ui_density(&state.egui_ctx, UiDensity::Compact);
                        }
                    });
                    ui.label(egui::RichText::new("Compact mode tightens button margins to maximize 3D viewport canvas.").small().color(egui::Color32::GRAY));

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.label(egui::RichText::new("Theme Selection").strong().size(13.0));
                    for preset in ThemePreset::ALL {
                        let is_cur = state.current_theme == preset;
                        if ui.selectable_label(is_cur, preset.name()).clicked() {
                            state.set_theme(preset);
                        }
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.checkbox(&mut state.preferences.show_viewport_hints, "Show dynamic context action hints at viewport bottom");
                    ui.checkbox(&mut state.show_viewport_hud, "Show scene statistics HUD (Vertices, Edges, Faces)");
                }
                1 => {
                    // Keymap Navigation & Visual Editor Tab
                    ui.label(egui::RichText::new("Navigation Keymap Preset").strong().size(13.0));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut state.preferences.keymap_style, KeymapStyle::PlumbStandard, "Plumb Native");
                        ui.radio_value(&mut state.preferences.keymap_style, KeymapStyle::BlenderVeteran, "Blender Veteran");
                        ui.radio_value(&mut state.preferences.keymap_style, KeymapStyle::MayaStudio, "Maya Studio");
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // Conflict detection pass
                    let mut conflicts = std::collections::HashSet::new();
                    for i in 0..state.preferences.keybindings.len() {
                        let k1 = state.preferences.keybindings[i].key.trim().to_uppercase();
                        if k1.is_empty() {
                            continue;
                        }
                        for j in (i + 1)..state.preferences.keybindings.len() {
                            let k2 = state.preferences.keybindings[j].key.trim().to_uppercase();
                            if k1 == k2 {
                                conflicts.insert(i);
                                conflicts.insert(j);
                            }
                        }
                    }

                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Visual Hotkey Keymap Editor").strong().size(13.0));
                        if !conflicts.is_empty() {
                            ui.label(
                                egui::RichText::new(format!("⚠️ {} Key Conflicts Detected!", conflicts.len()))
                                    .color(egui::Color32::from_rgb(255, 120, 80))
                                    .strong(),
                            );
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Filter:");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.preferences.keybinding_filter)
                                .hint_text("Search action or key..."),
                        );
                        if ui.button("Clear").clicked() {
                            state.preferences.keybinding_filter.clear();
                        }
                        if ui.button("Reset All to Defaults").clicked() {
                            state.preferences.keybindings = default_keybindings();
                            let _ = save_keybindings_to_disk(&state.preferences.keybindings);
                        }
                        if ui.button("Save Keybindings").clicked() {
                            if save_keybindings_to_disk(&state.preferences.keybindings).is_ok() {
                                state.set_status_message("Saved custom keybindings to ~/.plumb3d/keybindings.json");
                            }
                        }
                    });

                    ui.add_space(6.0);

                    // Scrollable Table of Keybindings
                    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        let filter = state.preferences.keybinding_filter.trim().to_lowercase();
                        let mut reset_idx = None;

                        egui::Grid::new("visual_keymap_grid")
                            .num_columns(4)
                            .spacing([12.0, 6.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Category").strong().color(egui::Color32::GRAY));
                                ui.label(egui::RichText::new("Action / Description").strong().color(egui::Color32::GRAY));
                                ui.label(egui::RichText::new("Assigned Key").strong().color(egui::Color32::GRAY));
                                ui.label(egui::RichText::new("Reset").strong().color(egui::Color32::GRAY));
                                ui.end_row();

                                for (idx, entry) in state.preferences.keybindings.iter_mut().enumerate() {
                                    if !filter.is_empty()
                                        && !entry.description.to_lowercase().contains(&filter)
                                        && !entry.category.to_lowercase().contains(&filter)
                                        && !entry.key.to_lowercase().contains(&filter)
                                    {
                                        continue;
                                    }

                                    let has_conflict = conflicts.contains(&idx);

                                    ui.label(&entry.category);
                                    ui.label(&entry.description);

                                    // Shortcut field with conflict highlight
                                    ui.horizontal(|ui| {
                                        let text_edit = egui::TextEdit::singleline(&mut entry.key)
                                            .desired_width(90.0);
                                        if has_conflict {
                                            ui.add(text_edit.text_color(egui::Color32::from_rgb(255, 120, 80)));
                                            ui.label(egui::RichText::new("⚠️").small());
                                        } else {
                                            ui.add(text_edit);
                                        }
                                    });

                                    if ui.button("↺").on_hover_text("Reset this shortcut to default").clicked() {
                                        reset_idx = Some(idx);
                                    }
                                    ui.end_row();
                                }
                            });

                        if let Some(r_idx) = reset_idx {
                            state.preferences.keybindings[r_idx].key =
                                state.preferences.keybindings[r_idx].default_key.clone();
                        }
                    });
                }
                2 => {
                    // Workspaces & UI Customization Tab
                    ui.label(egui::RichText::new("Free-Form UI & Panel Placement").strong().size(13.0));
                    ui.checkbox(&mut state.docking_state.is_enabled, "Free-Form Docking Mode (drag, split & float any panel)");
                    ui.horizontal(|ui| {
                        ui.label("Dock Presets:");
                        for preset in crate::ui::workspace_storage::DockPreset::ALL {
                            if ui.small_button(preset.label()).clicked() {
                                crate::ui::workspace_storage::apply_dock_preset(state, preset);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Outliner Side:");
                        ui.selectable_value(&mut state.outliner_side, PanelSide::Left, "Left");
                        ui.selectable_value(&mut state.outliner_side, PanelSide::Right, "Right");
                        ui.separator();
                        ui.label("Inspector Side:");
                        ui.selectable_value(&mut state.inspector_side, PanelSide::Left, "Left");
                        ui.selectable_value(&mut state.inspector_side, PanelSide::Right, "Right");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut state.show_outliner, "Outliner");
                        ui.checkbox(&mut state.show_inspector, "Inspector");
                        ui.checkbox(&mut state.show_left_toolbar, "Toolbar");
                        ui.checkbox(&mut state.show_status_bar, "Status Bar");
                        ui.checkbox(&mut state.preferences.show_viewport_hints, "Hints");
                    });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    ui.label(egui::RichText::new("Save Preferred Workspace Layout (Persisted to Disk)").strong().size(12.0));
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut state.preferences.custom_workspace_name);
                        let trimmed = state.preferences.custom_workspace_name.trim().to_string();
                        if ui.button("Save Setup").clicked() && !trimmed.is_empty() {
                            crate::ui::workspace_storage::save_current_layout(state, trimmed, false);
                            state.preferences.custom_workspace_name.clear();
                        }
                        let trimmed_def = state.preferences.custom_workspace_name.trim().to_string();
                        if ui.button("Save as Startup Default").clicked() && !trimmed_def.is_empty() {
                            crate::ui::workspace_storage::save_current_layout(state, trimmed_def, true);
                            state.preferences.custom_workspace_name.clear();
                        }
                    });

                    ui.add_space(6.0);
                    if state.workspace_store.layouts.is_empty() {
                        ui.label(egui::RichText::new("No saved layouts yet. Customize panels above and click Save Setup.").color(egui::Color32::GRAY));
                    } else {
                        let layouts = state.workspace_store.layouts.clone();
                        let mut to_load = None;
                        let mut to_default = None;
                        let mut to_remove = None;
                        for (idx, layout) in layouts.iter().enumerate() {
                            let is_def = state.workspace_store.default_layout.as_deref() == Some(&layout.name);
                            ui.horizontal(|ui| {
                                ui.label(if is_def { format!("★ {} (Startup Default)", layout.name) } else { layout.name.clone() });
                                if ui.button("Load").clicked() { to_load = Some(layout.clone()); }
                                if !is_def && ui.button("Set Default").clicked() { to_default = Some(layout.name.clone()); }
                                if ui.button("Delete").clicked() { to_remove = Some(idx); }
                            });
                        }
                        if let Some(layout) = to_load {
                            crate::ui::workspace_storage::apply_saved_layout(state, &layout);
                        }
                        if let Some(def_name) = to_default {
                            state.workspace_store.default_layout = Some(def_name);
                            state.workspace_store.save_to_disk();
                        }
                        if let Some(del_idx) = to_remove {
                            let removed = state.workspace_store.layouts.remove(del_idx);
                            if state.workspace_store.default_layout.as_deref() == Some(&removed.name) {
                                state.workspace_store.default_layout = None;
                            }
                            state.workspace_store.save_to_disk();
                        }
                    }
                }
                _ => {
                    // System & Undo Tab
                    ui.label(egui::RichText::new("Undo & History Memory").strong().size(13.0));
                    ui.horizontal(|ui| {
                        ui.label("Max Undo Steps:");
                        ui.add(egui::Slider::new(&mut state.preferences.undo_depth_limit, 16..=256));
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.label(egui::RichText::new("Hardware & Rendering").strong().size(13.0));
                    ui.label("Device: pure safe Rust + wgpu / WebGPU".to_string());
                    ui.label(format!("Cached Meshes in VRAM: {}", state.gpu_mesh_cache.len()));
                    ui.label(format!("Target FPS: 60.0 (Current: {:.0} FPS)", state.fps));
                }
            }
        });

    if close {
        state.preferences.show_dialog = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preferences_defaults() {
        let p = PreferencesState::default();
        assert_eq!(p.ui_density, UiDensity::Comfortable);
        assert_eq!(p.keymap_style, KeymapStyle::PlumbStandard);
        assert!(p.show_viewport_hints);
        assert_eq!(p.undo_depth_limit, 64);
        assert!(!p.keybindings.is_empty());
    }

    #[test]
    fn test_visual_keymap_editor_and_conflict_detection() {
        let mut p = PreferencesState::default();
        let initial_count = p.keybindings.len();
        assert!(initial_count >= 15);

        // Intentionally create a duplicate keybinding to test conflict detection
        p.keybindings[0].key = "E".to_string();
        p.keybindings[1].key = "E".to_string();

        let mut conflicts = std::collections::HashSet::new();
        for i in 0..p.keybindings.len() {
            let k1 = p.keybindings[i].key.trim().to_uppercase();
            if k1.is_empty() {
                continue;
            }
            for j in (i + 1)..p.keybindings.len() {
                let k2 = p.keybindings[j].key.trim().to_uppercase();
                if k1 == k2 {
                    conflicts.insert(i);
                    conflicts.insert(j);
                }
            }
        }

        assert!(conflicts.contains(&0));
        assert!(conflicts.contains(&1));

        // Reset individual binding
        p.keybindings[1].key = p.keybindings[1].default_key.clone();
        assert_ne!(p.keybindings[1].key, "E");
    }
}
