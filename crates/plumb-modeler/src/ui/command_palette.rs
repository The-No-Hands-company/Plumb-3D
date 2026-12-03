//! Modeler-Native Command Palette (`Ctrl+Space` / `Ctrl+P`).

use app::state::{AppState, ModalEditKind};
use app::types::{InspectorTab, InteractionMode};
use app::ui::actions::UiActions;

/// Renders Plumb Modeler's searchable Command Palette.
pub fn draw_modeler_command_palette(state: &mut AppState, actions: &mut UiActions) {
    if !state.command_palette.is_open {
        return;
    }

    let mut close = false;
    let ctx = state.egui_ctx.clone();
    egui::Window::new("Modeler Command Palette")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
        .fixed_size(egui::vec2(420.0, 320.0))
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Search:");
                let resp = ui.text_edit_singleline(&mut state.command_palette.query);
                resp.request_focus();
            });
            ui.separator();

            let q = state.command_palette.query.to_lowercase();
            let items: Vec<(&str, &str, usize)> = vec![
                ("Modal Bevel (Interactive Width & Segments)", "Edit", 0),
                ("Modal Inset Faces", "Edit", 1),
                ("Modal Solidify (Interactive Thickness)", "Edit", 2),
                ("Modal Loop Cut (Interactive Multi-Cut)", "Edit", 13),
                ("Modal Edge Slide", "Edit", 14),
                ("Precision Numeric Transform (G/R/S)", "Object", 15),
                ("Add VDB Smooth Boolean Modifier", "Modifiers", 3),
                ("Open Align & Face-Mate Dialog", "Object", 4),
                ("Switch to Edit Mode", "Mode", 5),
                ("Switch to Object Mode", "Mode", 6),
                ("Enter CAD Sketch Mode", "CAD", 7),
                ("Open OpenVDB Volumetrics Inspector", "CAD", 8),
                ("Open 2D UV Editor", "UV", 9),
                ("Export Multi-Body 3MF (.3mf)", "Export", 10),
                ("Export Binary STL (.stl)", "Export", 11),
                ("Send Active Model to Plumb Sculptor", "Handoff", 12),
            ];

            egui::ScrollArea::vertical().show(ui, |ui| {
                for (label, cat, id) in items {
                    if !q.is_empty() && !label.to_lowercase().contains(&q) && !cat.to_lowercase().contains(&q) {
                        continue;
                    }
                    if ui.selectable_label(false, format!("[{}] {}", cat, label)).clicked() {
                        match id {
                            0 => state.start_modal_edit(ModalEditKind::Bevel),
                            1 => state.start_modal_edit(ModalEditKind::Inset),
                            2 => state.start_modal_edit(ModalEditKind::Solidify),
                            3 => {
                                actions.add_vdb_boolean_smooth_union = true;
                                state.inspector_tab = InspectorTab::Modifiers;
                                state.show_inspector = true;
                            }
                            4 => state.show_align_dialog = true,
                            5 => state.interaction_mode = InteractionMode::Edit,
                            6 => state.interaction_mode = InteractionMode::Object,
                            7 => state.interaction_mode = InteractionMode::Sketch,
                            8 => {
                                state.inspector_tab = InspectorTab::OpenVdb;
                                state.show_inspector = true;
                            }
                            9 => state.show_uv_editor = true,
                            10 => actions.export_3mf = true,
                            11 => actions.export_stl = true,
                            12 => app::ui::actions::handoff_to_app(state, "plumb-sculptor"),
                            13 => state.start_modal_edit(ModalEditKind::LoopCut),
                            14 => state.start_modal_edit(ModalEditKind::EdgeSlide),
                            15 => {
                                state.numeric_transform = Some(app::state::NumericTransformState {
                                    mode: render_viewport::GizmoMode::Translate,
                                    axis: None,
                                    buffer: String::new(),
                                });
                            }
                            _ => {}
                        }
                        close = true;
                    }
                }
            });
        });

    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.command_palette.is_open = false;
        state.command_palette.query.clear();
    }
}
