use crate::state::AppState;
use crate::ui::actions::UiActions;
use graph_engine::{NodeData, NodeId};

mod add_menu;
mod editors_a;
mod editors_b;

pub fn draw_modifiers_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    actions: &mut UiActions,
    sel_id: NodeId,
    available_mesh_ids: &[(NodeId, String)],
    available_curve_names: &[String],
) {
    let can_capture = state.selected_node.is_some() && state.previous_selected_node.is_some();
    let cur_frame = state.animation.current_frame;
    let mut convert_stack_to_graph = false;
    let (scene, animation) = (&mut state.scene, &mut state.animation);

    if let Some(node) = scene.nodes.get_mut(sel_id) {
        ui.heading("Modifier Stack");
        let node_name = &node.name;

        if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
            ui.horizontal(|ui| {
                add_menu::draw_add_modifier_menu(ui, actions);
            });

            ui.separator();
            let mod_count = modifier_stack.modifiers().len();
            for (i, modifier) in modifier_stack.modifiers_mut().iter_mut().enumerate() {
                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        let mut enabled = modifier.is_enabled();
                                        if ui.checkbox(&mut enabled, "").changed() {
                                            modifier.set_enabled(enabled);
                                        }
                                        ui.label(egui::RichText::new(format!("{}. {}", i + 1, modifier.name())).strong());
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("X").on_hover_text("Delete modifier").clicked() {
                                                actions.remove_modifier_idx = Some(i);
                                            }
                                            if ui.small_button("Apply").on_hover_text("Bake modifier into base mesh").clicked() {
                                                actions.apply_modifier_idx = Some((i, modifier.name().to_string()));
                                            }
                                            if ui.small_button("Dup").on_hover_text("Duplicate modifier").clicked() {
                                                actions.duplicate_modifier_idx = Some(i);
                                            }
                                            if i + 1 < mod_count && ui.small_button("▼").on_hover_text("Move Down").clicked() {
                                                actions.reorder_modifier = Some((i, i + 1));
                                            }
                                            if i > 0 && ui.small_button("▲").on_hover_text("Move Up").clicked() {
                                                actions.reorder_modifier = Some((i, i - 1));
                                            }
                                        });
                                    });

                                    editors_a::draw_modifier_params_primary(
                                        ui,
                                        modifier.as_mut(),
                                        actions,
                                        i,
                                        node_name,
                                        available_mesh_ids,
                                        available_curve_names,
                                    );
                                    editors_b::draw_modifier_params_secondary(
                                        ui,
                                        modifier.as_mut(),
                                        actions,
                                        animation,
                                        sel_id,
                                        cur_frame,
                                        i,
                                        can_capture,
                                    );
                                });
            }
            if !modifier_stack.modifiers().is_empty() {
                ui.horizontal(|ui| {
                    if ui
                        .button("Collapse All Modifiers")
                        .on_hover_text("Bake entire stack into base mesh")
                        .clicked()
                    {
                        actions.collapse_modifiers = true;
                    }
                    if ui
                        .button("Convert Stack -> Node Graph")
                        .on_hover_text("Expose this Modifier Stack in the Visual Geometry Node Graph")
                        .clicked()
                    {
                        convert_stack_to_graph = true;
                    }
                });
            }
        }
    }

    if convert_stack_to_graph {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh {
                base_mesh,
                modifier_stack,
                ..
            } = &node.data
            {
                state.geo_node_graph =
                    geo_nodes::GeoNodeGraph::from_modifier_stack(modifier_stack, Some(base_mesh));
            }
        }
    }
}
