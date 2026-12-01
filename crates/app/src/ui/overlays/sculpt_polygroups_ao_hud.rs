//! Auto-Polygroups + Vertex AO Mask + Align & Ground-Snap HUD (v2.34.0).

use geo_kernel::{MeshAlignMode, PolygroupMode, VertexAoSettings};
use graph_engine::NodeData;

use crate::state::AppState;

enum PolygroupsAoOp {
    GroupNormals,
    GroupIslands,
    GroupChecker,
    BakeVertexAo,
    CenterOrigin,
    GroundY0,
    CenterXZGroundY0,
    NormalizeUnit,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_polygroups_ao_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<PolygroupsAoOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_polygroups_ao_hud"))
        .fixed_pos(egui::pos2(325.0, 320.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(22, 18, 12, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(240, 195, 65, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ POLYGROUPS / AO / ALIGN")
                                    .size(9.8)
                                    .strong()
                                    .color(egui::Color32::from_rgb(240, 195, 65)),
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

                        // ── Auto-Polygroups ────────────────────────────────
                        ui.label(
                            egui::RichText::new("AUTO POLYGROUPS")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 195, 65)),
                        );
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("By Normals").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::GroupNormals);
                            }
                            if ui.button(egui::RichText::new("By Islands").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::GroupIslands);
                            }
                            if ui.button(egui::RichText::new("Checker").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::GroupChecker);
                            }
                        });
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Vertex Ambient Occlusion ───────────────────────
                        ui.label(
                            egui::RichText::new("VERTEX AMBIENT OCCLUSION")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 195, 65)),
                        );
                        egui::Grid::new("vertex_ao_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Samples").size(9.0));
                                let mut s = state.vertex_ao_samples as i32;
                                if ui.add(egui::Slider::new(&mut s, 4..=32)).changed() {
                                    state.vertex_ao_samples = s as usize;
                                }
                                ui.end_row();
                                ui.label(egui::RichText::new("Max Dist").size(9.0));
                                ui.add(egui::Slider::new(&mut state.vertex_ao_max_dist, 0.1..=10.0));
                                ui.end_row();
                            });
                        ui.checkbox(&mut state.vertex_ao_to_mask, "Bake Crevice Mask");
                        ui.checkbox(&mut state.vertex_ao_to_paint, "Bake AO Polypaint");
                        if ui
                            .button(egui::RichText::new("Compute Vertex AO").size(9.0))
                            .on_hover_text("Cast hemisphere rays to compute AO mask & polypaint")
                            .clicked()
                        {
                            op = Some(PolygroupsAoOp::BakeVertexAo);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Align & Ground-Snap ────────────────────────────
                        ui.label(
                            egui::RichText::new("ALIGN & GROUND-SNAP")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(240, 195, 65)),
                        );
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Center").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::CenterOrigin);
                            }
                            if ui.button(egui::RichText::new("Ground Y=0").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::GroundY0);
                            }
                            if ui.button(egui::RichText::new("XZ+Y=0").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::CenterXZGroundY0);
                            }
                            if ui.button(egui::RichText::new("Unit Box").size(9.0)).clicked() {
                                op = Some(PolygroupsAoOp::NormalizeUnit);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_polygroups_ao_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Polygroups/AO: Select a mesh node first");
        return;
    };

    let ao_settings = VertexAoSettings {
        sample_count: state.vertex_ao_samples,
        max_distance: state.vertex_ao_max_dist,
        write_to_mask: state.vertex_ao_to_mask,
        write_to_polypaint: state.vertex_ao_to_paint,
    };

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                PolygroupsAoOp::GroupNormals => {
                    let r = base_mesh.auto_assign_polygroups(PolygroupMode::ByNormals);
                    status_msg = format!(
                        "Polygroups (Normals): {} groups across {} faces",
                        r.group_count, r.assigned_faces
                    );
                }
                PolygroupsAoOp::GroupIslands => {
                    let r = base_mesh.auto_assign_polygroups(PolygroupMode::ByIslands);
                    status_msg = format!(
                        "Polygroups (Islands): {} shells across {} faces",
                        r.group_count, r.assigned_faces
                    );
                }
                PolygroupsAoOp::GroupChecker => {
                    let r = base_mesh.auto_assign_polygroups(PolygroupMode::Checkerboard);
                    status_msg = format!(
                        "Polygroups (Checker): {} groups across {} faces",
                        r.group_count, r.assigned_faces
                    );
                }
                PolygroupsAoOp::BakeVertexAo => {
                    let r = base_mesh.compute_vertex_ao(&ao_settings);
                    status_msg = format!(
                        "Vertex AO: {} verts sampled (mean AO {:.3})",
                        r.sampled_vertices, r.mean_ao
                    );
                }
                PolygroupsAoOp::CenterOrigin => {
                    base_mesh.align_bounding_box(MeshAlignMode::CenterOrigin);
                    status_msg = "Aligned mesh center to world origin".to_string();
                }
                PolygroupsAoOp::GroundY0 => {
                    base_mesh.align_bounding_box(MeshAlignMode::GroundY0);
                    status_msg = "Snapped mesh base onto Y=0 ground plane".to_string();
                }
                PolygroupsAoOp::CenterXZGroundY0 => {
                    base_mesh.align_bounding_box(MeshAlignMode::CenterXZGroundY0);
                    status_msg = "Centered XZ & snapped base onto Y=0".to_string();
                }
                PolygroupsAoOp::NormalizeUnit => {
                    let r = base_mesh.align_bounding_box(MeshAlignMode::NormalizeUnitBox);
                    status_msg = format!("Normalized to 2m unit box (scale {:.4})", r.scale_applied);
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
