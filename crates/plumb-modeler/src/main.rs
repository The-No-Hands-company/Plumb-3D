mod game_export;
mod ui;

use std::path::PathBuf;

use app::state::AppState;
use app::types::{AppProfile, InspectorTab, InteractionMode};
use app::ui::workspace_storage::load_default_startup_layout;
use app::ui::workspaces::{apply_studio_domain, StudioDomain};
use app::{parse_open_arg, App, StudioAppDelegate};
use winit::event_loop::{ControlFlow, EventLoop};

struct ModelerAppDelegate;

impl StudioAppDelegate for ModelerAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb Modeler v1.186.0 — Polygon Mesh Modeling · SubD · UV & Geo-Nodes"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Modeler
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        ui::draw_modeler_frame
    }

    fn init_state(&self, state: &mut AppState, _open_path: Option<&PathBuf>) {
        apply_studio_domain(state, StudioDomain::HardSurfaceCad);
        state.interaction_mode = InteractionMode::Object;
        state.inspector_tab = InspectorTab::Transform;
        state.show_pro_inspector_tabs = false;
        state.show_viewport_hud = false;
        state.show_left_toolbar = true;
        state.welcome_hub.show_dialog = false;
        load_default_startup_layout(state);
    }
}

fn main() {
    env_logger::init();
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("Failed to create event loop: {err}");
            return;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut application = App::with_delegate(Box::new(ModelerAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}
