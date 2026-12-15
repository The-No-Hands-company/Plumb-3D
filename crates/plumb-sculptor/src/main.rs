mod brush_palette;
mod manual;
mod overlays;
mod painter_bridge;
mod sculpt_cursor_3d;
mod sculpt_input;
mod sculpt_stroke_mode;
mod studio_tabs;
mod subtools;
mod ui;
mod vdb_studio;

use std::path::PathBuf;

use app::state::AppState;
use app::types::{AppProfile, InspectorTab, InteractionMode};
use app::ui::preferences::SculptorPrimitive;
use app::ui::workspaces::{apply_studio_domain, StudioDomain};
use app::{parse_open_arg, App, StudioAppDelegate};
use winit::event_loop::{ControlFlow, EventLoop};

struct SculptorAppDelegate;

impl StudioAppDelegate for SculptorAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb Sculptor v1.194.0 — Incremental DynTopo Grid · Compact Multires · Alt+Click SubTool"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Sculptor
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        ui::draw_sculptor_frame
    }

    fn key_handler(&self) -> fn(&mut AppState, winit::keyboard::KeyCode) -> bool {
        sculpt_input::handle_sculpt_key
    }

    fn init_state(&self, state: &mut AppState, open_path: Option<&PathBuf>) {
        apply_studio_domain(state, StudioDomain::Sculpting);
        state.interaction_mode = InteractionMode::Sculpt;
        state.inspector_tab = InspectorTab::Tools;
        state.show_pro_inspector_tabs = false;
        state.viewport_shading = render_viewport::ViewportShadingMode::MatCapClay;
        state.show_wireframe = false;
        state.flat_shading = false;
        state.show_cavity = true;
        state.cavity_intensity = 0.55;
        state.vdb_sculpt_enabled = true;
        state.vdb_voxel_size = 0.14;
        state.show_outliner = false;
        state.show_left_toolbar = true;
        state.welcome_hub.show_dialog = false;

        if open_path.is_none() {
            let plumb_bob = matches!(
                state.preferences.sculptor_default_primitive,
                SculptorPrimitive::PlumbBob
            );
            ui::reset_sculpt_canvas(state, plumb_bob);
        }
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
    let mut application = App::with_delegate(Box::new(SculptorAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}
