//! Polypaint Floating HUD (v2.6.0).
//!
//! Provides a quick-access colour picker and mode selector for ZBrush-style
//! per-vertex colour painting directly in sculpt mode.
//! Keyboard shortcut: C = Toggle Polypaint mode, Shift+C = Flood fill.

use geo_kernel::PolyPaintMode;
use graph_engine::NodeData;

use crate::state::AppState;

/// Flood-fills the active mesh with the current polypaint colour.
pub fn polypaint_fill(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Polypaint Fill: Select a mesh node first");
        return;
    };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else {
        state.set_status_message("Polypaint Fill: Active object is not a mesh");
        return;
    };
    base_mesh.fill_polypaint(state.polypaint_settings.color);
    node.is_dirty = true;
    state.sync_gpu_meshes();
    state.set_status_message("Polypaint: Flood fill applied");
    state.window.request_redraw();
}

pub fn render(state: &mut AppState) {
    if !state.polypaint_active {
        return;
    }

    let screen_w = state.surface_config.width as f32;
    let hud_x = (screen_w - 220.0).max(10.0);
    let hud_pos = egui::pos2(hud_x, 260.0);
    let mut close_hud = false;
    let mut trigger_fill = false;

    // Extract fields we need to avoid multiple borrows of state
    let mut settings_copy = state.polypaint_settings.clone();

    egui::Area::new(egui::Id::new("sculpt_polypaint_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Tooltip)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 18, 22, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(255, 140, 70, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("🎨 POLYPAINT")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(255, 160, 80)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                    ).frame(false))
                                    .on_hover_text("Close HUD")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });

                        ui.separator();
                        ui.add_space(2.0);

                        // Mode selector
                        ui.label(egui::RichText::new("Mode:").size(9.5).strong());
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut settings_copy.mode, PolyPaintMode::Paint, "Paint");
                            ui.selectable_value(&mut settings_copy.mode, PolyPaintMode::Smear, "Smear");
                            ui.selectable_value(&mut settings_copy.mode, PolyPaintMode::Blur,  "Blur");
                            ui.selectable_value(&mut settings_copy.mode, PolyPaintMode::Erase, "Erase");
                        });

                        ui.add_space(3.0);

                        // Colour picker (compact)
                        ui.label(egui::RichText::new("Colour:").size(9.5).strong());
                        let c = &mut settings_copy.color;
                        let mut egui_col = egui::Color32::from_rgba_unmultiplied(
                            (c[0] * 255.0) as u8,
                            (c[1] * 255.0) as u8,
                            (c[2] * 255.0) as u8,
                            (c[3] * 255.0) as u8,
                        );
                        if ui.color_edit_button_srgba(&mut egui_col).changed() {
                            let [r, g, b, a] = egui_col.to_array();
                            c[0] = r as f32 / 255.0;
                            c[1] = g as f32 / 255.0;
                            c[2] = b as f32 / 255.0;
                            c[3] = a as f32 / 255.0;
                        }

                        ui.add_space(2.0);

                        ui.add(
                            egui::Slider::new(&mut settings_copy.radius, 0.05..=3.0)
                                .text("Radius")
                                .step_by(0.05),
                        );
                        ui.add(
                            egui::Slider::new(&mut settings_copy.strength, 0.01..=1.0)
                                .text("Strength")
                                .step_by(0.01),
                        );

                        ui.add_space(3.0);

                        if ui
                            .button("Flood Fill [Shift+C]")
                            .on_hover_text("Fill all vertices with the current colour (Shift+C)")
                            .clicked()
                        {
                            trigger_fill = true;
                        }

                        ui.add_space(3.0);
                        ui.separator();
                        ui.label(egui::RichText::new("C: Toggle | Shift+C: Flood fill").size(8.5).weak());
                    });
                });
        });

    // Write settings back
    state.polypaint_settings = settings_copy;

    if close_hud {
        state.polypaint_active = false;
        state.window.request_redraw();
    }
    if trigger_fill {
        polypaint_fill(state);
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::PolyPaintSettings;

    #[test]
    fn test_polypaint_settings_default() {
        let s = PolyPaintSettings::default();
        assert!(s.radius > 0.0);
        assert!(s.strength > 0.0);
        assert_eq!(s.color[3], 1.0);
    }
}
