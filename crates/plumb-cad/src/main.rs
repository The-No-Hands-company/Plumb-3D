//! Plumb CAD — Standalone Parametric CAD, Assemblies, Drafting, FEA, CAM & Mold App.

mod cad_tools;
mod cad_workspace_hud;
mod top_bar;

use cad_tools::draw_cad_tools_window;
use top_bar::draw_cad_top_bar;
use std::path::PathBuf;

use app::state::{AppState, SketchFeatureOp, SketchSolidLink};
use app::types::{AppProfile, InspectorTab, InteractionMode};
use app::ui::actions::{execute_ui_actions, UiActions};
use app::ui::workspace_storage::load_default_startup_layout;
use app::ui::workspaces::{apply_workspace, WorkspaceTemplate};
use app::{parse_open_arg, App, StudioAppDelegate};
use core_math::{vec2, vec3, Transform};
use geo_kernel::{extrude_sketch, loft_sketches, Primitives, Sketch, UnitType, Workplane};
use graph_engine::SceneNode;
use winit::event_loop::{ControlFlow, EventLoop};

struct CadAppDelegate;

impl StudioAppDelegate for CadAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb CAD v1.196.0 — Categorized Solid Features · STEP Export · Parametric Parts"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Cad
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        draw_cad_frame
    }

    fn init_state(&self, state: &mut AppState, _open_path: Option<&PathBuf>) {
        apply_workspace(state, WorkspaceTemplate::CadPrecision);
        state.interaction_mode = InteractionMode::Object;
        state.inspector_tab = InspectorTab::DesignTable;
        state.show_pro_inspector_tabs = true;
        state.scene_unit = UnitType::Mm;
        state.grid_snap_size = 0.005;
        state.show_viewport_hud = false;
        state.show_left_toolbar = false;
        state.welcome_hub.show_dialog = false;
        load_default_startup_layout(state);
    }
}

fn spawn_cad_starter(state: &mut AppState, kind: u8) {
    match kind {
        0 => {
            let mut sk = Sketch::new("Bracket_Sketch", Workplane::xy());
            sk.add_rectangle(vec2(-1.2, -0.6), vec2(1.2, 0.6));
            if let Ok(mesh) = extrude_sketch(&sk, 0.4) {
                let sk_id = state.scene.add_node(SceneNode::new_sketch(
                    "Bracket_Sketch",
                    Transform::IDENTITY,
                    sk,
                ));
                let solid_id = state.scene.add_node(SceneNode::new_mesh(
                    "Flanged_Bracket",
                    Transform::IDENTITY,
                    mesh,
                ));
                state.sketch_solid_links.insert(
                    solid_id,
                    SketchSolidLink {
                        sketch_id: sk_id,
                        depth: 0.4,
                        op: SketchFeatureOp::Extrude,
                    },
                );
                state.selected_node = Some(solid_id);
                state.sync_gpu_meshes();
                state.set_status_message("Spawned Associative Flanged Bracket starter");
            }
        }
        1 => {
            let shank = Primitives::create_cylinder(0.25, 1.4, 16);
            let head = Primitives::create_cylinder(0.48, 0.35, 6);
            let mut t_head = Transform::IDENTITY;
            t_head.translation = vec3(0.0, 0.85, 0.0);
            let s_id = state.scene.add_node(SceneNode::new_mesh(
                "HexBolt_Shank",
                Transform::IDENTITY,
                shank,
            ));
            let _h_id = state
                .scene
                .add_node(SceneNode::new_mesh("HexBolt_Head", t_head, head));
            state.selected_node = Some(s_id);
            state.sync_gpu_meshes();
            state.set_status_message("Spawned Hex Bolt & Head Assembly");
        }
        _ => {
            let mut sa = Sketch::new("Duct_Base", Workplane::xy());
            sa.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
            let mut sb = Sketch::new(
                "Duct_Top",
                Workplane::from_point_and_normal(vec3(0.0, 0.0, 2.2), vec3(0.0, 0.0, 1.0)),
            );
            sb.add_rectangle(vec2(-0.55, -0.55), vec2(0.55, 0.55));
            if let Ok(mesh) = loft_sketches(&sa, &sb) {
                let sa_id = state
                    .scene
                    .add_node(SceneNode::new_sketch("Duct_Base", Transform::IDENTITY, sa));
                let sb_id = state
                    .scene
                    .add_node(SceneNode::new_sketch("Duct_Top", Transform::IDENTITY, sb));
                let solid_id = state.scene.add_node(SceneNode::new_mesh(
                    "Lofted_Transition_Duct",
                    Transform::IDENTITY,
                    mesh,
                ));
                state.sketch_solid_links.insert(
                    solid_id,
                    SketchSolidLink {
                        sketch_id: sa_id,
                        depth: 1.0,
                        op: SketchFeatureOp::Loft {
                            other_sketch_id: sb_id,
                        },
                    },
                );
                state.selected_node = Some(solid_id);
                state.sync_gpu_meshes();
                state.set_status_message("Spawned Associative Lofted Transition Duct");
            }
        }
    }
}

fn draw_cad_frame(state: &mut AppState) {
    let mut actions = UiActions::default();

    draw_cad_top_bar(state, &mut actions);
    if state.show_status_bar {
        app::ui::timeline::draw_status_bar(state);
    }

    if state.docking_state.is_enabled {
        app::ui::docking::draw_dock_area(state, &mut actions);
    } else {
        app::ui::outliner::draw_outliner(state, &mut actions);
        app::ui::inspector::draw_inspector(state, &mut actions);
    }

    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::help_dialog::draw_help_dialog(state);
    app::ui::print_inspector::draw_print_inspector(state);
    app::ui::history_panel::draw_history_window(state);
    app::ui::welcome_hub::draw_welcome_hub(state, &mut actions);
    app::ui::preferences::draw_preferences_dialog(state);
    draw_cad_tools_window(state);
    cad_workspace_hud::draw_cad_workspace_hud(state);

    execute_ui_actions(state, actions);
    app::ui::overlays::draw_overlays(state);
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
    let mut application = App::with_delegate(Box::new(CadAppDelegate), parse_open_arg());
    if let Err(err) = event_loop.run_app(&mut application) {
        eprintln!("Event loop error: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cad_delegate_profile() {
        let d = CadAppDelegate;
        assert_eq!(d.profile(), AppProfile::Cad);
        assert!(d.window_title().contains("Plumb CAD"));
    }
}
