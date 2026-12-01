//! Panel Loops + Polypaint Curvature Baker + Mirror & Weld HUD (v2.31.0).

use geo_kernel::{
    Axis3D, MirrorWeldSettings, PanelLoopSettings, PolypaintCurvatureSettings,
};
use graph_engine::NodeData;

use crate::state::AppState;

enum PanelPaintOp {
    PanelLoops,
    BakePolypaintCurvature,
    MirrorWeld,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_panel_paint_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<PanelPaintOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_panel_paint_hud"))
        .fixed_pos(egui::pos2(895.0, 560.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 20, 18, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(100, 220, 160, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ PANELS / CURV PAINT / MIRROR WELD")
                                    .size(9.8)
                                    .strong()
                                    .color(egui::Color32::from_rgb(100, 220, 160)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("✕")
                                                    .size(9.5)
                                                    .color(egui::Color32::GRAY),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text("Close")
                                        .clicked()
                                    {
                                        close_hud = true;
                                    }
                                },
                            );
                        });
                        ui.separator();

                        // ── Panel Loops ────────────────────────────────────
                        ui.label(
                            egui::RichText::new("POLYGROUP PANEL LOOPS")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 160)),
                        );
                        egui::Grid::new("panel_loops_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Thickness").size(9.0));
                                ui.add(egui::Slider::new(&mut state.panel_loop_thickness, 0.01..=0.5));
                                ui.end_row();
                                ui.label(egui::RichText::new("Bevel Inset").size(9.0));
                                ui.add(egui::Slider::new(&mut state.panel_loop_bevel_inset, 0.0..=0.45));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Extrude Panel Loops").size(9.0))
                            .on_hover_text("Bevel and extrude panels by polygroup/material ID")
                            .clicked()
                        {
                            op = Some(PanelPaintOp::PanelLoops);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Polypaint Curvature Baker ──────────────────────
                        ui.label(
                            egui::RichText::new("POLYPAINT FROM CURVATURE")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 160)),
                        );
                        egui::Grid::new("polypaint_curv_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Contrast").size(9.0));
                                ui.add(egui::Slider::new(&mut state.polypaint_curv_contrast, 0.2..=10.0));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Bake Cavity/Ridge Paint").size(9.0))
                            .on_hover_text("Bake discrete curvature gradient into vertex polypaint")
                            .clicked()
                        {
                            op = Some(PanelPaintOp::BakePolypaintCurvature);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Mirror & Weld ──────────────────────────────────
                        ui.label(
                            egui::RichText::new("MIRROR & WELD")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 160)),
                        );
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Axis:").size(9.0));
                            for (idx, lbl) in ["X", "Y", "Z"].iter().enumerate() {
                                if ui
                                    .selectable_label(state.mirror_weld_axis_idx == idx, *lbl)
                                    .clicked()
                                {
                                    state.mirror_weld_axis_idx = idx;
                                }
                            }
                        });
                        ui.checkbox(&mut state.mirror_weld_keep_pos, "Keep +Side");
                        if ui
                            .button(egui::RichText::new("Mirror & Weld").size(9.0))
                            .on_hover_text("Bisect, mirror, and weld seam vertices across axis")
                            .clicked()
                        {
                            op = Some(PanelPaintOp::MirrorWeld);
                        }
                    });
                });
        });

    if close_hud {
        state.sculpt_panel_paint_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Panels/Paint: Select a mesh node first");
        return;
    };

    let panel_settings = PanelLoopSettings {
        thickness: state.panel_loop_thickness,
        bevel_inset: state.panel_loop_bevel_inset,
    };
    let curv_settings = PolypaintCurvatureSettings {
        contrast: state.polypaint_curv_contrast,
        ..Default::default()
    };
    let mirror_settings = MirrorWeldSettings {
        axis: match state.mirror_weld_axis_idx {
            1 => Axis3D::Y,
            2 => Axis3D::Z,
            _ => Axis3D::X,
        },
        keep_positive: state.mirror_weld_keep_pos,
        weld_tolerance: 1e-3,
    };

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                PanelPaintOp::PanelLoops => {
                    let r = base_mesh.apply_panel_loops(&panel_settings);
                    status_msg = format!(
                        "Panel Loops: {} panels, {} caps, {} seam quads",
                        r.panel_count, r.extruded_faces, r.seam_faces
                    );
                }
                PanelPaintOp::BakePolypaintCurvature => {
                    let painted = base_mesh.bake_polypaint_from_curvature(&curv_settings);
                    status_msg = format!("Polypaint Curvature: {} vertices painted", painted);
                }
                PanelPaintOp::MirrorWeld => {
                    let r = base_mesh.mirror_and_weld(&mirror_settings);
                    status_msg = format!(
                        "Mirror & Weld: {} seam verts welded ({} verts, {} faces)",
                        r.welded_seam_vertices, r.total_vertices, r.total_faces
                    );
                }
            }
            node.is_dirty = true;
        }
    }

    if !status_msg.is_empty() {
        state.set_status_message(status_msg);
        state.sync_gpu_meshes();
        state.window.request_redraw();
    }
}
