use crate::state::AppState;
use crate::types::*;
use render_viewport::ViewportShadingMode;

/// Studio focus domain in Plumb 3D suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudioDomain {
    /// Laser-focused CAD precision & hard-surface polygon modeling (Default flagship DCC)
    #[default]
    HardSurfaceCad,
    /// Kinematics, keyframing, timeline, constraints, and physics
    Animation,
    /// Digital sculpting canvas and vertex painting
    Sculpting,
    /// Complete suite showing all workspaces
    CompleteSuite,
}

impl StudioDomain {
    pub const ALL: [StudioDomain; 2] = [Self::HardSurfaceCad, Self::CompleteSuite];

    pub fn label(&self) -> &'static str {
        match self {
            Self::HardSurfaceCad => "Hard-Surface & CAD",
            Self::Animation => "Animation & Rigging (v3.0 Preview)",
            Self::Sculpting => "Digital Sculpting (v2.0)",
            Self::CompleteSuite => "Complete Suite",
        }
    }

    pub fn workspaces(&self) -> &'static [WorkspaceTemplate] {
        match self {
            Self::HardSurfaceCad => &[
                WorkspaceTemplate::HardSurface,
                WorkspaceTemplate::CadPrecision,
                WorkspaceTemplate::LookDev,
                WorkspaceTemplate::UvRetopo,
                WorkspaceTemplate::General,
                WorkspaceTemplate::Minimal,
            ],
            Self::Animation => &[WorkspaceTemplate::LookDev, WorkspaceTemplate::General],
            Self::Sculpting => &[
                WorkspaceTemplate::Sculpting,
                WorkspaceTemplate::LookDev,
                WorkspaceTemplate::General,
            ],
            Self::CompleteSuite => &WorkspaceTemplate::ALL,
        }
    }

    pub fn default_workspace(&self) -> WorkspaceTemplate {
        match self {
            Self::HardSurfaceCad => WorkspaceTemplate::HardSurface,
            Self::Animation => WorkspaceTemplate::General,
            Self::Sculpting => WorkspaceTemplate::Sculpting,
            Self::CompleteSuite => WorkspaceTemplate::HardSurface,
        }
    }
}

/// Applies a studio focus domain, activating matching workspaces and resetting non-domain state.
pub fn apply_studio_domain(state: &mut AppState, domain: StudioDomain) {
    state.studio_domain = domain;
    let allowed = domain.workspaces();
    if !allowed.contains(&state.current_workspace) {
        apply_workspace(state, domain.default_workspace());
    }
}

/// Predefined workflow workspace templates in Plumb 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkspaceTemplate {
    /// General DCC layout for scene composition and object transformation.
    #[default]
    General,
    /// High-efficiency polygon modeling with edge/face tools, modifiers, and wireframe.
    HardSurface,
    /// Engineering & CAD precision drafting with caliper overlays, grid snapping, and dimensions.
    CadPrecision,
    /// High-detail organic sculpting canvas with MatCap Clay and streamlined side panels.
    Sculpting,
    /// Side-by-side 2D UV island unwrap, seam pinning, and retopology.
    UvRetopo,
    /// Photorealistic material look development with PBR/Path Tracer and environment lighting.
    LookDev,
    /// Keyframe timeline, dope sheet, and F-curve graph animation layout.
    Animation,
    /// Clean viewport-focused layout with collapsible sidebars.
    Minimal,
}

impl WorkspaceTemplate {
    pub const ALL: [WorkspaceTemplate; 7] = [
        Self::General,
        Self::HardSurface,
        Self::CadPrecision,
        Self::Sculpting,
        Self::UvRetopo,
        Self::LookDev,
        Self::Minimal,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::General => "Layout",
            Self::HardSurface => "Hard-Surface",
            Self::CadPrecision => "CAD Precision",
            Self::Sculpting => "Sculpting",
            Self::UvRetopo => "UV & Retopo",
            Self::LookDev => "LookDev",
            Self::Animation => "Animation",
            Self::Minimal => "Minimal",
        }
    }

    pub fn tooltip(&self) -> &'static str {
        match self {
            Self::General => "General 3D scene composition and object layout",
            Self::HardSurface => "Polygon & sub-d modeling with edge/face tools and wireframe",
            Self::CadPrecision => {
                "Precision CAD drafting with grid snapping, dimensions, and calipers"
            }
            Self::Sculpting => {
                "Digital clay sculpting canvas (Generation 2: The Dedicated Sculptor)"
            }
            Self::UvRetopo => "Side-by-side UV unwrapping, seam tagging, and retopology",
            Self::LookDev => "Physically-based materials, lighting lookdev, and path tracing",
            Self::Animation => {
                "Keyframing, timeline transport, dope sheet (Decoupling for v3.0: The Animator)"
            }
            Self::Minimal => "Clean viewport-first canvas with side panels collapsed",
        }
    }
}

/// Applies a declarative workspace template to the active application state.
pub fn apply_workspace(state: &mut AppState, workspace: WorkspaceTemplate) {
    state.current_workspace = workspace;
    if state.inspector_tab == InspectorTab::Constraints
        || state.inspector_tab == InspectorTab::Physics
    {
        state.inspector_tab = InspectorTab::Transform;
    }
    match workspace {
        WorkspaceTemplate::General => {
            state.interaction_mode = InteractionMode::Object;
            state.viewport_shading = ViewportShadingMode::Studio;
            state.show_outliner = true;
            state.show_inspector = true;
            state.show_left_toolbar = true;
            state.show_viewport_hud = true;
            state.show_uv_editor = false;
            state.show_node_editor = false;
            state.timeline_expanded = false;
            state.inspector_tab = InspectorTab::Transform;
            state.measure_mode = false;
        }
        WorkspaceTemplate::HardSurface => {
            state.interaction_mode = InteractionMode::Edit;
            state.sub_element_level = SubElementLevel::Face;
            state.viewport_shading = ViewportShadingMode::Studio;
            state.show_wireframe = true;
            state.show_outliner = true;
            state.show_inspector = true;
            state.show_left_toolbar = true;
            state.show_uv_editor = false;
            state.show_node_editor = false;
            state.timeline_expanded = false;
            state.inspector_tab = InspectorTab::Modifiers;
            state.snap_enabled = true;
        }
        WorkspaceTemplate::CadPrecision => {
            state.interaction_mode = InteractionMode::Edit;
            state.sub_element_level = SubElementLevel::Vertex;
            state.viewport_shading = ViewportShadingMode::Studio;
            state.show_grid = true;
            state.show_wireframe = true;
            state.snap_enabled = true;
            state.snap_to_grid = true;
            state.measure_mode = true;
            state.show_outliner = true;
            state.show_inspector = true;
            state.show_left_toolbar = true;
            state.inspector_tab = InspectorTab::Transform;
        }
        WorkspaceTemplate::Sculpting => {
            state.interaction_mode = InteractionMode::Sculpt;
            state.viewport_shading = ViewportShadingMode::MatCapClay;
            state.show_wireframe = false;
            state.show_outliner = false;
            state.show_left_toolbar = true;
            state.show_inspector = true;
            state.inspector_tab = InspectorTab::Tools;
            state.show_uv_editor = false;
            state.show_node_editor = false;
            state.timeline_expanded = false;
        }
        WorkspaceTemplate::UvRetopo => {
            state.interaction_mode = InteractionMode::Edit;
            state.sub_element_level = SubElementLevel::Edge;
            state.viewport_shading = ViewportShadingMode::Studio;
            state.show_wireframe = true;
            state.show_uv_editor = true;
            state.show_outliner = false;
            state.show_inspector = true;
            state.show_node_editor = false;
            state.timeline_expanded = false;
        }
        WorkspaceTemplate::LookDev => {
            state.interaction_mode = InteractionMode::Object;
            state.viewport_shading = ViewportShadingMode::Pbr;
            state.show_cavity = true;
            state.show_wireframe = false;
            state.show_outliner = true;
            state.show_inspector = true;
            state.inspector_tab = InspectorTab::Materials;
            state.show_uv_editor = false;
            state.show_node_editor = false;
            state.timeline_expanded = false;
        }
        WorkspaceTemplate::Animation => {
            state.interaction_mode = InteractionMode::Object;
            state.viewport_shading = ViewportShadingMode::Studio;
            state.show_outliner = true;
            state.show_inspector = true;
            state.show_left_toolbar = true;
            state.inspector_tab = InspectorTab::Transform;
            state.timeline_expanded = false;
            state.show_uv_editor = false;
            state.show_node_editor = false;
        }
        WorkspaceTemplate::Minimal => {
            state.docking_state.is_enabled = false;
            state.show_outliner = false;
            state.show_inspector = false;
            state.show_left_toolbar = false;
            state.show_viewport_hud = false;
            state.show_uv_editor = false;
            state.show_node_editor = false;
            state.timeline_expanded = false;
        }
    }
}

/// User-defined personalized workspace snapshot.
#[derive(Debug, Clone)]
pub struct CustomWorkspace {
    pub name: String,
    pub interaction_mode: InteractionMode,
    pub shading: ViewportShadingMode,
    pub show_outliner: bool,
    pub show_inspector: bool,
    pub show_left_toolbar: bool,
    pub show_wireframe: bool,
    pub inspector_tab: InspectorTab,
}

pub fn apply_custom_workspace(state: &mut AppState, index: usize) {
    if let Some(ws) = state.custom_workspaces.get(index).cloned() {
        state.interaction_mode = ws.interaction_mode;
        state.viewport_shading = ws.shading;
        state.show_outliner = ws.show_outliner;
        state.show_inspector = ws.show_inspector;
        state.show_left_toolbar = ws.show_left_toolbar;
        state.show_wireframe = ws.show_wireframe;
        state.inspector_tab = ws.inspector_tab;
    }
}

/// Renders the one-click workspace template switcher pill bar.
pub fn draw_workspace_bar(state: &mut AppState, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if state.app_profile == AppProfile::CompleteSuite {
            egui::ComboBox::from_id_salt("studio_domain_selector")
                .selected_text(state.studio_domain.label())
                .show_ui(ui, |ui| {
                    for domain in StudioDomain::ALL {
                        if ui
                            .selectable_label(state.studio_domain == domain, domain.label())
                            .clicked()
                        {
                            apply_studio_domain(state, domain);
                        }
                    }
                });

            ui.separator();
        }

        for &template in state.studio_domain.workspaces() {
            if state.app_profile == AppProfile::Modeler
                && template == WorkspaceTemplate::CadPrecision
            {
                continue;
            }
            let is_active = state.current_workspace == template;
            let resp = ui.selectable_label(is_active, template.label());
            if resp.clicked() && !is_active {
                apply_workspace(state, template);
            }
            resp.on_hover_text(template.tooltip());
        }

        ui.separator();
        ui.toggle_value(&mut state.docking_state.is_enabled, "Free Dock")
            .on_hover_text("Free-Form Docking: drag, split & float any UI panel");
        if ui.small_button("Customize...").on_hover_text("Customize panel sides, dock presets & save preferred layout").clicked() {
            state.preferences.show_dialog = true;
            state.preferences.active_tab = 2;
        }

        if !state.workspace_store.layouts.is_empty() {
            ui.separator();
            let layouts = state.workspace_store.layouts.clone();
            for layout in &layouts {
                let is_def = state.workspace_store.default_layout.as_deref() == Some(&layout.name);
                let lbl = if is_def { format!("★ {}", layout.name) } else { layout.name.clone() };
                if ui.button(lbl).on_hover_text("Load saved workspace layout").clicked() {
                    crate::ui::workspace_storage::apply_saved_layout(state, layout);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_studio_domain_metadata() {
        assert_eq!(StudioDomain::ALL.len(), 2);
        for d in StudioDomain::ALL {
            assert!(!d.label().is_empty());
            assert!(!d.workspaces().is_empty());
        }
    }

    #[test]
    fn test_workspace_template_metadata() {
        assert_eq!(WorkspaceTemplate::ALL.len(), 7);
        for w in WorkspaceTemplate::ALL {
            assert!(!w.label().is_empty());
            assert!(!w.tooltip().is_empty());
        }
    }

    #[test]
    fn test_theme_presets_tokens() {
        use crate::ui::theme::{ThemePreset, ThemeTokens};
        assert_eq!(ThemePreset::ALL.len(), 5);
        for preset in ThemePreset::ALL {
            let tokens = ThemeTokens::from_preset(preset);
            assert!(!preset.name().is_empty());
            assert!(tokens.rounding >= 0.0);
            if preset == ThemePreset::PaperLight {
                assert!(!tokens.is_dark);
            } else {
                assert!(tokens.is_dark);
            }
        }
    }
}
