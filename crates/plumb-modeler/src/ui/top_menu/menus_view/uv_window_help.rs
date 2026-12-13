use app::state::AppState;
use app::types::*;
use app::ui::actions::UiActions;

#[allow(dead_code)]
pub fn draw_uv_menu(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.menu_button("UV", |ui| {
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Unwrap (Seams) (U)"),
            )
            .clicked()
        {
            actions.trigger_unwrap_seams = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Smart UV Project"),
            )
            .clicked()
        {
            actions.trigger_smart_uv_project = true;
            ui.close_menu();
        }
        ui.separator();
        let can_seam =
            state.interaction_mode == InteractionMode::Edit && !state.selected_edges.is_empty();
        if ui
            .add_enabled(can_seam, egui::Button::new("Mark Seam"))
            .clicked()
        {
            actions.trigger_mark_seam = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(can_seam, egui::Button::new("Clear Seam"))
            .clicked()
        {
            actions.trigger_clear_seam = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Clear All Seams"),
            )
            .clicked()
        {
            actions.trigger_clear_all_seams = true;
            ui.close_menu();
        }
        ui.separator();
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Planar Projection"),
            )
            .clicked()
        {
            actions.trigger_planar_uv = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Box / Cube Projection"),
            )
            .clicked()
        {
            actions.trigger_box_uv = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Cylindrical Projection"),
            )
            .clicked()
        {
            actions.trigger_cylindrical_uv = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Spherical Projection"),
            )
            .clicked()
        {
            actions.trigger_spherical_uv = true;
            ui.close_menu();
        }
        ui.separator();
        ui.checkbox(&mut state.show_uv_editor, "2D UV Editor Window");
    });
}

pub fn draw_window_menu(state: &mut AppState, ui: &mut egui::Ui) {
    ui.menu_button("Window", |ui| {
        if ui.button("Command Palette (F3)").clicked() {
            state.command_palette.is_open = true;
            state.command_palette.focus_requested = false;
            ui.close_menu();
        }
        if ui.button("Preferences (Ctrl+,)").clicked() {
            state.preferences.show_dialog = true;
            ui.close_menu();
        }
        ui.separator();
        ui.menu_button("Themes", |ui| {
            for preset in app::ui::theme::ThemePreset::ALL {
                let is_cur = state.current_theme == preset;
                if ui.selectable_label(is_cur, preset.name()).clicked() {
                    state.set_theme(preset);
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("Workspaces", |ui| {
            app::ui::workspaces::draw_workspace_bar(state, ui);
        });
        ui.separator();
        if state.app_profile != AppProfile::Sculptor {
            ui.checkbox(
                &mut state.docking_state.is_enabled,
                "Drag-and-Drop Docking Workspace",
            );
            ui.separator();
        }
        ui.checkbox(&mut state.show_outliner, "Scene Outliner");
        ui.checkbox(&mut state.show_inspector, "Properties Inspector");
        if state.app_profile != AppProfile::Sculptor {
            ui.checkbox(&mut state.show_left_toolbar, "Left Tool Strip");
        }
        ui.checkbox(&mut state.show_viewport_hud, "Scene Statistics HUD");
        if state.app_profile != AppProfile::Sculptor {
            ui.separator();
            ui.checkbox(&mut state.show_node_editor, "Geometry Nodes Canvas");
            ui.checkbox(&mut state.show_compositor, "Compositor");
            ui.checkbox(&mut state.show_uv_editor, "2D UV Editor Window");
            ui.checkbox(
                &mut state.show_script_console,
            "Multi-Engine Scripting Console",
        );
        ui.checkbox(
            &mut state.show_collab_dialog,
            "Live Collaboration Session (Figma for 3D)",
        );
            ui.checkbox(
                &mut state.xr_session.is_active,
                "OpenXR Spatial Computing (VR 6-DoF)",
            );
        }
        ui.checkbox(
            &mut state.production_render.show_dialog,
            "Production Render Result",
        );
        ui.checkbox(&mut state.bake_state.show_dialog, "PBR Texture Baker");
        ui.checkbox(
            &mut state.print_inspector.show_dialog,
            "3D Print Quality Inspector",
        );
        ui.checkbox(&mut state.show_help_dialog, "User Manual & Shortcuts (F1)");
    });
}

pub fn draw_help_menu(state: &mut AppState, ui: &mut egui::Ui) {
    ui.menu_button("Help", |ui| {
        if ui.button("Beginner Guide: Tombstone & Cross").clicked() {
            app::ui::welcome_hub::apply_project_template(
                state,
                app::ui::welcome_hub::ProjectTemplate::GraveyardTutorial,
            );
            ui.close_menu();
        }
        if ui.button("Lunar Night Sky Walkthrough").clicked() {
            app::scenes::build_lunar_night_sky_scene(state);
            ui.close_menu();
        }
        ui.separator();
        for (label, tab) in [
            ("User Manual & Shortcuts (F1)", 0),
            ("Beginner Tutorials", 1),
            ("Modeling & Modals Guide", 2),
            ("Geometry Nodes Guide", 3),
            ("Rhai Scripting API", 4),
            ("Path Tracer Rendering", 5),
            ("Scene Export & App Handoff", 6),
        ] {
            if ui.button(label).clicked() {
                state.show_help_dialog = true;
                state.help_dialog_tab = tab;
                ui.close_menu();
            }
        }
        ui.separator();
        if ui.button("About Plumb 3D").clicked() {
            state.show_help_dialog = true;
            state.help_dialog_tab = 7;
            ui.close_menu();
        }
    });
}
