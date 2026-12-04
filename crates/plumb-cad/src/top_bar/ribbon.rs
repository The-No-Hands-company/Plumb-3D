//! Viewport ribbon header for Plumb CAD.

use app::state::AppState;
use app::types::{InteractionMode, SnapTarget};
use app::ui::theme::ThemeTokens;
use geo_kernel::UnitType;
use crate::cad_tools::{is_cad_tools_open, toggle_cad_tools_open};

pub(super) fn draw_cad_ribbon(state: &mut AppState, ctx: &egui::Context, tokens: &ThemeTokens) {
    egui::TopBottomPanel::top("viewport_ribbon_header")
        .frame(tokens.header_frame())
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_label(state.show_inspector, "Inspector")
                        .clicked()
                        .then(|| state.show_inspector = !state.show_inspector);
                    ui.selectable_label(state.show_outliner, "Outliner")
                        .clicked()
                        .then(|| state.show_outliner = !state.show_outliner);
                    ui.selectable_label(state.show_viewport_hud, "HUD")
                        .clicked()
                        .then(|| state.show_viewport_hud = !state.show_viewport_hud);
                    ui.selectable_label(state.show_left_toolbar, "Tools")
                        .clicked()
                        .then(|| state.show_left_toolbar = !state.show_left_toolbar);
                });

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("MODE:")
                            .small()
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Object, "Object");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Sketch, "Sketch");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Edit, "Edit");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::CurveEdit, "Curve");
                    ui.separator();

                    let grid_lbl = state
                        .camera
                        .adaptive_grid_label_in_unit(state.unit_scale(), state.unit_suffix());
                    ui.menu_button(
                        format!("Unit: {} (Grid {})", state.unit_suffix(), grid_lbl),
                        |ui| {
                            for (lbl, u, snap_m) in [
                                ("Millimeters (mm)", UnitType::Mm, 0.005_f32),
                                ("Centimeters (cm)", UnitType::Cm, 0.01),
                                ("Meters (m)", UnitType::M, 0.1),
                                ("Inches (in)", UnitType::In, 0.0254),
                            ] {
                                if ui.selectable_label(state.scene_unit == u, lbl).clicked() {
                                    state.scene_unit = u;
                                    state.grid_snap_size = snap_m;
                                    ui.close_menu();
                                }
                            }
                        },
                    );

                    if ui.selectable_label(state.snap_enabled, "Snap").clicked() {
                        state.snap_enabled = !state.snap_enabled;
                        if state.snap_enabled {
                            state.snap_target = SnapTarget::Grid;
                        }
                    }
                    if ui.selectable_label(state.measure_tool.active, "Measure").clicked() {
                        state.measure_tool.active = !state.measure_tool.active;
                    }
                    if ui.selectable_label(state.section_cut.enabled, "Section").clicked() {
                        app::ui::overlays::measure_overlay::toggle_section_cut(state);
                    }
                    ui.toggle_value(&mut state.show_wireframe, "Wire");
                    ui.toggle_value(&mut state.show_grid, "Grid");
                    if ui.selectable_label(is_cad_tools_open(), "Solid Features").clicked() {
                        toggle_cad_tools_open();
                    }
                });
            });
        });
}
