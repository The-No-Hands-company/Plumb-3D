//! Mesh Slice + ArrayMesh + Ridge Sharpen & Auto-Crease HUD (v2.29.0).

use core_math::Vec3;
use geo_kernel::{
    ArrayMeshMode, ArrayMeshSettings, Axis3D, RidgeSharpenSettings, SliceSettings,
};
use graph_engine::NodeData;

use crate::state::AppState;

enum SliceArrayOp {
    SliceY,
    SliceX,
    ApplyArray,
    SharpenRidges,
    AutoCreaseOnly,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_slice_array_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<SliceArrayOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_slice_array_hud"))
        .fixed_pos(egui::pos2(325.0, 560.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(12, 16, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(70, 200, 220, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ SLICE / ARRAY / RIDGE SHARPEN")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(70, 200, 220)),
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

                        // ── Mesh Slice ─────────────────────────────────────
                        ui.label(
                            egui::RichText::new("MESH SLICE (POLYGROUP SPLIT)")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(70, 200, 220)),
                        );
                        ui.checkbox(&mut state.slice_split_groups, "Split Material Groups");
                        ui.horizontal(|ui| {
                            if ui
                                .button(egui::RichText::new("Slice Y=0").size(9.0))
                                .on_hover_text("Slice mesh along XZ plane without discarding either side")
                                .clicked()
                            {
                                op = Some(SliceArrayOp::SliceY);
                            }
                            if ui
                                .button(egui::RichText::new("Slice X=0").size(9.0))
                                .on_hover_text("Slice mesh along YZ plane without discarding either side")
                                .clicked()
                            {
                                op = Some(SliceArrayOp::SliceX);
                            }
                        });
                        ui.add_space(4.0);
                        ui.separator();

                        // ── ArrayMesh ──────────────────────────────────────
                        ui.label(
                            egui::RichText::new("ARRAY MESH")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(70, 200, 220)),
                        );
                        ui.horizontal(|ui| {
                            let modes = ["Linear", "Radial", "Grid"];
                            for (idx, label) in modes.iter().enumerate() {
                                if ui
                                    .selectable_label(state.array_mode_idx == idx, *label)
                                    .clicked()
                                {
                                    state.array_mode_idx = idx;
                                }
                            }
                        });
                        egui::Grid::new("array_mesh_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Count").size(9.0));
                                let mut cnt = state.array_count as i32;
                                if ui.add(egui::Slider::new(&mut cnt, 1..=32)).changed() {
                                    state.array_count = cnt as usize;
                                }
                                ui.end_row();

                                if state.array_mode_idx == 1 {
                                    ui.label(egui::RichText::new("Radius").size(9.0));
                                    ui.add(egui::Slider::new(&mut state.array_radial_radius, 0.2..=10.0));
                                    ui.end_row();
                                } else {
                                    ui.label(egui::RichText::new("Offset X").size(9.0));
                                    ui.add(egui::Slider::new(&mut state.array_offset_x, -5.0..=5.0));
                                    ui.end_row();
                                }

                                ui.label(egui::RichText::new("Scale Step").size(9.0));
                                ui.add(egui::Slider::new(&mut state.array_scale_step, 0.5..=1.5));
                                ui.end_row();
                            });

                        if ui
                            .button(egui::RichText::new("Apply ArrayMesh").size(9.0))
                            .on_hover_text("Expand active mesh into instanced array")
                            .clicked()
                        {
                            op = Some(SliceArrayOp::ApplyArray);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Ridge Sharpen & Auto-Crease ────────────────────
                        ui.label(
                            egui::RichText::new("RIDGE SHARPEN & AUTO-CREASE")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(70, 200, 220)),
                        );
                        egui::Grid::new("ridge_sharpen_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.ridge_sharpen_strength, 0.05..=1.0));
                                ui.end_row();
                                ui.label(egui::RichText::new("Crease °").size(9.0));
                                ui.add(egui::Slider::new(&mut state.ridge_angle_threshold_deg, 10.0..=120.0));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui
                                .button(egui::RichText::new("Sharpen + Crease").size(9.0))
                                .on_hover_text("Sharpen surface ridges and mark crisp subdivision creases")
                                .clicked()
                            {
                                op = Some(SliceArrayOp::SharpenRidges);
                            }
                            if ui
                                .button(egui::RichText::new("Auto-Crease Only").size(9.0))
                                .on_hover_text("Tag edges exceeding dihedral angle threshold as creases")
                                .clicked()
                            {
                                op = Some(SliceArrayOp::AutoCreaseOnly);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_slice_array_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Slice/Array: Select a mesh node first");
        return;
    };

    let mode = match state.array_mode_idx {
        1 => ArrayMeshMode::Radial,
        2 => ArrayMeshMode::Grid,
        _ => ArrayMeshMode::Linear,
    };
    let slice_split = state.slice_split_groups;
    let array_settings = ArrayMeshSettings {
        mode,
        count: state.array_count,
        secondary_count: 2,
        offset: Vec3::new(state.array_offset_x, 0.0, 0.0),
        secondary_offset: Vec3::new(0.0, 0.0, state.array_offset_x),
        rotation_step_deg: Vec3::ZERO,
        scale_step: Vec3::splat(state.array_scale_step),
        radial_axis: Axis3D::Y,
        radial_radius: state.array_radial_radius,
    };
    let ridge_strength = state.ridge_sharpen_strength;
    let ridge_angle = state.ridge_angle_threshold_deg;

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                SliceArrayOp::SliceY => {
                    let r = base_mesh.slice_plane(&SliceSettings {
                        plane_origin: Vec3::ZERO,
                        plane_normal: Vec3::Y,
                        split_material_groups: slice_split,
                    });
                    status_msg = format!(
                        "Slice Y=0: {} cut verts, {} split faces (+{}, -{})",
                        r.cut_vertex_count,
                        r.split_face_count,
                        r.positive_faces.len(),
                        r.negative_faces.len()
                    );
                }
                SliceArrayOp::SliceX => {
                    let r = base_mesh.slice_plane(&SliceSettings {
                        plane_origin: Vec3::ZERO,
                        plane_normal: Vec3::X,
                        split_material_groups: slice_split,
                    });
                    status_msg = format!(
                        "Slice X=0: {} cut verts, {} split faces (+{}, -{})",
                        r.cut_vertex_count,
                        r.split_face_count,
                        r.positive_faces.len(),
                        r.negative_faces.len()
                    );
                }
                SliceArrayOp::ApplyArray => {
                    let r = base_mesh.apply_array_mesh(&array_settings);
                    status_msg = format!(
                        "ArrayMesh: {} instances ({} verts, {} faces)",
                        r.instance_count, r.total_vertices, r.total_faces
                    );
                }
                SliceArrayOp::SharpenRidges => {
                    let r = base_mesh.sharpen_ridges_and_auto_crease(&RidgeSharpenSettings {
                        strength: ridge_strength,
                        angle_threshold_deg: ridge_angle,
                        sharpen_ridges: true,
                        mark_creases: true,
                        ..Default::default()
                    });
                    status_msg = format!(
                        "Ridge Sharpen: {} verts displaced, {} creases tagged (max {:.1}°)",
                        r.displaced_vertices, r.creased_edges, r.max_dihedral_deg
                    );
                }
                SliceArrayOp::AutoCreaseOnly => {
                    let r = base_mesh.sharpen_ridges_and_auto_crease(&RidgeSharpenSettings {
                        strength: 0.0,
                        angle_threshold_deg: ridge_angle,
                        sharpen_ridges: false,
                        mark_creases: true,
                        ..Default::default()
                    });
                    status_msg = format!(
                        "Auto-Crease: {} edges tagged (threshold {:.1}°, max {:.1}°)",
                        r.creased_edges, ridge_angle, r.max_dihedral_deg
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
