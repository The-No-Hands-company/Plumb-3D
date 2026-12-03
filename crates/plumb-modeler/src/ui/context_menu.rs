//! Modeler-Native Right-Click Context Menu.

use app::state::{AppState, ModalEditKind};
use app::types::{InspectorTab, InteractionMode};
use app::ui::actions::UiActions;

/// Renders Plumb Modeler's context-sensitive RMB menu for Object, Edit, and Sketch modes.
pub fn draw_modeler_context_menu(state: &mut AppState, actions: &mut UiActions) {
    if !state.show_context_menu {
        return;
    }
    let Some(pos) = state.context_menu_pos else {
        return;
    };

    let mut close_menu = false;
    let ctx = state.egui_ctx.clone();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let max_x = (state.surface_config.width as f32 - 240.0).max(8.0);
    let max_y = (state.surface_config.height as f32 - 360.0).max(8.0);
    let clamped_x = pos.0.clamp(8.0, max_x);
    let clamped_y = pos.1.clamp(8.0, max_y);
    let is_mesh_selected = state
        .selected_node
        .and_then(|id| state.scene.nodes.get(id))
        .is_some_and(|n| matches!(n.data, graph_engine::NodeData::Mesh { .. }));

    egui::Area::new(egui::Id::new("modeler_rmb_context_menu"))
        .fixed_pos(egui::pos2(clamped_x, clamped_y))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            let frame = tokens.floating_frame(&ctx, egui::Margin::symmetric(10.0, 8.0));
            let response = frame.show(ui, |ui| {
                ui.set_min_width(220.0);
                let mode_tag = match state.interaction_mode {
                    InteractionMode::Object => "[Object Mode]",
                    InteractionMode::Edit => "[Edit Mode]",
                    InteractionMode::Sketch => "[CAD Sketch]",
                    InteractionMode::Sculpt => "[Sculpt]",
                    _ => "[Modeling]",
                };
                ui.label(
                    egui::RichText::new(mode_tag)
                        .strong()
                        .color(egui::Color32::from_rgb(100, 185, 255)),
                );
                ui.separator();

                if state.interaction_mode == InteractionMode::Object {
                    if ui.button("Enter Edit Mode (Tab)").clicked() {
                        state.interaction_mode = InteractionMode::Edit;
                        close_menu = true;
                    }
                    if ui.button("Enter CAD Sketch Mode (S)").clicked() {
                        state.interaction_mode = InteractionMode::Sketch;
                        close_menu = true;
                    }
                } else if ui.button("Return to Object Mode (Tab)").clicked() {
                    state.interaction_mode = InteractionMode::Object;
                    close_menu = true;
                }

                if state.selected_node.is_some() {
                    if is_mesh_selected {
                        ui.separator();
                        ui.label(egui::RichText::new("Interactive Modal Tools").small().weak());
                        if ui.button("Modal Bevel (Width + Segments)").clicked() {
                            state.start_modal_edit(ModalEditKind::Bevel);
                            close_menu = true;
                        }
                        if ui.button("Modal Inset Faces").clicked() {
                            state.start_modal_edit(ModalEditKind::Inset);
                            close_menu = true;
                        }
                        if ui.button("Modal Solidify (Thickness)").clicked() {
                            state.start_modal_edit(ModalEditKind::Solidify);
                            close_menu = true;
                        }
                        if ui.button("Modal Loop Cut (Scroll Cuts)").clicked() {
                            state.start_modal_edit(ModalEditKind::LoopCut);
                            close_menu = true;
                        }
                        if ui.button("Modal Edge Slide").clicked() {
                            state.start_modal_edit(ModalEditKind::EdgeSlide);
                            close_menu = true;
                        }

                        ui.separator();
                        if ui.button("+ Add VDB Smooth Boolean").clicked() {
                            actions.add_vdb_boolean_smooth_union = true;
                            state.inspector_tab = InspectorTab::Modifiers;
                            state.show_inspector = true;
                            close_menu = true;
                        }
                        if ui.button("Open 2D UV Editor...").clicked() {
                            state.show_uv_editor = true;
                            close_menu = true;
                        }
                    } else {
                        ui.separator();
                    }
                    if ui.button("Numeric Transform (G + X/Y/Z + Val)").clicked() {
                        state.numeric_transform = Some(app::state::NumericTransformState {
                            mode: render_viewport::GizmoMode::Translate,
                            axis: None,
                            buffer: String::new(),
                        });
                        close_menu = true;
                    }
                    if ui.button("Align & Face-Mate Objects...").clicked() {
                        state.show_align_dialog = true;
                        close_menu = true;
                    }
                }

                ui.separator();
                if ui.button("Toggle 2-Point Measure Tape").clicked() {
                    state.measure_tool.active = !state.measure_tool.active;
                    close_menu = true;
                }
                if ui.button("Toggle CAD Section Cut").clicked() {
                    app::ui::overlays::measure_overlay::toggle_section_cut(state);
                    close_menu = true;
                }
                if ui.button("Export Multi-Body 3MF (.3mf)...").clicked() {
                    actions.export_3mf = true;
                    close_menu = true;
                }
                if ui.button("Send to Plumb Sculptor...").clicked() {
                    app::ui::actions::handoff_to_app(state, "plumb-sculptor");
                    close_menu = true;
                }
            });

            if ctx.input(|i| i.pointer.any_pressed())
                && !response.response.rect.contains(
                    ctx.input(|i| i.pointer.interact_pos().unwrap_or_default()),
                )
            {
                close_menu = true;
            }
        });

    if close_menu || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.show_context_menu = false;
    }
}
