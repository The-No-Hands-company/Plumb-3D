//! Solidify Shell + Non-Linear Deformers + Shrinkwrap Conform HUD (v2.30.0).

use geo_kernel::{
    Axis3D, NonlinearDeformKind, NonlinearDeformSettings, ShrinkwrapSettings, SolidifySettings,
};
use graph_engine::NodeData;

use crate::state::AppState;

enum SolidifyDeformOp {
    Solidify,
    NonlinearDeform,
    ShrinkwrapToPrev,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_solidify_deform_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<SolidifyDeformOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_solidify_deform_hud"))
        .fixed_pos(egui::pos2(610.0, 560.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(20, 14, 18, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(240, 150, 70, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ SOLIDIFY / DEFORM / SHRINKWRAP")
                                    .size(10.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(240, 150, 70)),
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

                        // ── Shell / Solidify ───────────────────────────────
                        ui.label(
                            egui::RichText::new("SHELL / SOLIDIFY THICKNESS")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 150, 70)),
                        );
                        egui::Grid::new("solidify_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Thickness").size(9.0));
                                ui.add(egui::Slider::new(&mut state.solidify_thickness, 0.01..=1.0));
                                ui.end_row();
                                ui.label(egui::RichText::new("Bias").size(9.0));
                                ui.add(egui::Slider::new(&mut state.solidify_bias, -1.0..=1.0));
                                ui.end_row();
                            });
                        ui.checkbox(&mut state.solidify_fill_rim, "Stitch Boundary Rim");
                        if ui
                            .button(egui::RichText::new("Solidify Shell").size(9.0))
                            .on_hover_text("Offset shell into watertight solid with rim walls")
                            .clicked()
                        {
                            op = Some(SolidifyDeformOp::Solidify);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Non-Linear Deformers ───────────────────────────
                        ui.label(
                            egui::RichText::new("NON-LINEAR DEFORMER")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 150, 70)),
                        );
                        ui.horizontal(|ui| {
                            for (idx, lbl) in ["Twist", "Bend", "Taper", "Spherize"].iter().enumerate() {
                                if ui
                                    .selectable_label(state.nonlinear_deform_kind_idx == idx, *lbl)
                                    .clicked()
                                {
                                    state.nonlinear_deform_kind_idx = idx;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Axis:").size(9.0));
                            for (idx, lbl) in ["X", "Y", "Z"].iter().enumerate() {
                                if ui
                                    .selectable_label(state.nonlinear_deform_axis_idx == idx, *lbl)
                                    .clicked()
                                {
                                    state.nonlinear_deform_axis_idx = idx;
                                }
                            }
                        });
                        egui::Grid::new("nonlinear_deform_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Amount").size(9.0));
                                let range = if state.nonlinear_deform_kind_idx <= 1 {
                                    -180.0..=180.0
                                } else {
                                    -2.0..=2.0
                                };
                                ui.add(egui::Slider::new(&mut state.nonlinear_deform_amount, range));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Apply Deformer").size(9.0))
                            .on_hover_text("Apply non-linear deformer respecting sculpt mask")
                            .clicked()
                        {
                            op = Some(SolidifyDeformOp::NonlinearDeform);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Shrinkwrap Conform ─────────────────────────────
                        ui.label(
                            egui::RichText::new("SHRINKWRAP CONFORM")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 150, 70)),
                        );
                        egui::Grid::new("shrinkwrap_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.shrinkwrap_strength, 0.05..=1.0));
                                ui.end_row();
                                ui.label(egui::RichText::new("Offset").size(9.0));
                                ui.add(egui::Slider::new(&mut state.shrinkwrap_offset, -0.5..=0.5));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Conform to Prev Node").size(9.0))
                            .on_hover_text("Project unmasked vertices onto previously selected mesh")
                            .clicked()
                        {
                            op = Some(SolidifyDeformOp::ShrinkwrapToPrev);
                        }
                    });
                });
        });

    if close_hud {
        state.sculpt_solidify_deform_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Solidify/Deform: Select a mesh node first");
        return;
    };

    let solidify_settings = SolidifySettings {
        thickness: state.solidify_thickness,
        offset_bias: state.solidify_bias,
        fill_rim: state.solidify_fill_rim,
    };
    let deform_settings = NonlinearDeformSettings {
        kind: match state.nonlinear_deform_kind_idx {
            1 => NonlinearDeformKind::Bend,
            2 => NonlinearDeformKind::Taper,
            3 => NonlinearDeformKind::Spherize,
            _ => NonlinearDeformKind::Twist,
        },
        axis: match state.nonlinear_deform_axis_idx {
            0 => Axis3D::X,
            2 => Axis3D::Z,
            _ => Axis3D::Y,
        },
        amount: state.nonlinear_deform_amount,
    };
    let shrink_settings = ShrinkwrapSettings {
        strength: state.shrinkwrap_strength,
        offset: state.shrinkwrap_offset,
        max_distance: None,
    };

    let target_mesh = if matches!(operation, SolidifyDeformOp::ShrinkwrapToPrev) {
        state.previous_selected_node.and_then(|pid| {
            state.scene.nodes.get(pid).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.clone()),
                _ => None,
            })
        })
    } else {
        None
    };

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                SolidifyDeformOp::Solidify => {
                    let r = base_mesh.solidify_shell(&solidify_settings);
                    status_msg = format!(
                        "Solidify: {} outer + {} inner + {} rim faces ({} verts)",
                        r.outer_faces, r.inner_faces, r.rim_faces, r.total_vertices
                    );
                }
                SolidifyDeformOp::NonlinearDeform => {
                    let count = base_mesh.apply_nonlinear_deform(&deform_settings);
                    status_msg = format!("Non-Linear Deform: {} vertices updated", count);
                }
                SolidifyDeformOp::ShrinkwrapToPrev => {
                    if let Some(ref target) = target_mesh {
                        let r = base_mesh.shrinkwrap_to_target(target, &shrink_settings);
                        status_msg = format!(
                            "Shrinkwrap: {} verts conformed (avg disp {:.4})",
                            r.projected_vertices, r.average_displacement
                        );
                    } else {
                        status_msg = "Shrinkwrap: Select target node first, then active mesh"
                            .to_string();
                    }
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
