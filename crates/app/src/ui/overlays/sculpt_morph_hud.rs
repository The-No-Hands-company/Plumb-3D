//! Morph Target Floating HUD (v2.5.0).
//!
//! Provides instant-access management of the morph target stack from the sculpt canvas:
//! record named snapshots, blend sculpted shapes toward stored baselines,
//! and erase strokes back toward the stored mesh state with a live weight slider.
//! Keyboard shortcut: T = Record Base, Ctrl+T = Erase strokes to active target.

use graph_engine::NodeData;

use crate::state::AppState;

/// Records the current active mesh as a new named morph target.
pub fn record_morph_target(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Morph Target: Select a mesh node first");
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        state.set_status_message("Morph Target: Active object is not a mesh");
        return;
    };
    let count = state.morph_targets.len() + 1;
    let name = format!("Morph Base {}", count);
    let id = state.morph_targets.record(&name, base_mesh);
    state.set_status_message(format!("Morph Target recorded: \"{}\" (ID {})", name, id));
    state.window.request_redraw();
}

/// Applies all weighted morph target blends to the active mesh (bakes the blend).
pub fn apply_morph_blend(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    state.morph_targets.apply_to_mesh(base_mesh);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Morph blend applied to mesh");
    state.window.request_redraw();
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_morph_hud_active {
        return;
    }

    let screen_w = state.surface_config.width as f32;
    let hud_x = (screen_w - 220.0).max(10.0);
    let hud_pos = egui::pos2(hud_x, 50.0);
    let mut close_hud = false;
    let mut trigger_record = false;
    let mut trigger_apply = false;
    let mut remove_id: Option<u64> = None;
    let mut set_active_id: Option<u64> = None;

    egui::Area::new(egui::Id::new("sculpt_morph_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 22, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(100, 215, 130, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⟲ MORPH TARGETS")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(100, 215, 130)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                        )
                                        .frame(false),
                                    )
                                    .on_hover_text("Close HUD")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();
                        ui.add_space(2.0);

                        if ui
                            .button(egui::RichText::new("+ Record Base [T]").size(10.0).color(
                                egui::Color32::from_rgb(160, 255, 150),
                            ))
                            .on_hover_text("Snapshot current mesh as a morph target baseline (T)")
                            .clicked()
                        {
                            trigger_record = true;
                        }

                        ui.add_space(3.0);

                        if state.morph_targets.is_empty() {
                            ui.label(
                                egui::RichText::new(
                                    "No targets yet. Click + Record Base to begin.",
                                )
                                .small()
                                .weak(),
                            );
                        } else {
                            let active_id = state.morph_targets.active_id;
                            for target in state.morph_targets.targets_mut() {
                                let is_active = Some(target.id) == active_id;
                                ui.horizontal(|ui| {
                                    let mark = if is_active { "●" } else { "○" };
                                    if ui
                                        .small_button(format!("{} {}", mark, target.name))
                                        .on_hover_text("Set as active morph target")
                                        .clicked()
                                    {
                                        set_active_id = Some(target.id);
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui
                                            .small_button(
                                                egui::RichText::new("×").color(egui::Color32::GRAY),
                                            )
                                            .on_hover_text("Delete morph target")
                                            .clicked()
                                        {
                                            remove_id = Some(target.id);
                                        }
                                    });
                                });
                                ui.add(
                                    egui::Slider::new(&mut target.weight, 0.0..=1.0)
                                        .text("Blend")
                                        .step_by(0.01),
                                );
                                ui.add_space(2.0);
                            }

                            if ui
                                .button("Apply Blend to Mesh")
                                .on_hover_text("Bake weighted morph blend into mesh vertex positions")
                                .clicked()
                            {
                                trigger_apply = true;
                            }
                        }

                        ui.add_space(3.0);
                        ui.separator();
                        ui.label(
                            egui::RichText::new("T: Record | Ctrl+T: Erase to base")
                                .size(8.5)
                                .weak(),
                        );
                    });
                });
        });

    // Post-render state mutations (after egui borrow released)
    if let Some(id) = remove_id {
        state.morph_targets.remove(id);
    }
    if let Some(id) = set_active_id {
        state.morph_targets.active_id = Some(id);
    }
    if close_hud {
        state.sculpt_morph_hud_active = false;
        state.window.request_redraw();
    }
    if trigger_record {
        record_morph_target(state);
    }
    if trigger_apply {
        apply_morph_blend(state);
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::SculptMorphTargetStack;

    #[test]
    fn test_sculpt_morph_target_stack_lifecycle() {
        let stack = SculptMorphTargetStack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert!(stack.active().is_none());
    }
}
