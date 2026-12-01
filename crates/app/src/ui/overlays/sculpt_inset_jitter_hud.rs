//! Face Inset + Surface Jitter + Polygroup Isolate/Delete HUD (v2.35.0).

use geo_kernel::{FaceInsetSettings, SurfaceJitterSettings};
use graph_engine::NodeData;

use crate::state::AppState;

enum InsetJitterOp {
    InsetFaces,
    SurfaceJitter,
    KeepPolygroup,
    DeleteMasked,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_inset_jitter_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<InsetJitterOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_inset_jitter_hud"))
        .fixed_pos(egui::pos2(610.0, 320.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(16, 22, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 225, 195, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ INSET / JITTER / GROUP FILTER")
                                    .size(9.8)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 225, 195)),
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

                        // ── Face Inset ─────────────────────────────────────
                        ui.label(
                            egui::RichText::new("PLANAR FACE INSET")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 225, 195)),
                        );
                        egui::Grid::new("face_inset_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Ratio").size(9.0));
                                ui.add(egui::Slider::new(&mut state.face_inset_ratio, 0.05..=0.85));
                                ui.end_row();
                                ui.label(egui::RichText::new("Depth").size(9.0));
                                ui.add(egui::Slider::new(&mut state.face_inset_depth, -0.5..=0.5));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Inset Unmasked Faces").size(9.0))
                            .on_hover_text("Inset faces and extrude recessed/raised caps")
                            .clicked()
                        {
                            op = Some(InsetJitterOp::InsetFaces);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Surface Jitter ─────────────────────────────────
                        ui.label(
                            egui::RichText::new("ORGANIC SURFACE JITTER")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 225, 195)),
                        );
                        egui::Grid::new("surface_jitter_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Amplitude").size(9.0));
                                ui.add(egui::Slider::new(&mut state.surface_jitter_amp, 0.005..=0.25));
                                ui.end_row();
                                ui.label(egui::RichText::new("Frequency").size(9.0));
                                ui.add(egui::Slider::new(&mut state.surface_jitter_freq, 1.0..=20.0));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Apply Surface Jitter").size(9.0))
                            .on_hover_text("Apply deterministic multi-frequency normal breakup")
                            .clicked()
                        {
                            op = Some(InsetJitterOp::SurfaceJitter);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Polygroup & Mask Delete ────────────────────────
                        ui.label(
                            egui::RichText::new("POLYGROUP & MASK DELETE")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 225, 195)),
                        );
                        egui::Grid::new("pg_filter_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Keep Group").size(9.0));
                                let mut gid = state.polygroup_filter_id as i32;
                                if ui.add(egui::Slider::new(&mut gid, 0..=15)).changed() {
                                    state.polygroup_filter_id = gid as u32;
                                }
                                ui.end_row();
                            });
                        ui.horizontal(|ui| {
                            if ui
                                .button(egui::RichText::new("Keep Only Group").size(9.0))
                                .on_hover_text("Delete all faces not belonging to Keep Group ID")
                                .clicked()
                            {
                                op = Some(InsetJitterOp::KeepPolygroup);
                            }
                            if ui
                                .button(egui::RichText::new("Delete Masked").size(9.0))
                                .on_hover_text("Delete all faces covered by sculpt mask (>= 0.5)")
                                .clicked()
                            {
                                op = Some(InsetJitterOp::DeleteMasked);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_inset_jitter_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Inset/Jitter: Select a mesh node first");
        return;
    };

    let inset_settings = FaceInsetSettings {
        inset_ratio: state.face_inset_ratio,
        depth: state.face_inset_depth,
        target_material_id: None,
    };
    let jitter_settings = SurfaceJitterSettings {
        amplitude: state.surface_jitter_amp,
        frequency: state.surface_jitter_freq,
        seed: 42,
    };
    let keep_gid = state.polygroup_filter_id;

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                InsetJitterOp::InsetFaces => {
                    let r = base_mesh.inset_faces_region(&inset_settings);
                    status_msg = format!(
                        "Face Inset: {} caps, {} rim quads",
                        r.inset_faces, r.rim_quads
                    );
                }
                InsetJitterOp::SurfaceJitter => {
                    let n = base_mesh.apply_surface_jitter(&jitter_settings);
                    status_msg = format!("Surface Jitter: {} vertices displaced", n);
                }
                InsetJitterOp::KeepPolygroup => {
                    let r = base_mesh.keep_only_polygroup(keep_gid);
                    status_msg = format!(
                        "Polygroup Filter: kept group {}, removed {} faces ({} left)",
                        keep_gid, r.removed_faces, r.remaining_faces
                    );
                }
                InsetJitterOp::DeleteMasked => {
                    let r = base_mesh.delete_masked_faces(0.5);
                    status_msg = format!(
                        "Delete Masked: removed {} faces ({} remaining)",
                        r.removed_faces, r.remaining_faces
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
