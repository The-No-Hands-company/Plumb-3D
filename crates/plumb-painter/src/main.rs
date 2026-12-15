//! Plumb Painter — standalone 3D PBR texture painting studio app.

mod adjustments;
mod alpha_catalog;
mod brush_alphas;
mod brush_presets;
mod curve_stroke;
mod decal_catalog;
mod export;
mod filter_stack;
mod gpu_compositor;
mod gpu_sync;
mod high_to_low;
mod history;
mod layer_stack;
mod layered_export;
mod mask_stack;
mod material_brush;
mod material_catalog;
mod material_preview;
mod materialx_io;
mod mesh_maps;
mod node_material;
mod painter_state;
mod plmb_persistence;
mod procedural_fills;
mod procedural_ops;
mod reproject;
mod shader_fill;
mod shelf_state;
mod smart_masks;
mod smart_material;
mod smart_material_catalog;
mod stabilizer;
mod stencil;
mod stroke_3d;
mod tile_history;
mod triplanar;
mod udim_atlas_sync;
mod udim_set;
mod ui;
mod user_library;
mod weathering_brush;
mod world_brush;

use std::path::PathBuf;

use app::state::AppState;
use app::types::{AppProfile, InspectorTab, InteractionMode};
use app::{parse_open_arg, App, StudioAppDelegate};
use winit::event_loop::{ControlFlow, EventLoop};

struct PainterAppDelegate;

impl StudioAppDelegate for PainterAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb Painter v1.188.0 — MaterialX .mtlx · Multi-Layer EXR · Virtual UDIMs · Mat-ID Picker"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Modeler
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        ui::draw_painter_frame
    }

    fn init_state(&self, state: &mut AppState, open_path: Option<&PathBuf>) {
        state.interaction_mode = InteractionMode::TexturePaint;
        state.inspector_tab = InspectorTab::Materials;
        state.viewport_shading = render_viewport::ViewportShadingMode::Pbr;
        state.show_wireframe = false;
        state.show_outliner = false;
        state.show_left_toolbar = false;
        state.welcome_hub.show_dialog = false;

        if open_path.is_none() {
            ui::reset_painter_canvas(state);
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
    let mut application = App::with_delegate(Box::new(PainterAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}
