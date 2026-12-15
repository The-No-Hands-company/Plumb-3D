//! # app
//!
//! Orchestration crate combining window lifecycle management (`winit`), immediate mode GUI (`egui`),
//! interactive viewport modals, transactional undo/redo commands, Rhai scripting console, and render passes.
//!
//! ## Submodules
//! - [`commands`]: Undoable command implementations for modeling, scene hierarchy, materials, and painting.
//! - [`input`]: Mouse, keyboard, and viewport raycasting / picking event handlers.
//! - [`modals`]: Isolated state machines for interactive drag operations (Extrude, Bevel, Inset, Knife, LoopCut, Crease).
//! - [`render`]: wgpu rendering pass coordinator and egui overlay compositor.
//! - [`scripting`]: Embedded Rhai scripting runtime and live console window.
//! - [`state`]: Global [`AppState`] representing scene graph, active tool, selection, and viewport configurations.
//! - [`ui`]: Complete egui DCC interface (Top menu bar, ribbon header, outliner, inspector, UV editor, help manual, node editor).

pub mod autosave;
pub mod commands;
pub mod input;
pub mod live_pathtracer;
pub mod modals;
pub mod render;
pub mod scenes;
pub mod scripting;
pub mod state;
pub mod types;
pub mod ui;

pub use autosave::*;
pub use commands::*;
pub use input::*;
pub use live_pathtracer::*;
pub use render::*;
pub use scenes::*;
pub use scripting::*;
pub use state::*;
pub use types::*;
pub use ui::*;

use std::path::PathBuf;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

/// Parses `--open <path.plmb>` (or a positional `.plmb` argument) from process CLI arguments.
pub fn parse_open_arg() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--open" {
            return args.next().map(PathBuf::from);
        }
        if !arg.starts_with('-') && arg.ends_with(".plmb") {
            return Some(PathBuf::from(arg));
        }
    }
    None
}

/// App-specific lifecycle and UI delegate implemented by standalone binaries
/// (`plumb-sculptor`, `plumb-modeler`, etc.) so `app` acts as a shared runtime shell.
pub trait StudioAppDelegate {
    fn window_title(&self) -> &str;
    fn profile(&self) -> AppProfile;
    fn draw_ui(&self) -> fn(&mut AppState);
    fn key_handler(&self) -> fn(&mut AppState, winit::keyboard::KeyCode) -> bool {
        |_, _| false
    }
    fn init_state(&self, state: &mut AppState, open_path: Option<&PathBuf>);
}

pub struct App {
    state: Option<AppState>,
    profile: AppProfile,
    open_path: Option<PathBuf>,
    delegate: Option<Box<dyn StudioAppDelegate>>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self::with_profile(AppProfile::CompleteSuite, parse_open_arg())
    }

    pub fn with_profile(profile: AppProfile, open_path: Option<PathBuf>) -> Self {
        Self {
            state: None,
            profile,
            open_path,
            delegate: None,
        }
    }

    /// Creates an `App` driven by an external [`StudioAppDelegate`] from a dedicated app crate.
    pub fn with_delegate(
        delegate: Box<dyn StudioAppDelegate>,
        open_path: Option<PathBuf>,
    ) -> Self {
        let profile = delegate.profile();
        Self {
            state: None,
            profile,
            open_path,
            delegate: Some(delegate),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let title = if let Some(ref delegate) = self.delegate {
                delegate.window_title()
            } else {
                match self.profile {
                    AppProfile::Modeler => {
                        "Plumb Modeler v1.196.0 — Polygon Mesh Modeling · SubD · UV & Geo-Nodes"
                    }
                    AppProfile::Cad => {
                        "Plumb CAD v1.196.0 — Categorized Solid Features · STEP Export · Parametric Parts"
                    }
                    AppProfile::Sculptor => {
                        "Plumb Sculptor v1.196.0 — Incremental DynTopo Grid · Compact Multires · Alt+Click SubTool"
                    }
                    AppProfile::CompleteSuite => "Plumb 3D v1.196.0 — Complete 3D Creation Suite",
                }
            };
            let window_attributes = Window::default_attributes()
                .with_title(title)
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 800));

            let window = match event_loop.create_window(window_attributes) {
                Ok(w) => Arc::new(w),
                Err(err) => {
                    log::error!("Failed to create application window: {err}");
                    event_loop.exit();
                    return;
                }
            };
            let mut app_state = AppState::new(window);
            app_state.app_profile = self.profile;

            if let Some(ref delegate) = self.delegate {
                app_state.ui_drawer = delegate.draw_ui();
                app_state.key_handler = delegate.key_handler();
                delegate.init_state(&mut app_state, self.open_path.as_ref());
            } else {
                match self.profile {
                AppProfile::Modeler => {
                    crate::ui::workspaces::apply_studio_domain(
                        &mut app_state,
                        crate::ui::workspaces::StudioDomain::HardSurfaceCad,
                    );
                    app_state.interaction_mode = InteractionMode::Object;
                    app_state.inspector_tab = InspectorTab::Transform;
                    app_state.show_pro_inspector_tabs = false;
                    app_state.show_viewport_hud = false;
                    app_state.show_left_toolbar = true;
                    // Launched from Plumb Hub (or standalone): go straight to the live viewport.
                    app_state.welcome_hub.show_dialog = false;
                    crate::ui::workspace_storage::load_default_startup_layout(&mut app_state);
                }
                AppProfile::Cad => {
                    crate::ui::workspaces::apply_workspace(
                        &mut app_state,
                        crate::ui::workspaces::WorkspaceTemplate::CadPrecision,
                    );
                    app_state.interaction_mode = InteractionMode::Object;
                    app_state.inspector_tab = InspectorTab::DesignTable;
                    app_state.show_pro_inspector_tabs = true;
                    app_state.scene_unit = geo_kernel::UnitType::Mm;
                    app_state.grid_snap_size = 0.005;
                    app_state.welcome_hub.show_dialog = false;
                    crate::ui::workspace_storage::load_default_startup_layout(&mut app_state);
                }
                AppProfile::Sculptor => {
                    crate::ui::workspaces::apply_studio_domain(
                        &mut app_state,
                        crate::ui::workspaces::StudioDomain::Sculpting,
                    );
                    app_state.interaction_mode = InteractionMode::Sculpt;
                    app_state.inspector_tab = InspectorTab::Tools;
                    app_state.show_pro_inspector_tabs = false;
                    app_state.viewport_shading = render_viewport::ViewportShadingMode::MatCapClay;
                    app_state.show_wireframe = false;
                    app_state.show_outliner = false;
                    app_state.show_left_toolbar = true;
                    app_state.welcome_hub.show_dialog = false;
                    if self.open_path.is_none() {
                        app_state.scene.nodes.clear();
                        app_state.object_colors.clear();
                        app_state.object_materials.clear();
                        let (name, mesh) = match app_state.preferences.sculptor_default_primitive {
                            crate::ui::preferences::SculptorPrimitive::ClaySphere => (
                                "DigitalClay",
                                geo_kernel::Primitives::create_clay_sphere(1.5, 4),
                            ),
                            crate::ui::preferences::SculptorPrimitive::PlumbBob => (
                                "PlumbBobClay",
                                geo_kernel::Primitives::create_plumb_bob_detailed(32),
                            ),
                        };
                        let id = app_state.scene.add_node(graph_engine::SceneNode::new_mesh(
                            name,
                            core_math::Transform::IDENTITY,
                            mesh,
                        ));
                        app_state.selected_node = Some(id);
                        app_state.sync_gpu_meshes();
                    }
                }
                AppProfile::CompleteSuite => {
                    crate::ui::workspace_storage::load_default_startup_layout(&mut app_state);
                }
            }
            }

            if let Some(ref path) = self.open_path {
                crate::ui::actions::open_plmb_file(&mut app_state, path);
            }

            self.state = Some(app_state);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(s) => s,
            None => return,
        };

        let response = state.egui_state.on_window_event(&state.window, &event);
        if response.consumed {
            state.window.request_redraw();
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                state.autosave.mark_clean_exit();
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                state.resize(physical_size);
                state.window.request_redraw();
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        state: ElementState::Pressed,
                        physical_key: PhysicalKey::Code(key_code),
                        ..
                    },
                ..
            } => {
                input::handle_keyboard_input(state, key_code);
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                state.shift_pressed = modifiers.state().shift_key();
                state.ctrl_pressed = modifiers.state().control_key();
                state.alt_pressed = modifiers.state().alt_key();
            }
            WindowEvent::MouseInput {
                state: elem_state,
                button,
                ..
            } => {
                if !state.stylus_pressure_active {
                    state.stylus_pressure = 1.0;
                }
                input::handle_mouse_input(state, button, elem_state == ElementState::Pressed);
            }
            WindowEvent::Touch(touch) => {
                match touch.phase {
                    winit::event::TouchPhase::Started | winit::event::TouchPhase::Moved => {
                        if let Some(force) = touch.force {
                            let normalized = match force {
                                winit::event::Force::Normalized(v) => v as f32,
                                winit::event::Force::Calibrated {
                                    force,
                                    max_possible_force,
                                    ..
                                } => {
                                    if max_possible_force > 0.0 {
                                        (force / max_possible_force) as f32
                                    } else {
                                        force as f32
                                    }
                                }
                            };
                            state.stylus_pressure = normalized.clamp(0.05, 1.0);
                            state.stylus_pressure_active = true;
                        }
                    }
                    winit::event::TouchPhase::Ended | winit::event::TouchPhase::Cancelled => {
                        state.stylus_pressure_active = false;
                        state.stylus_pressure = 1.0;
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                input::handle_cursor_moved(state, position);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                input::handle_mouse_wheel(state, delta);
            }
            WindowEvent::RedrawRequested => {
                let mut autosave = std::mem::take(&mut state.autosave);
                autosave.update(state);
                state.autosave = autosave;
                state.render();
                state.window.request_redraw();
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Explicitly tear down AppState while event loop and native OS windowing connections are still active
        self.state.take();
    }
}
