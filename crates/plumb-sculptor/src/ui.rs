//! Dedicated Sculptor-Native UI owned by `plumb-sculptor`.
//!
//! Provides a 100% sculpting-focused studio interface (Top Studio Bar, Right Sculpt Studio,
//! Bottom Telemetry Strip) without Modeler/CAD menus, Outliner, or engineering inspector tabs.

use geo_kernel::{BrushAlphaTexture, BrushFalloff, DyntopoMode, Primitives};
use graph_engine::{NodeData, SceneGraph, SceneNode};
use render_viewport::ViewportShadingMode;

use app::state::AppState;
use app::ui::actions::{execute_ui_actions, UiActions};
use app::ui::theme::{ThemePreset, ThemeTokens};

/// Top-level Sculptor UI frame entry point invoked via `StudioAppDelegate`.
pub fn draw_sculptor_frame(state: &mut AppState) {
    let mut actions = UiActions::default();
    draw_sculptor_ui(state, &mut actions);
    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::preferences::draw_preferences_dialog(state);
    crate::manual::draw_sculptor_manual(state);
    execute_ui_actions(state, actions);
    crate::overlays::draw_sculptor_overlays(state);
}

pub fn draw_sculptor_ui(state: &mut AppState, actions: &mut UiActions) {
    draw_sculptor_top_bar(state, actions);
    draw_sculptor_bottom_bar(state);
    draw_sculptor_right_studio(state, actions);
}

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

fn draw_sculptor_top_bar(state: &mut AppState, actions: &mut UiActions) {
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

fn draw_sculptor_right_studio(state: &mut AppState, actions: &mut UiActions) {
    if !state.show_inspector {
        return;
    }
    let ctx = state.egui_ctx.clone();
    egui::SidePanel::right("sculptor_studio_panel")
        .resizable(true)
        .default_width(270.0)
        .min_width(240.0)
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Sculpt Studio");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(">").clicked() {
                        state.show_inspector = false;
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for (idx, lbl) in [
                    (0, "Brush"),
                    (1, "Stroke"),
                    (2, "DynTopo"),
                    (3, "Layers"),
                    (4, "Mask/Paint"),
                    (5, "Clay"),
                ] {
                    if ui.selectable_label(state.outliner_tab == idx, lbl).clicked() {
                        state.outliner_tab = idx;
                    }
                }
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match state.outliner_tab {
                0 => draw_tab_brush(state, ui),
                1 => draw_tab_alpha_stroke(state, ui),
                2 => draw_tab_dyntopo(state, actions, ui),
                3 => crate::studio_tabs::draw_tab_layers_morph(state, ui),
                4 => crate::studio_tabs::draw_tab_mask_paint(state, ui),
                _ => draw_tab_clay(state, ui),
            });
        });
}

fn draw_tab_brush(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new(format!("Active: {:?}", state.sculpt_settings.brush)).strong());
    crate::brush_palette::draw_brush_palette(state, ui);
    ui.separator();
    ui.add(
        egui::Slider::new(&mut state.sculpt_settings.radius, 0.05..=3.0)
            .text("Radius")
            .logarithmic(true),
    );
    ui.add(
        egui::Slider::new(&mut state.sculpt_settings.strength, 0.01..=1.5)
            .text("Strength")
            .logarithmic(true),
    );
    ui.add(egui::Slider::new(&mut state.sculpt_settings.auto_smooth, 0.0..=1.0).text("Auto-Smooth"));
    ui.add(egui::Slider::new(&mut state.sculpt_settings.stroke_spacing, 0.05..=1.0).text("Spacing"));
    ui.checkbox(&mut state.sculpt_settings.invert, "Invert Stroke (Ctrl)");
    ui.separator();
    ui.label(egui::RichText::new("Falloff Curve").strong());
    ui.horizontal_wrapped(|ui| {
        for (f, lbl) in [
            (BrushFalloff::Smooth, "Smooth"),
            (BrushFalloff::Spherical, "Spherical"),
            (BrushFalloff::Linear, "Linear"),
            (BrushFalloff::Sharp, "Sharp"),
            (BrushFalloff::Constant, "Constant"),
            (BrushFalloff::Gaussian, "Gaussian"),
            (BrushFalloff::Root, "Root"),
        ] {
            ui.selectable_value(&mut state.sculpt_settings.falloff, f, lbl);
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("Automasking").strong());
    ui.checkbox(&mut state.sculpt_settings.automask_backface, "Backface Automasking");
    ui.checkbox(&mut state.sculpt_settings.automask_cavity, "Cavity Automasking");
}

fn draw_tab_alpha_stroke(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Procedural Alpha").strong());
    ui.horizontal_wrapped(|ui| {
        for (a, lbl) in [
            (BrushAlphaTexture::None, "None"),
            (BrushAlphaTexture::Tile, "Tile"),
            (BrushAlphaTexture::Scales, "Scales"),
            (BrushAlphaTexture::Noise, "Noise"),
            (BrushAlphaTexture::Leather, "Leather"),
            (BrushAlphaTexture::ChippedStone, "Stone"),
            (BrushAlphaTexture::Knurl, "Knurl"),
            (BrushAlphaTexture::Pores, "Pores"),
            (BrushAlphaTexture::Bark, "Bark"),
            (BrushAlphaTexture::HexGrid, "HexGrid"),
        ] {
            ui.selectable_value(&mut state.sculpt_settings.alpha, a, lbl);
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("LazyMouse Stabilizer").strong());
    ui.checkbox(&mut state.sculpt_lazy_mouse.enabled, "Enable LazyMouse (Shift+L)");
    ui.add(egui::Slider::new(&mut state.sculpt_lazy_mouse.radius, 0.05..=1.0).text("Leash"));
    ui.add(
        egui::Slider::new(&mut state.sculpt_lazy_mouse.elasticity, 0.05..=1.0).text("Elasticity"),
    );
    ui.separator();
    ui.label(egui::RichText::new("Radial Symmetry").strong());
    ui.checkbox(&mut state.radial_symmetry.enabled, "Enable Radial");
    ui.add(egui::Slider::new(&mut state.radial_symmetry.count, 2..=32).text("Segments"));
    ui.separator();
    ui.checkbox(&mut state.sculpt_stencil_enabled, "Screen-Space Stencil (Shift+S)");
}

fn draw_tab_dyntopo(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Live VDB Volumetric Clay (Sparse SDF)").strong());
    ui.checkbox(&mut state.vdb_sculpt_enabled, "Enable VDB Volumetric Clay");
    ui.add(egui::Slider::new(&mut state.vdb_voxel_size, 0.04..=0.25).text("VDB Voxel Size"));
    if ui.button("Rebuild VDB Grid").clicked() {
        state.vdb_sculpt_grids.clear();
        state.set_status_message("VDB grid cache cleared — next stroke rebuilds from clay.");
    }
    crate::vdb_studio::draw_vdb_studio(state, ui);
    ui.separator();
    ui.label(egui::RichText::new("Live Dynamic Topology").strong());
    ui.checkbox(&mut state.dyntopo.enabled, "Enable DynTopo");
    ui.add(egui::Slider::new(&mut state.dyntopo.detail_size, 0.02..=0.5).text("Detail Size"));
    ui.add(egui::Slider::new(&mut state.dyntopo.collapse_ratio, 0.1..=0.8).text("Collapse"));
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::SubdivideCollapse, "Sub+Col");
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::SubdivideOnly, "Subdivide");
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::CollapseOnly, "Collapse");
    });
    ui.separator();
    ui.label(egui::RichText::new("Voxel Remesh (DynaMesh)").strong());
    ui.add(egui::Slider::new(&mut state.voxel_remesh_resolution, 8u32..=64).text("Resolution"));
    if ui.button("Remesh Clay").clicked() {
        let voxel_size = (2.0 / state.voxel_remesh_resolution.max(1) as f32).clamp(0.02, 0.5);
        actions.trigger_voxel_remesh = Some(voxel_size);
    }
    crate::studio_tabs::draw_topology_tools(state, ui);
    ui.separator();
    ui.label(egui::RichText::new("Masking").strong());
    ui.horizontal(|ui| {
        if ui.button("Invert Mask").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(NodeData::Mesh { base_mesh, .. }) =
                    state.scene.nodes.get_mut(id).map(|n| &mut n.data)
                {
                    base_mesh.invert_sculpt_mask();
                    state.scene.mark_dirty(id);
                }
            }
        }
        if ui.button("Clear Mask").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(NodeData::Mesh { base_mesh, .. }) =
                    state.scene.nodes.get_mut(id).map(|n| &mut n.data)
                {
                    base_mesh.clear_sculpt_mask();
                    state.scene.mark_dirty(id);
                }
            }
        }
    });
}

fn draw_tab_clay(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Clay & MatCap Shading").strong());
    for (mode, lbl) in [
        (ViewportShadingMode::MatCapClay, "Terracotta Clay"),
        (ViewportShadingMode::MatCapRedWax, "ZBrush Red Wax"),
        (ViewportShadingMode::MatCapChrome, "Sculpt Chrome"),
        (ViewportShadingMode::Studio, "Studio Clay"),
        (ViewportShadingMode::Pbr, "PBR Lit"),
    ] {
        ui.selectable_value(&mut state.viewport_shading, mode, lbl);
    }
    ui.separator();
    ui.checkbox(&mut state.show_wireframe, "Optional Wireframe Overlay");
    ui.separator();
    ui.label(egui::RichText::new("Standard Sculpt Primitives").strong());
    if ui.button("Reset to Clay Sphere").clicked() {
        reset_sculpt_canvas(state, false);
    }
    if ui.button("Reset to Plumb Bob").clicked() {
        reset_sculpt_canvas(state, true);
    }
    crate::subtools::draw_subtools_panel(state, ui);
}

fn draw_sculptor_bottom_bar(state: &AppState) {
    let ctx = state.egui_ctx.clone();
    let tokens = ThemeTokens::from_preset(state.current_theme);
    egui::TopBottomPanel::bottom("sculptor_status_bar")
        .frame(tokens.header_frame())
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                let mode_lbl = if state.interaction_mode == app::types::InteractionMode::Sculpt {
                    "SCULPT"
                } else {
                    "ORBIT"
                };
                ui.label(
                    egui::RichText::new(format!(
                        "{}  |  Brush: {:?}  |  R: {:.2}  |  Str: {:.2}  |  DynTopo: {}  |  Tab: Sculpt/Orbit  |  Alt+Drag: Orbit  |  Space: Radial HUD",
                        mode_lbl,
                        state.sculpt_settings.brush,
                        state.sculpt_settings.radius,
                        state.sculpt_settings.strength,
                        if state.dyntopo.enabled { "ON" } else { "OFF" },
                    ))
                    .small()
                    .color(tokens.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{:.0} FPS", state.fps))
                            .small()
                            .color(tokens.text_muted),
                    );
                });
            });
        });
}
