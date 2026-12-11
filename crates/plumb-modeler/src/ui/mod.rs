//! Modeler UI owned by `plumb-modeler`.

pub mod align_dialog;
pub mod collab_dialog;
pub mod command_palette;
pub mod context_menu;
pub mod high_poly_studio;
pub mod inspector;
pub mod manual;
pub mod outliner;
pub mod top_menu;

use app::scripting::console::draw_script_console;
use app::state::AppState;
use app::ui::actions::{execute_ui_actions, UiActions};

/// Top-level Modeler UI frame entry point invoked via `StudioAppDelegate`.
pub fn draw_modeler_frame(state: &mut AppState) {
    let mut actions = UiActions::default();

    top_menu::draw_top_menu(state, &mut actions);
    if state.show_status_bar {
        app::ui::timeline::draw_status_bar(state);
    }

    if matches!(
        state.interaction_mode,
        app::types::InteractionMode::Sculpt | app::types::InteractionMode::Sketch
    ) {
        state.interaction_mode = app::types::InteractionMode::Object;
    }

    if state.docking_state.is_enabled {
        app::ui::docking::draw_dock_area(state, &mut actions);
    } else {
        app::ui::timeline::draw_timeline(state, &mut actions);
        outliner::draw_modeler_outliner(state, &mut actions);
        inspector::draw_modeler_inspector(state, &mut actions);
        app::ui::uv_editor::draw_uv_editor(state, &mut actions);
        app::ui::node_editor::draw_node_editor(state);
        draw_script_console(state);
    }

    align_dialog::draw_align_dialog(state, &mut actions);
    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::bake_dialog::draw_bake_dialog(state);
    app::ui::shader_editor::draw_shader_editor(state);
    app::ui::compositor_editor::draw_compositor_editor(state);
    app::ui::asset_library::draw_asset_library(state);
    collab_dialog::draw_collab_dialog(state);
    manual::draw_modeler_manual(state);
    high_poly_studio::draw_high_poly_studio_window(state);
    context_menu::draw_modeler_context_menu(state, &mut actions);

    if state.preferences.show_viewport_hints {
        app::ui::viewport_hints::draw_viewport_hints(state);
    }
    command_palette::draw_modeler_command_palette(state, &mut actions);
    app::ui::history_panel::draw_history_window(state);
    app::ui::welcome_hub::draw_welcome_hub(state, &mut actions);
    app::ui::preferences::draw_preferences_dialog(state);

    app::ui::overlays::pie_menu_overlay::render(state, &mut actions);
    execute_ui_actions(state, actions);
    app::ui::overlays::draw_overlays(state);
}

#[cfg(test)]
mod tests {
    use core_math::{vec2, vec3};
    use geo_kernel::{
        export_scene_meshes_to_3mf, loft_sketches, sweep_sketch_along_points, Modifier, Primitives,
        Sketch, VdbBooleanModifier, VdbBooleanOp, Workplane,
    };

    #[test]
    fn test_modeler_cad_vdb_and_3mf_pipeline() {
        let mut sa = Sketch::new("Base", Workplane::xy());
        sa.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
        assert!(sa.offset_profile(0.2) > 0);
        assert!(sa.mirror_x() > 0);

        let mut sb = Sketch::new(
            "Top",
            Workplane::from_point_and_normal(vec3(0.0, 0.0, 3.0), vec3(0.0, 0.0, 1.0)),
        );
        sb.add_rectangle(vec2(-0.5, -0.5), vec2(0.5, 0.5));
        let lofted = loft_sketches(&sa, &sb).expect("loft succeeds");
        assert!(!lofted.faces.is_empty());

        let swept = sweep_sketch_along_points(
            &sb,
            &[vec3(0.0, 0.0, 0.0), vec3(0.0, 2.0, 0.0)],
        )
        .expect("sweep succeeds");
        assert!(!swept.faces.is_empty());

        let a = Primitives::create_cube(1.4);
        let b = Primitives::create_uv_sphere(0.8, 10, 10);
        let vdb_bool = VdbBooleanModifier::new(b.clone(), VdbBooleanOp::SmoothUnion, 0.16, 0.2);
        let merged = vdb_bool.apply(&a).expect("VdbBooleanModifier succeeds");
        assert!(!merged.faces.is_empty());

        let bytes = export_scene_meshes_to_3mf(&[
            ("PartA".into(), a, [0.8, 0.8, 0.8, 1.0]),
            ("PartB".into(), b, [0.2, 0.5, 0.9, 1.0]),
        ]);
        assert!(bytes.starts_with(b"PK\x03\x04"));
    }
}
