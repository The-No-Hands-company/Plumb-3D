//! Top application menu bar for Plumb CAD.

use app::state::AppState;
use app::types::{InspectorTab, InteractionMode};
use app::ui::actions::{handoff_to_app, UiActions};
use core_math::{vec2, Transform};
use geo_kernel::{Primitives, Sketch, Workplane};
use graph_engine::SceneNode;

use crate::spawn_cad_starter;
use super::ribbon::draw_cad_ribbon;
use super::solid_features_menu::draw_solid_features_menu;

pub(crate) fn draw_cad_top_bar(state: &mut AppState, actions: &mut UiActions) {
    let ctx = state.egui_ctx.clone();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);

    egui::TopBottomPanel::top("top_app_menu_bar").show(&ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .selectable_label(state.welcome_hub.show_dialog, "Welcome")
                    .on_hover_text("Open Welcome & Project Templates Hub (F2)")
                    .clicked()
                {
                    state.welcome_hub.show_dialog = !state.welcome_hub.show_dialog;
                }
                if ui
                    .selectable_label(state.show_help_dialog, "Help (F1)")
                    .on_hover_text("Open User Manual & Shortcuts (F1)")
                    .clicked()
                {
                    state.show_help_dialog = !state.show_help_dialog;
                }
                if ui
                    .button("Render (F12)")
                    .on_hover_text("Open Production Path Tracer")
                    .clicked()
                {
                    state.production_render.show_dialog = true;
                    app::ui::render_dialog::start_production_render(state);
                }
                ui.menu_button("Theme", |ui| {
                    for preset in app::ui::theme::ThemePreset::ALL {
                        if ui
                            .selectable_label(state.current_theme == preset, preset.name())
                            .clicked()
                        {
                            state.set_theme(preset);
                            ui.close_menu();
                        }
                    }
                });

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.menu_button("File", |ui| {
                    if ui.button("Open Project... (Ctrl+O)").clicked() {
                        actions.trigger_open_plmb = true;
                        ui.close_menu();
                    }
                    if ui.button("Save Project (Ctrl+S)").clicked() {
                        actions.export_plmb = true;
                        ui.close_menu();
                    }
                    if ui.button("Save Project As...").clicked() {
                        actions.export_plmb_as = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Import CAD / Mesh... (STEP, IGES, STL, OBJ)").clicked() {
                        actions.trigger_import_dialog = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export CAD STEP Solid (.step)").clicked() {
                        actions.export_step = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body STEP Assembly (.step)").clicked() {
                        actions.export_step_assembly = true;
                        ui.close_menu();
                    }
                    if ui.button("Export CAD IGES Solid (.igs)").clicked() {
                        actions.export_iges = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body IGES Assembly (.igs)").clicked() {
                        actions.export_iges_assembly = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body 3MF (.3mf)").clicked() {
                        actions.export_3mf = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Binary STL (.stl)").clicked() {
                        actions.export_stl = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Send to Plumb Modeler...").clicked() {
                        handoff_to_app(state, "plumb-modeler");
                        ui.close_menu();
                    }
                    if ui.button("Send to Plumb Sculptor...").clicked() {
                        handoff_to_app(state, "plumb-sculptor");
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo (Ctrl+Z)").clicked() {
                        actions.trigger_undo = true;
                        ui.close_menu();
                    }
                    if ui.button("Redo (Ctrl+Y)").clicked() {
                        actions.trigger_redo = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Duplicate Selected (Shift+D)").clicked() {
                        actions.trigger_duplicate_node = true;
                        ui.close_menu();
                    }
                    if ui.button("Delete Selected (Del)").clicked() {
                        actions.delete_selected = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...").clicked() {
                        state.preferences.show_dialog = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Add", |ui| {
                    if ui.button("2D Parametric Sketch").clicked() {
                        let mut sk = Sketch::new("CAD_Sketch", Workplane::xy());
                        sk.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
                        let id = state.scene.add_node(SceneNode::new_sketch(
                            "CAD_Sketch",
                            Transform::IDENTITY,
                            sk,
                        ));
                        state.selected_node = Some(id);
                        state.interaction_mode = InteractionMode::Sketch;
                        ui.close_menu();
                    }
                    if ui.button("3D Bezier Curve / Spline").clicked() {
                        actions.spawn_curve = Some(0);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Box / Block").clicked() {
                        actions.spawn_mesh = Some(("Cube", Primitives::create_cube(2.0)));
                        ui.close_menu();
                    }
                    if ui.button("Cylinder").clicked() {
                        actions.spawn_mesh = Some(("Cylinder", Primitives::create_cylinder(1.0, 2.5, 16)));
                        ui.close_menu();
                    }
                    if ui.button("Sphere").clicked() {
                        actions.spawn_mesh = Some(("Sphere", Primitives::create_uv_sphere(1.2, 16, 16)));
                        ui.close_menu();
                    }
                });

                draw_solid_features_menu(ui);

                ui.menu_button("CAD & Engineering", |ui| {
                    if ui.button("2D Parametric Sketcher (S)").clicked() {
                        state.interaction_mode = InteractionMode::Sketch;
                        ui.close_menu();
                    }
                    if ui.button("Design Table & Variables...").clicked() {
                        state.inspector_tab = InspectorTab::DesignTable;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Assemblies & Kinematic Mates...").clicked() {
                        state.inspector_tab = InspectorTab::Assembly;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("2D Orthographic Drafting...").clicked() {
                        state.inspector_tab = InspectorTab::Drafting;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Sheet Metal & Edge Flange...").clicked() {
                        state.inspector_tab = InspectorTab::SheetMetal;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Standard Parts & Gears...").clicked() {
                        state.inspector_tab = InspectorTab::Mechanical;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("FEA Structural Stress...").clicked() {
                        state.inspector_tab = InspectorTab::Fea;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("CAM 3-Axis Toolpaths & G-Code...").clicked() {
                        state.inspector_tab = InspectorTab::Cam;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Mold Draft & Parting Line...").clicked() {
                        state.inspector_tab = InspectorTab::Mold;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("CAD Quality Audit & Mass Props...").clicked() {
                        state.inspector_tab = InspectorTab::CadAudit;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button("Mechanical Quick-Starters", |ui| {
                        if ui.button("Flanged Bracket (Associative)").clicked() {
                            spawn_cad_starter(state, 0);
                            ui.close_menu();
                        }
                        if ui.button("Hex Bolt & Head Assembly").clicked() {
                            spawn_cad_starter(state, 1);
                            ui.close_menu();
                        }
                        if ui.button("Lofted Transition Duct").clicked() {
                            spawn_cad_starter(state, 2);
                            ui.close_menu();
                        }
                    });
                });

                ui.menu_button("Inspect & Measure", |ui| {
                    if ui.button("Toggle 2-Point Measure Tape").clicked() {
                        state.measure_tool.active = !state.measure_tool.active;
                        ui.close_menu();
                    }
                    if ui.button("Toggle Live CAD Section Cut").clicked() {
                        app::ui::overlays::measure_overlay::toggle_section_cut(state);
                        ui.close_menu();
                    }
                    if ui.button("3D Print Wall-Thickness Inspector...").clicked() {
                        state.print_inspector.show_dialog = !state.print_inspector.show_dialog;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut state.show_wireframe, "Wireframe Overlay");
                    ui.checkbox(&mut state.show_grid, "Engineering Grid");
                    ui.separator();
                    if ui.button("Front View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Front);
                        ui.close_menu();
                    }
                    if ui.button("Top View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Top);
                        ui.close_menu();
                    }
                    if ui.button("Right View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Right);
                        ui.close_menu();
                    }
                    if ui.button("Perspective / Isometric").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Isometric);
                        ui.close_menu();
                    }
                });

                ui.menu_button("Window", |ui| {
                    ui.checkbox(&mut state.show_outliner, "Outliner");
                    ui.checkbox(&mut state.show_inspector, "Engineering Inspector");
                    ui.checkbox(&mut state.show_viewport_hud, "Viewport HUD");
                    ui.checkbox(&mut state.show_left_toolbar, "Left Toolbar");
                    if ui.button("Preferences...").clicked() {
                        state.preferences.show_dialog = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("CAD Help & Shortcuts (F1)").clicked() {
                        state.show_help_dialog = true;
                        ui.close_menu();
                    }
                });
                });
            });
        });
    });

    draw_cad_ribbon(state, &ctx, &tokens);
}
