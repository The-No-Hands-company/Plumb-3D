mod brush_palette;
mod manual;
mod overlays;
mod sculpt_input;
mod studio_tabs;
mod subtools;
mod ui;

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
        "Plumb Sculptor v2.67.0 — Digital Clay & Dynamic Topology"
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
        state.show_outliner = false;
        state.show_left_toolbar = true;
        state.welcome_hub.show_dialog = false;

        if open_path.is_none() {
            state.scene.nodes.clear();
            state.object_colors.clear();
            state.object_materials.clear();
            let (name, mesh) = match state.preferences.sculptor_default_primitive {
                SculptorPrimitive::ClaySphere => (
                    "DigitalClay",
                    geo_kernel::Primitives::create_clay_sphere(1.5, 4),
                ),
                SculptorPrimitive::PlumbBob => (
                    "PlumbBobClay",
                    geo_kernel::Primitives::create_plumb_bob_detailed(32),
                ),
            };
            let id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                name,
                core_math::Transform::IDENTITY,
                mesh,
            ));
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut application = App::with_delegate(Box::new(SculptorAppDelegate), parse_open_arg());
    event_loop.run_app(&mut application).unwrap();
}
