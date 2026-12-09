//! Plumb Compositor — Render-Pass Node Compositing, Color Grading & LookDev Studio.

use std::path::PathBuf;

use app::state::AppState;
use app::types::{AppProfile, InspectorTab, InteractionMode};
use app::ui::workspaces::{apply_studio_domain, StudioDomain};
use app::{parse_open_arg, App, StudioAppDelegate};
use render_viewport::ViewportShadingMode;
use winit::event_loop::{ControlFlow, EventLoop};

pub const APP_ID: &str = "plumb-compositor";
pub const APP_NAME: &str = "Plumb Compositor";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_SUMMARY: &str = "Render-Pass Node Compositing, Color Grading & LookDev";

struct CompositorAppDelegate;

impl StudioAppDelegate for CompositorAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb Compositor v0.1.0 — Render-Pass Node Compositing & LookDev"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Modeler
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        |state| {
            app::ui::shader_editor::draw_shader_editor(state);
            app::ui::render_dialog::draw_render_dialog(state);
            app::ui::overlays::draw_overlays(state);
        }
    }

    fn init_state(&self, state: &mut AppState, _open_path: Option<&PathBuf>) {
        apply_studio_domain(state, StudioDomain::CompleteSuite);
        state.interaction_mode = InteractionMode::Object;
        state.inspector_tab = InspectorTab::Materials;
        state.viewport_shading = ViewportShadingMode::Rendered;
        state.show_shader_editor = true;
        state.welcome_hub.show_dialog = false;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} v{}", APP_NAME, APP_VERSION);
        return;
    }

    env_logger::init();
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("Failed to create event loop: {err}");
            return;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut application = App::with_delegate(Box::new(CompositorAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compositor_metadata() {
        assert_eq!(APP_ID, "plumb-compositor");
        assert!(!APP_NAME.is_empty());
        assert!(!APP_SUMMARY.is_empty());
    }
}
