//! Plumb Grease — 2D-in-3D Grease Pencil Sketching, Storyboarding & Animatics.

use std::path::PathBuf;

use app::state::AppState;
use app::types::{AppProfile, InteractionMode};
use app::{parse_open_arg, App, StudioAppDelegate};
use winit::event_loop::{ControlFlow, EventLoop};

pub const APP_ID: &str = "plumb-grease";
pub const APP_NAME: &str = "Plumb Grease";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_SUMMARY: &str = "2D-in-3D Grease Pencil Sketching, Storyboarding & Animatics";

struct GreaseAppDelegate;

impl StudioAppDelegate for GreaseAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb Grease v0.1.0 — 2D-in-3D Grease Pencil Sketching & Animatics"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Modeler
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        |state| {
            app::ui::overlays::draw_overlays(state);
        }
    }

    fn init_state(&self, state: &mut AppState, _open_path: Option<&PathBuf>) {
        state.interaction_mode = InteractionMode::Object;
        state.grease_annotate_active = true;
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
    let mut application = App::with_delegate(Box::new(GreaseAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grease_metadata() {
        assert_eq!(APP_ID, "plumb-grease");
        assert!(!APP_NAME.is_empty());
        assert!(!APP_SUMMARY.is_empty());
    }
}
