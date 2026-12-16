//! Plasticity-inspired CAD-native viewport workspace HUD (Left CAD Dock + Bottom Selection/Precision Pill).
//! Keeps CAD tools isolated to `plumb-cad` without cluttering the viewport with Modeler-only tools.

use app::state::AppState;
use app::types::{InteractionMode, SubElementLevel};
use app::ui::theme::ThemeTokens;
use render_viewport::GizmoMode;

use crate::cad_tools::{
    is_cad_tools_open, open_cad_tool_tab, spawn_cad_mesh, toggle_cad_tools_open, CadToolTab,
};

/// Renders the Plasticity-inspired CAD-native floating left tool dock and bottom-center precision pill.
pub(crate) fn draw_cad_workspace_hud(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let tokens = ThemeTokens::from_preset(state.current_theme);
    let screen = ctx.available_rect();
    let left_x = if state.show_outliner && !state.docking_state.is_enabled {
        268.0
    } else {
        12.0
    };

    // 1. Left Compact CAD Command Dock
    egui::Area::new(egui::Id::new("cad_plasticity_left_dock"))
        .fixed_pos(egui::pos2(left_x, 62.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            tokens.floating_frame(&ctx, egui::Margin::same(6.0)).show(ui, |ui| {
                ui.set_width(94.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("TRANSFORM").size(9.5).strong().color(tokens.text_muted));
                    for (mode, label) in [
                        (GizmoMode::Translate, "Move (G)"),
                        (GizmoMode::Rotate, "Rotate (R)"),
                        (GizmoMode::Scale, "Scale (S)"),
                    ] {
                        let active = state.gizmo.mode == mode;
                        if ui.selectable_label(active, label).clicked() {
                            state.gizmo.mode = mode;
                            state.window.request_redraw();
                        }
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("SKETCH / SOLID").size(9.5).strong().color(tokens.text_muted));
                    let is_sketch = state.interaction_mode == InteractionMode::Sketch;
                    if ui.selectable_label(is_sketch, "Sketch (K)").clicked() {
                        state.interaction_mode = if is_sketch {
                            InteractionMode::Object
                        } else {
                            InteractionMode::Sketch
                        };
                        state.window.request_redraw();
                    }
                    ui.horizontal(|ui| {
                        for (lbl, wp) in [
                            ("XY", geo_kernel::Workplane::xy()),
                            ("XZ", geo_kernel::Workplane::xz()),
                            ("YZ", geo_kernel::Workplane::yz()),
                        ] {
                            if ui
                                .small_button(lbl)
                                .on_hover_text(format!("Create 2D Sketch on {lbl} workplane"))
                                .clicked()
                            {
                                let sk = geo_kernel::Sketch::new(format!("Sketch_{lbl}"), wp);
                                let id = state.scene.add_node(graph_engine::SceneNode::new_sketch(
                                    format!("Sketch_{lbl}"),
                                    core_math::Transform::IDENTITY,
                                    sk,
                                ));
                                state.selected_node = Some(id);
                                state.interaction_mode = InteractionMode::Sketch;
                                state.set_status_message(format!("New {lbl} Sketch active"));
                                state.window.request_redraw();
                            }
                        }
                    });
                    if ui.button("Push-Pull").clicked() {
                        open_cad_tool_tab(CadToolTab::DraftExtrude);
                    }
                    if ui.button("Revolve").clicked() {
                        open_cad_tool_tab(CadToolTab::Revolve);
                    }
                    if ui.button("Sweep").clicked() {
                        open_cad_tool_tab(CadToolTab::SweepSketch);
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("FEATURES").size(9.5).strong().color(tokens.text_muted));
                    if ui.button("Boolean").clicked() {
                        open_cad_tool_tab(CadToolTab::Boolean);
                    }
                    if ui.button("Fillet/Chamfer").clicked() {
                        open_cad_tool_tab(CadToolTab::ChamferFillet);
                    }
                    ui.horizontal(|ui| {
                        for (btn_lbl, segs, op_name) in [("Fillet", 2usize, "Filleted"), ("Chamfer", 1usize, "Chamfered")] {
                            if ui
                                .small_button(btn_lbl)
                                .on_hover_text(format!("1-click 0.05 {btn_lbl} on sharp edges of selected solid"))
                                .clicked()
                            {
                                if let Some((_, name, mesh)) = crate::cad_tools::selected_mesh_clone(state) {
                                    if let Ok(out_mesh) = geo_kernel::cad_features::chamfer_or_fillet_sharp_edges(
                                        &mesh, 0.05, 30.0, segs,
                                    ) {
                                        spawn_cad_mesh(
                                            state,
                                            format!("{name}_{op_name}"),
                                            out_mesh,
                                            "Applied sharp-edge operation",
                                        );
                                    }
                                }
                            }
                        }
                    });
                    if ui.button("Shell").clicked() {
                        open_cad_tool_tab(CadToolTab::Shell);
                    }
                    if ui.button("Split").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitBody);
                    }
                    if ui.button("Pattern").clicked() {
                        open_cad_tool_tab(CadToolTab::Pattern);
                    }
                    if ui.button("Mirror").clicked() {
                        open_cad_tool_tab(CadToolTab::Mirror);
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("INSPECT").size(9.5).strong().color(tokens.text_muted));
                    if ui.selectable_label(state.measure_tool.active, "Measure").clicked() {
                        state.measure_tool.active = !state.measure_tool.active;
                        state.window.request_redraw();
                    }
                    if ui.selectable_label(state.section_cut.enabled, "Section Cut").clicked() {
                        app::ui::overlays::measure_overlay::toggle_section_cut(state);
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("PRIMITIVES").size(9.5).strong().color(tokens.text_muted));
                    if ui.button("+ Cube").clicked() {
                        let mesh = geo_kernel::Primitives::create_cube(2.0);
                        spawn_cad_mesh(state, "CAD_Cube", mesh, "Created CAD Cube");
                    }
                    if ui.button("+ Cylinder").clicked() {
                        let mesh = geo_kernel::Primitives::create_cylinder(1.0, 2.0, 32);
                        spawn_cad_mesh(state, "CAD_Cylinder", mesh, "Created CAD Cylinder");
                    }
                    if ui.button("+ Spur Gear").clicked() {
                        let mesh = geo_kernel::cad_features::generate_spur_gear_solid(
                            &geo_kernel::cad_features::SpurGearParams::default(),
                        );
                        spawn_cad_mesh(state, "Spur_Gear", mesh, "Created Parametric Spur Gear");
                    }
                    if ui.button("+ Flange").clicked() {
                        let mesh = geo_kernel::cad_features::generate_bolted_flange_solid(
                            &geo_kernel::cad_features::BoltedFlangeParams::default(),
                        );
                        spawn_cad_mesh(state, "Bolted_Flange", mesh, "Created Bolted Flange");
                    }
                    if ui.button("+ Bracket").clicked() {
                        let mesh = geo_kernel::cad_features::generate_flanged_bracket(
                            &geo_kernel::cad_features::FlangedBracketParams::default(),
                        );
                        spawn_cad_mesh(state, "Flanged_Bracket", mesh, "Created Flanged Bracket");
                    }
                });
            });
        });

    // 2. Bottom-Center Floating Selection Filter & Precision Readout Pill
    let pill_width = 545.0_f32;
    let pill_x = (screen.center().x - pill_width * 0.5).max(left_x + 108.0);
    let pill_y = (screen.max.y - 58.0).max(120.0);

    egui::Area::new(egui::Id::new("cad_bottom_precision_pill"))
        .fixed_pos(egui::pos2(pill_x, pill_y))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            tokens.floating_frame(&ctx, egui::Margin::symmetric(10.0, 5.0)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let is_obj = state.interaction_mode == InteractionMode::Object;
                    if ui.selectable_label(is_obj, "Solid").clicked() {
                        state.interaction_mode = InteractionMode::Object;
                        state.window.request_redraw();
                    }
                    for (lvl, lbl) in [
                        (SubElementLevel::Vertex, "Vertex"),
                        (SubElementLevel::Edge, "Edge"),
                        (SubElementLevel::Face, "Face"),
                    ] {
                        let active = state.interaction_mode == InteractionMode::Edit
                            && state.sub_element_level == lvl;
                        if ui.selectable_label(active, lbl).clicked() {
                            state.interaction_mode = InteractionMode::Edit;
                            state.sub_element_level = lvl;
                            state.window.request_redraw();
                        }
                    }
                    if ui
                        .selectable_label(state.interaction_mode == InteractionMode::Sketch, "Sketch")
                        .clicked()
                    {
                        state.interaction_mode = InteractionMode::Sketch;
                        state.window.request_redraw();
                    }

                    ui.separator();
                    ui.toggle_value(&mut state.snap_enabled, "Snap");
                    ui.label(
                        egui::RichText::new(format!("Unit: {}", state.unit_suffix()))
                            .small()
                            .color(tokens.text_muted),
                    );
                    if let Some(sel_id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get(sel_id) {
                            if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                                let (mn, mx) = base_mesh.bounding_box();
                                let d = (mx - mn) * state.unit_scale();
                                let mp = base_mesh.compute_certified_mass_properties();
                                let dfm_tag = if mp.is_watertight && mp.invariants_ok {
                                    "Solid"
                                } else {
                                    "Open"
                                };
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{:.1}×{:.1}×{:.1}{} ({}F · {})",
                                        d.x,
                                        d.y,
                                        d.z,
                                        state.unit_suffix(),
                                        base_mesh.faces.len(),
                                        dfm_tag
                                    ))
                                    .small()
                                    .color(tokens.text_primary),
                                );
                            }
                        }
                    }
                });
            });
        });

    // 3. Top-Right CAD Viewport Quick-Action Pill (Projection / Grid / Wireframe / CAD Tools)
    let right_margin = if state.show_inspector && !state.docking_state.is_enabled {
        318.0
    } else {
        16.0
    };
    let tr_x = (screen.max.x - right_margin - 485.0).max(left_x + 110.0);
    egui::Area::new(egui::Id::new("cad_top_right_viewport_pill"))
        .fixed_pos(egui::pos2(tr_x, 62.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            tokens.floating_frame(&ctx, egui::Margin::symmetric(8.0, 4.0)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (view, lbl) in [
                        (render_viewport::StandardView::Isometric, "Iso"),
                        (render_viewport::StandardView::Top, "Top"),
                        (render_viewport::StandardView::Front, "Front"),
                        (render_viewport::StandardView::Right, "Right"),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            state.camera.set_standard_view(view);
                            state.window.request_redraw();
                        }
                    }
                    if ui.small_button("Fit (F)").clicked() {
                        state.frame_selected();
                        state.window.request_redraw();
                    }
                    if ui
                        .small_button("STEP")
                        .on_hover_text("Export selected solid as ISO 10303-21 STEP (.step)")
                        .clicked()
                    {
                        if let Some(sel_id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get(sel_id) {
                                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                                    let path = std::env::temp_dir()
                                        .join(format!("{}.step", node.name.replace(' ', "_")));
                                    match base_mesh.export_step_file(&path) {
                                        Ok(()) => state.set_status_message(format!(
                                            "Exported STEP -> {}",
                                            path.display()
                                        )),
                                        Err(e) => state.set_status_message(format!(
                                            "STEP export failed: {e}"
                                        )),
                                    }
                                }
                            }
                        }
                    }
                    if ui
                        .small_button("IGES")
                        .on_hover_text("Export selected solid as IGES (.igs)")
                        .clicked()
                    {
                        if let Some(sel_id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get(sel_id) {
                                if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                                    let path = std::env::temp_dir()
                                        .join(format!("{}.igs", node.name.replace(' ', "_")));
                                    match base_mesh.export_iges_file(&path) {
                                        Ok(()) => state.set_status_message(format!(
                                            "Exported IGES -> {}",
                                            path.display()
                                        )),
                                        Err(e) => state.set_status_message(format!(
                                            "IGES export failed: {e}"
                                        )),
                                    }
                                }
                            }
                        }
                    }
                    if ui.toggle_value(&mut state.show_wireframe, "Wire").changed() {
                        state.window.request_redraw();
                    }
                    ui.separator();
                    let is_ortho =
                        state.camera.projection == render_viewport::CameraProjection::Orthographic;
                    let proj_lbl = if is_ortho { "Ortho" } else { "Persp" };
                    if ui.selectable_label(is_ortho, proj_lbl).clicked() {
                        state.camera.projection = if is_ortho {
                            render_viewport::CameraProjection::Perspective
                        } else {
                            render_viewport::CameraProjection::Orthographic
                        };
                        state.window.request_redraw();
                    }
                    if ui.toggle_value(&mut state.show_grid, "Grid").changed() {
                        state.window.request_redraw();
                    }
                    if ui.toggle_value(&mut state.show_wireframe, "Wire").changed() {
                        state.window.request_redraw();
                    }
                    ui.separator();
                    if ui.small_button("Undo").clicked() {
                        let _ = state.history.undo(&mut state.scene);
                        state.window.request_redraw();
                    }
                    if ui.small_button("Redo").clicked() {
                        let _ = state.history.redo(&mut state.scene);
                        state.window.request_redraw();
                    }
                    ui.separator();
                    if ui.selectable_label(is_cad_tools_open(), "CAD Tools").clicked() {
                        toggle_cad_tools_open();
                    }
                });
            });
        });
}
