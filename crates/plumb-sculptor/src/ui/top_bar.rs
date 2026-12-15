use geo_kernel::Primitives;
use graph_engine::{NodeData, SceneGraph, SceneNode};
use render_viewport::ViewportShadingMode;

use app::state::AppState;
use app::ui::actions::UiActions;
use app::ui::theme::{ThemePreset, ThemeTokens};


pub fn reset_sculpt_canvas(state: &mut AppState, plumb_bob: bool) {
    state.scene = SceneGraph::new();
    state.gpu_mesh_cache.clear();
    state.vdb_sculpt_grids.clear();
    state.object_colors.clear();
    state.object_materials.clear();

    let vs = state.vdb_voxel_size.clamp(0.03, 0.25);
    let (name, grid, mesh) = if plumb_bob {
        let base = Primitives::create_plumb_bob_detailed(32);
        if state.vdb_sculpt_enabled {
            let g = geo_kernel::openvdb::mesh_to_level_set(
                &base,
                geo_kernel::openvdb::LevelSetConfig {
                    voxel_size: vs,
                    half_width_voxels: 3.0,
                },
            );
            let m = g.extract_isosurface(0.0);
            ("PlumbBobClay", Some(g), m)
        } else {
            ("PlumbBobClay", None, base)
        }
    } else if state.vdb_sculpt_enabled {
        let g = geo_kernel::openvdb::create_level_set_sphere(
            core_math::Vec3::ZERO,
            1.5,
            vs,
            3.0,
        );
        let m = g.extract_isosurface(0.0);
        ("DigitalClay", Some(g), m)
    } else {
        ("DigitalClay", None, Primitives::create_clay_sphere(1.5, 4))
    };

    let id = state.scene.add_node(SceneNode::new_mesh(
        name,
        core_math::Transform::IDENTITY,
        mesh,
    ));
    if let Some(g) = grid {
        state.vdb_sculpt_grids.insert(id, g);
    }
    state.selected_node = Some(id);
    state.viewport_shading = ViewportShadingMode::MatCapClay;
    state.show_wireframe = false;
    state.flat_shading = false;
    state.show_cavity = true;
    state.cavity_intensity = 0.55;
    state.sync_gpu_meshes();
}

pub(super) fn draw_sculptor_top_bar(state: &mut AppState, actions: &mut UiActions) {
    let ctx = state.egui_ctx.clone();
    let tokens = ThemeTokens::from_preset(state.current_theme);

    // 1. Application Main Menu Bar (Unified Studio Layout)
    egui::TopBottomPanel::top("top_app_menu_bar").show(&ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .selectable_label(state.show_help_dialog, "Help (F1)")
                    .on_hover_text("Open Sculptor Manual & Shortcuts (F1)")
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
                    for preset in ThemePreset::ALL {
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
                    crate::sculpt_stroke_mode::draw_stroke_mode_bar(ui);
                    if ui
                        .small_button("→ Painter")
                        .on_hover_text("Auto-UV & send sculpt to Plumb Painter")
                        .clicked()
                    {
                        crate::painter_bridge::send_sculpt_to_painter(state, None);
                    }
                    ui.menu_button("File", |ui| {
                        if ui.button("New Clay Sphere").clicked() {
                            reset_sculpt_canvas(state, false);
                            ui.close_menu();
                        }
                        if ui.button("New Plumb Bob").clicked() {
                            reset_sculpt_canvas(state, true);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Open Project (.plmb)...").clicked() {
                            actions.trigger_open_plmb = true;
                            ui.close_menu();
                        }
                        if ui.button("Save Project (.plmb)").clicked() {
                            actions.export_plmb = true;
                            ui.close_menu();
                        }
                        if ui.button("Save Project As...").clicked() {
                            actions.export_plmb_as = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Export OBJ (.obj)").clicked() {
                            actions.export_obj = true;
                            ui.close_menu();
                        }
                        if ui.button("Export STL (.stl)").clicked() {
                            actions.export_stl = true;
                            ui.close_menu();
                        }
                        if ui.button("Export GLB (.glb)").clicked() {
                            actions.export_glb = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Send to Plumb Modeler...").clicked() {
                            app::ui::actions::handoff_to_app(state, "plumb-modeler");
                            ui.close_menu();
                        }
                        if ui.button("Send to Plumb CAD...").clicked() {
                            app::ui::actions::handoff_to_app(state, "plumb-cad");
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
                        if ui.button("Preferences...").clicked() {
                            state.preferences.show_dialog = true;
                            ui.close_menu();
                        }
                    });

                    ui.menu_button("Sculpt", |ui| {
                        ui.checkbox(&mut state.dyntopo.enabled, "Dynamic Topology (DynTopo)");
                        ui.checkbox(&mut state.stroke_mirror.mirror_x, "Mirror X Symmetry (X)");
                        ui.checkbox(&mut state.stroke_mirror.mirror_y, "Mirror Y Symmetry");
                        ui.checkbox(&mut state.stroke_mirror.mirror_z, "Mirror Z Symmetry");
                        ui.separator();
                        if ui.button("Voxel Remesh Clay").clicked() {
                            actions.trigger_voxel_remesh = Some(state.vdb_voxel_size.clamp(0.02, 0.25));
                            ui.close_menu();
                        }
                        if ui.button("Clear Sculpt Mask").clicked() {
                            actions.trigger_clear_sculpt_mask = true;
                            ui.close_menu();
                        }
                    });

                    ui.menu_button("View", |ui| {
                        if ui.button("MatCap Clay").clicked() {
                            state.viewport_shading = ViewportShadingMode::MatCapClay;
                            ui.close_menu();
                        }
                        if ui.button("Red Wax").clicked() {
                            state.viewport_shading = ViewportShadingMode::MatCapRedWax;
                            ui.close_menu();
                        }
                        if ui.button("Studio PBR").clicked() {
                            state.viewport_shading = ViewportShadingMode::Studio;
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.checkbox(&mut state.show_wireframe, "Wireframe Overlay");
                        ui.checkbox(&mut state.show_cavity, "Cavity Shading");
                        if state.show_cavity {
                            ui.add(
                                egui::Slider::new(&mut state.cavity_intensity, 0.0..=1.5)
                                    .text("Cavity"),
                            );
                        }
                        ui.checkbox(&mut state.show_grid, "Floor Grid");
                    });

                    ui.menu_button("Window", |ui| {
                        ui.checkbox(&mut state.show_inspector, "Sculpt Studio Panel");
                        ui.checkbox(&mut state.show_status_bar, "Telemetry Bar");
                    });

                    ui.menu_button("Help", |ui| {
                        if ui.button("Sculptor Quick Manual (F1)").clicked() {
                            state.show_help_dialog = true;
                            ui.close_menu();
                        }
                    });
                });
            });
        });
    });

    // 2. Viewport Ribbon Header Bar (Unified Studio Layout)
    egui::TopBottomPanel::top("viewport_ribbon_header")
        .frame(tokens.header_frame())
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.toggle_value(&mut state.show_inspector, "Studio");
                    ui.toggle_value(&mut state.show_status_bar, "Telemetry");
                    ui.toggle_value(&mut state.show_grid, "Grid");
                    ui.toggle_value(&mut state.show_wireframe, "WF");
                    if let Some(sel_id) = state.selected_node {
                        if let Some(NodeData::Mesh { base_mesh, .. }) =
                            state.scene.nodes.get(sel_id).map(|n| &n.data)
                        {
                            ui.separator();
                            let v = base_mesh.vertices.len();
                            let f = base_mesh.faces.len();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:.1}k V | {:.1}k F",
                                    v as f32 / 1000.0,
                                    f as f32 / 1000.0
                                ))
                                .small()
                                .color(tokens.accent),
                            );
                        }
                    }
                });

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("MODE:")
                            .small()
                            .strong()
                            .color(tokens.text_muted),
                    );
                    let is_sculpt = state.interaction_mode == app::types::InteractionMode::Sculpt;
                    if ui
                        .selectable_label(is_sculpt, "Sculpt")
                        .on_hover_text("Sculpt Clay Mode (Tab)")
                        .clicked()
                    {
                        state.interaction_mode = app::types::InteractionMode::Sculpt;
                    }
                    if ui
                        .selectable_label(!is_sculpt, "Orbit")
                        .on_hover_text("Free Camera Orbit Mode (Tab) — drag anywhere to orbit")
                        .clicked()
                    {
                        state.is_sculpting = false;
                        state.interaction_mode = app::types::InteractionMode::Object;
                    }
                    if ui
                        .selectable_label(state.sculpt_transpose_active, "Transpose")
                        .on_hover_text("Mask-Weighted Transpose Gizmo (Y)")
                        .clicked()
                    {
                        state.sculpt_transpose_active = !state.sculpt_transpose_active;
                    }

                    ui.separator();
                    if ui.small_button("Undo").on_hover_text("Ctrl+Z").clicked() {
                        actions.trigger_undo = true;
                    }
                    if ui.small_button("Redo").on_hover_text("Ctrl+Y").clicked() {
                        actions.trigger_redo = true;
                    }

                    ui.separator();
                    let clay_lbl = match state.viewport_shading {
                        ViewportShadingMode::MatCapClay => "MatCap Clay",
                        ViewportShadingMode::MatCapRedWax => "Red Wax",
                        ViewportShadingMode::MatCapChrome => "Chrome",
                        ViewportShadingMode::Studio => "Studio",
                        ViewportShadingMode::Pbr => "PBR",
                        _ => "Clay",
                    };
                    egui::ComboBox::from_id_salt("sculptor_clay_shader")
                        .selected_text(clay_lbl)
                        .width(92.0)
                        .show_ui(ui, |ui| {
                            for (mode, lbl) in [
                                (ViewportShadingMode::MatCapClay, "MatCap Clay"),
                                (ViewportShadingMode::MatCapRedWax, "Red Wax"),
                                (ViewportShadingMode::MatCapChrome, "Chrome"),
                                (ViewportShadingMode::Studio, "Studio"),
                                (ViewportShadingMode::Pbr, "PBR"),
                            ] {
                                ui.selectable_value(&mut state.viewport_shading, mode, lbl);
                            }
                        });

                    ui.separator();
                    ui.label(egui::RichText::new("Sym:").small().color(tokens.text_muted));
                    ui.toggle_value(&mut state.sculpt_symmetry_x, "X");
                    ui.toggle_value(&mut state.sculpt_symmetry_y, "Y");
                    ui.toggle_value(&mut state.sculpt_symmetry_z, "Z");
                    ui.toggle_value(&mut state.radial_symmetry.enabled, "Rad");

                    ui.separator();
                    ui.toggle_value(&mut state.vdb_sculpt_enabled, "VDB Clay")
                        .on_hover_text("Live Sparse VDB / SDF Volumetric Clay (zero triangle stretching)");
                    ui.toggle_value(&mut state.dyntopo.enabled, "DynTopo");
                    ui.toggle_value(&mut state.sculpt_lazy_mouse.enabled, "Lazy");
                });
            });
        });
}

