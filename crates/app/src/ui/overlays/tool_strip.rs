//! Left Vertical Viewport Tool Strip (Mode-Aware Beginner & Pro Modeling Tools)

use crate::state::AppState;
use crate::types::*;
use crate::ui::icons::{icon_strip_button, IconType};

use super::tool_strip_edit::{render_edit_mode_tools, render_quick_add_menu};
use super::tool_strip_object::{render_object_actions, render_sketch_curve_tools};

pub fn render_tool_strip(state: &mut AppState) {
    if !state.show_left_toolbar
        || state.interaction_mode == InteractionMode::Sculpt
        || state.app_profile == AppProfile::Sculptor
    {
        return;
    }

    let vp = state.egui_ctx.available_rect();
    let tool_x = vp.min.x + 12.0;
    let tool_y = vp.min.y + 12.0;

    render_modeling_tools(state, tool_x, tool_y);
}

fn render_modeling_tools(state: &mut AppState, tool_x: f32, tool_y: f32) {
    let mut toggle_cutter = false;
    let mut toggle_push_pull = false;
    let mut toggle_kitbash = false;
    let in_edit = state.interaction_mode == InteractionMode::Edit;
    let in_sub_mode = matches!(
        state.interaction_mode,
        InteractionMode::Edit | InteractionMode::CurveEdit | InteractionMode::Sketch
    );

    let ctx = state.egui_ctx.clone();
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::Window::new("Tools")
        .id(egui::Id::new("left_viewport_tool_strip_window"))
        .default_pos(egui::pos2(tool_x, tool_y))
        .default_width(106.0)
        .constrain_to(state.egui_ctx.available_rect())
        .resizable(false)
        .collapsible(true)
        .title_bar(true)
        .frame(tokens.floating_frame(&ctx, egui::Margin::symmetric(5.0, 6.0)))
        .show(&ctx, |ui| {
            ui.vertical_centered(|ui| {
                let btn_w = ui.available_width();

                // 1. Mode Switch & Quick Add (Beginner-First Entry Point)
                if in_sub_mode {
                    if ui
                        .add_sized(
                            [btn_w, 22.0],
                            egui::Button::new(
                                egui::RichText::new("Done (Tab)")
                                    .strong()
                                    .color(tokens.accent),
                            ),
                        )
                        .on_hover_text("Return to Object Mode (Tab) to move, rotate, or scale whole objects.")
                        .clicked()
                    {
                        state.interaction_mode = InteractionMode::Object;
                    }
                } else {
                    render_quick_add_menu(state, ui, btn_w);
                    if state.selected_node.is_some() {
                        if ui
                            .add_sized(
                                [btn_w, 22.0],
                                egui::Button::new(
                                    egui::RichText::new("Edit Shape")
                                        .strong()
                                        .color(egui::Color32::from_rgb(130, 200, 255)),
                                ),
                            )
                            .on_hover_text("Enter Edit Mode (Tab)\nPull faces, round edges (Bevel), or cut shapes on the selected object.")
                            .clicked()
                        {
                            state.interaction_mode = InteractionMode::Edit;
                            state.sub_element_level = SubElementLevel::Face;
                        }
                    }
                }

                ui.separator();
                ui.label(
                    egui::RichText::new("TRANSFORM")
                        .size(9.5)
                        .strong()
                        .color(tokens.text_muted),
                );

                // 2. Core Transform & Selection Tools
                let sel_label = match (state.is_box_selecting, state.selection_tool_mode) {
                    (false, _) => "Select",
                    (true, SelectionToolMode::Box) => "Box",
                    (true, SelectionToolMode::Lasso) => "Lasso",
                    (true, SelectionToolMode::CirclePaint) => "Paint",
                };
                let resp = icon_strip_button(
                    ui,
                    btn_w,
                    IconType::SelectBox,
                    sel_label,
                    state.is_box_selecting,
                    "Selection Mode (Box 'B', Lasso 'Alt+B', Paint 'Shift+C')\nClick to toggle box select; right-click to cycle modes.",
                );
                if resp.clicked() {
                    state.is_box_selecting = !state.is_box_selecting;
                } else if resp.secondary_clicked() {
                    state.selection_tool_mode = match state.selection_tool_mode {
                        SelectionToolMode::Box => SelectionToolMode::Lasso,
                        SelectionToolMode::Lasso => SelectionToolMode::CirclePaint,
                        SelectionToolMode::CirclePaint => SelectionToolMode::Box,
                    };
                    state.is_box_selecting = true;
                }

                if icon_strip_button(
                    ui,
                    btn_w,
                    IconType::Translate,
                    "Move",
                    state.gizmo.mode == render_viewport::GizmoMode::Translate,
                    "Move Tool (W)\nSlide objects, vertices, edges, or faces along X, Y, Z arrows.",
                )
                .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Translate;
                }

                let rot_tip = if in_edit {
                    "Rotate Tool\nSpin selected vertices, edges, or faces. (Note: 'E' key extrudes in Edit Mode.)"
                } else {
                    "Rotate Tool (E)\nSpin selected object around its center."
                };
                if icon_strip_button(
                    ui,
                    btn_w,
                    IconType::Rotate,
                    "Rotate",
                    state.gizmo.mode == render_viewport::GizmoMode::Rotate,
                    rot_tip,
                )
                .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Rotate;
                }

                if icon_strip_button(
                    ui,
                    btn_w,
                    IconType::Scale,
                    "Scale",
                    state.gizmo.mode == render_viewport::GizmoMode::Scale,
                    "Scale Tool (R)\nStretch, squash, or resize along X, Y, Z axes.",
                )
                .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Scale;
                }

                // 3. Mode-Specific Shaping Tools (Edit, Object, Sketch, Curve)
                if in_edit {
                    ui.separator();
                    render_edit_mode_tools(state, ui, btn_w);
                } else if state.interaction_mode == InteractionMode::Sketch
                    || state.interaction_mode == InteractionMode::CurveEdit
                {
                    ui.separator();
                    render_sketch_curve_tools(state, ui, btn_w);
                } else {
                    ui.separator();
                    render_object_actions(state, ui, btn_w);
                }

                ui.separator();
                if matches!(
                    state.app_profile,
                    crate::types::AppProfile::Cad | crate::types::AppProfile::CompleteSuite
                ) {
                    ui.label(
                        egui::RichText::new("CAD / DIRECT")
                            .size(9.5)
                            .strong()
                            .color(tokens.text_muted),
                    );

                    // 4. Direct & Pro / CAD Tools (tucked cleanly so beginners aren't overwhelmed)
                    if icon_strip_button(
                        ui,
                        btn_w,
                        IconType::PushPull,
                        "Push-Pull",
                        state.push_pull_tool,
                        "Direct Push-Pull (Shift+E)\nClick and drag any face in/out along its surface normal.",
                    )
                    .clicked()
                    {
                        toggle_push_pull = true;
                    }

                    ui.collapsing("Pro / CAD", |ui| {
                    let sub_w = ui.available_width();
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.measure_mode, "Measure"),
                        )
                        .on_hover_text("Tape Measure Tool (M)\nInspect real-time distances and dimensions.")
                        .clicked()
                    {
                        state.measure_mode = !state.measure_mode;
                    }
                    if ui
                        .add_sized([sub_w, 20.0], egui::Button::new("Align"))
                        .on_hover_text("Align Objects (Alt+A)\nAlign multiple objects along common coordinate axes.")
                        .clicked()
                    {
                        state.show_align_dialog = !state.show_align_dialog;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.cutter_modal.is_some(), "Cutter"),
                        )
                        .on_hover_text("Interactive Direct Cutter (C)\nCarve Box, Circle, Ngon, and Radial cuts into surfaces.")
                        .clicked()
                    {
                        toggle_cutter = true;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.kitbash_modal.is_some(), "Kitbash"),
                        )
                        .on_hover_text("Hardware Kitbash Tool (K / Shift+K)\nStamp procedural mechanical fasteners onto geometry.")
                        .clicked()
                    {
                        toggle_kitbash = true;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.curve_pen_active, "Curve"),
                        )
                        .on_hover_text("Bezier Curve Pen Tool (P)\nDraw 3D curves on the workplane.")
                        .clicked()
                    {
                        state.curve_pen_active = !state.curve_pen_active;
                        if state.curve_pen_active {
                            state.curve_pen_points.clear();
                            state.curve_pen_is_closed = false;
                        }
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.show_node_editor, "Nodes"),
                        )
                        .on_hover_text("Geometry Nodes Canvas\nOpen procedural modifier node network editor.")
                        .clicked()
                    {
                        state.show_node_editor = !state.show_node_editor;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.show_shader_editor, "Shaders"),
                        )
                        .on_hover_text("Shader Node Editor\nVisual PBR material & world shader graph.")
                        .clicked()
                    {
                        state.show_shader_editor = !state.show_shader_editor;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.grease_annotate_active, "Annotate"),
                        )
                        .on_hover_text("3D Grease Pencil Annotations\nSketch freehand 3D notes & topology flow in the viewport.")
                        .clicked()
                    {
                        state.grease_annotate_active = !state.grease_annotate_active;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.asset_library.show_window, "Assets"),
                        )
                        .on_hover_text("Asset Library\nBrowse and spawn built-in 3D architectural, hard-surface, and organic assets.")
                        .clicked()
                    {
                        state.asset_library.show_window = !state.asset_library.show_window;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.show_uv_editor, "UV Map"),
                        )
                        .on_hover_text("2D UV Texture Editor\nUnwrap and edit UV coordinates.")
                        .clicked()
                    {
                        state.show_uv_editor = !state.show_uv_editor;
                    }
                    if ui
                        .add_sized(
                            [sub_w, 20.0],
                            egui::SelectableLabel::new(state.show_script_console, "Console"),
                        )
                        .on_hover_text("Scripting Console (Rhai)\nRun automation scripts.")
                        .clicked()
                    {
                        state.show_script_console = !state.show_script_console;
                    }
                });
                } else {
                    ui.label(
                        egui::RichText::new("SUBD / POLY")
                            .size(9.5)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    if ui
                        .add_sized([btn_w, 22.0], egui::Button::new("SubD (2x)"))
                        .on_hover_text("Add non-destructive Catmull-Clark Subdivision modifier")
                        .clicked()
                    {
                        if let Some(id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get_mut(id) {
                                if let graph_engine::NodeData::Mesh { modifier_stack, cached_render_mesh, .. } = &mut node.data {
                                    modifier_stack.add_modifier(Box::new(geo_kernel::SubdivideModifier::new(2)));
                                    *cached_render_mesh = None;
                                }
                            }
                            state.sync_gpu_meshes();
                        }
                    }
                    if ui
                        .add_sized([btn_w, 22.0], egui::Button::new("Bevel"))
                        .on_hover_text("Add non-destructive Bevel holding-edge modifier")
                        .clicked()
                    {
                        if let Some(id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get_mut(id) {
                                if let graph_engine::NodeData::Mesh { modifier_stack, cached_render_mesh, .. } = &mut node.data {
                                    modifier_stack.add_modifier(Box::new(geo_kernel::BevelModifier::new(0.04)));
                                    *cached_render_mesh = None;
                                }
                            }
                            state.sync_gpu_meshes();
                        }
                    }
                    if ui
                        .add_sized([btn_w, 22.0], egui::Button::new("Remesh"))
                        .on_hover_text("Add Voxel Remesh modifier")
                        .clicked()
                    {
                        if let Some(id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get_mut(id) {
                                if let graph_engine::NodeData::Mesh { modifier_stack, cached_render_mesh, .. } = &mut node.data {
                                    modifier_stack.add_modifier(Box::new(geo_kernel::RemeshModifier::new(0.08)));
                                    *cached_render_mesh = None;
                                }
                            }
                            state.sync_gpu_meshes();
                        }
                    }
                    if ui
                        .add_sized([btn_w, 22.0], egui::Button::new("Bake Maps"))
                        .on_hover_text("Open High-Poly -> Low-Poly Normal/AO/Curvature Baker")
                        .clicked()
                    {
                        state.bake_state.show_dialog = true;
                    }
                }
            });
        });

    if toggle_cutter {
        if state.cutter_modal.is_some() {
            crate::modals::cutter::cancel(state);
        } else {
            crate::modals::cutter::start(state);
        }
    }
    if toggle_kitbash {
        if state.kitbash_modal.is_some() {
            state.kitbash_modal = None;
            state.set_status_message("Exited Kitbash Tool");
        } else {
            crate::modals::kitbash::start(state);
        }
    }
    if toggle_push_pull {
        state.push_pull_tool = !state.push_pull_tool;
        if state.push_pull_tool {
            state.set_status_message(
                "Direct Push-Pull Active: Click and drag any face to extrude along normal",
            );
        }
    }
}
