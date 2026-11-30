//! Left Vertical Viewport Tool Strip (Modeling Tools)

use crate::state::AppState;
use crate::types::*;

pub fn render_tool_strip(state: &mut AppState) {
    if !state.show_left_toolbar || state.interaction_mode == InteractionMode::Sculpt {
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

    egui::Window::new("Tools")
        .id(egui::Id::new("left_viewport_tool_strip_window"))
        .default_pos(egui::pos2(tool_x, tool_y))
        .default_width(78.0)
        .resizable(false)
        .collapsible(true)
        .title_bar(true)
        .frame(
            egui::Frame::popup(state.egui_ctx.style().as_ref())
                .fill(egui::Color32::from_rgba_premultiplied(22, 24, 29, 230))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(30)))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(4.0, 6.0)),
        )
        .show(&state.egui_ctx, |ui| {
            ui.vertical_centered(|ui| {
                let sel_label = match (state.is_box_selecting, state.selection_tool_mode) {
                    (false, _) => "Select",
                    (true, SelectionToolMode::Box) => "Box",
                    (true, SelectionToolMode::Lasso) => "Lasso",
                    (true, SelectionToolMode::CirclePaint) => "Paint",
                };
                let btn_w = ui.available_width();
                let resp = ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.is_box_selecting, sel_label))
                    .on_hover_text("Selection Mode (Box 'B', Lasso 'Alt+B', Paint 'Shift+C')\nPrimary click to toggle selection tool.\nSecondary click to cycle modes.");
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
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.gizmo.mode == render_viewport::GizmoMode::Translate, "Move"))
                    .on_hover_text("Move / Translate Tool (W)\nTranslate active objects, vertices, edges, or faces.")
                    .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Translate;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.gizmo.mode == render_viewport::GizmoMode::Rotate, "Rotate"))
                    .on_hover_text("Rotate Tool (E)\nRotate active elements around the pivot point.")
                    .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Rotate;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.gizmo.mode == render_viewport::GizmoMode::Scale, "Scale"))
                    .on_hover_text("Scale Tool (R)\nScale active elements relative to the pivot point.")
                    .clicked()
                {
                    state.gizmo.mode = render_viewport::GizmoMode::Scale;
                }
                ui.separator();
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.measure_mode, "Measure"))
                    .on_hover_text("Tape Measure Tool (M)\nInspect Euclidean distances and dimensions in real time.")
                    .clicked()
                {
                    state.measure_mode = !state.measure_mode;
                }
                if ui.add_sized([btn_w, 20.0], egui::Button::new("Align"))
                    .on_hover_text("Align Objects (Alt+A)\nAlign multiple objects along common coordinate axes.")
                    .clicked()
                {
                    state.show_align_dialog = !state.show_align_dialog;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.cutter_modal.is_some(), "Cutter"))
                    .on_hover_text("Interactive Direct Cutter (C)\nDirectly carve Box, Circle, Ngon, and Radial cuts into surfaces.")
                    .clicked()
                {
                    toggle_cutter = true;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.push_pull_tool, "Push-Pull"))
                    .on_hover_text("Direct Push-Pull (Shift+E)\nClick and drag any face to extrude or pocket along its normal.")
                    .clicked()
                {
                    toggle_push_pull = true;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.kitbash_modal.is_some(), "Kitbash"))
                    .on_hover_text("Hardware Kitbash Tool (K / Shift+K)\nStamp procedural mechanical fasteners and fittings onto geometry.")
                    .clicked()
                {
                    toggle_kitbash = true;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.curve_pen_active, "Curve"))
                    .on_hover_text("Bezier Curve Pen Tool (P)\nDraw 3D curves directly on the workplane with tangent handles.")
                    .clicked()
                {
                    state.curve_pen_active = !state.curve_pen_active;
                    if state.curve_pen_active {
                        state.curve_pen_points.clear();
                        state.curve_pen_is_closed = false;
                    }
                }
                ui.separator();
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.show_node_editor, "Nodes"))
                    .on_hover_text("Geometry Nodes Canvas\nOpen procedural modifier node network editor.")
                    .clicked()
                {
                    state.show_node_editor = !state.show_node_editor;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.show_uv_editor, "UV Map"))
                    .on_hover_text("2D UV Texture Editor\nUnwrap and edit UV coordinates for surface texturing.")
                    .clicked()
                {
                    state.show_uv_editor = !state.show_uv_editor;
                }
                if ui.add_sized([btn_w, 20.0], egui::SelectableLabel::new(state.show_script_console, "Console"))
                    .on_hover_text("Scripting Console (Rhai)\nExecute automation scripts and procedural modeling commands.")
                    .clicked()
                {
                    state.show_script_console = !state.show_script_console;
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
