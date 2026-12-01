//! UV Relax + Attribute Transfer + Flat Subdivide HUD (v2.33.0).

use geo_kernel::{AttributeTransferSettings, UvSmoothSettings};
use graph_engine::NodeData;

use crate::state::AppState;

enum UvTransferOp {
    SmoothUv,
    TransferFromPrev,
    FlatSubdivide,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_uv_transfer_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<UvTransferOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_uv_transfer_hud"))
        .fixed_pos(egui::pos2(40.0, 320.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(16, 20, 28, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(120, 175, 255, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ UV RELAX / TRANSFER / FLAT SUBDIV")
                                    .size(9.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(120, 175, 255)),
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

                        // ── UV Smooth ──────────────────────────────────────
                        ui.label(
                            egui::RichText::new("UV LAPLACIAN RELAX")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(120, 175, 255)),
                        );
                        egui::Grid::new("uv_smooth_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Iterations").size(9.0));
                                let mut iters = state.uv_smooth_iters as i32;
                                if ui.add(egui::Slider::new(&mut iters, 1..=20)).changed() {
                                    state.uv_smooth_iters = iters as usize;
                                }
                                ui.end_row();
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.uv_smooth_strength, 0.05..=1.0));
                                ui.end_row();
                            });
                        ui.checkbox(&mut state.uv_smooth_pin_borders, "Pin UV Borders");
                        if ui
                            .button(egui::RichText::new("Relax UV Coordinates").size(9.0))
                            .on_hover_text("Laplacian-relax 2D UV coordinates while pinning seams")
                            .clicked()
                        {
                            op = Some(UvTransferOp::SmoothUv);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Attribute Transfer ─────────────────────────────
                        ui.label(
                            egui::RichText::new("ATTRIBUTE TRANSFER (FROM PREV)")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(120, 175, 255)),
                        );
                        ui.checkbox(&mut state.transfer_polypaint, "Transfer Polypaint RGBA");
                        ui.checkbox(&mut state.transfer_mask, "Transfer Sculpt Mask");
                        if ui
                            .button(egui::RichText::new("Transfer From Prev Node").size(9.0))
                            .on_hover_text("Transfer polypaint/mask from previously selected mesh")
                            .clicked()
                        {
                            op = Some(UvTransferOp::TransferFromPrev);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Flat Hard-Surface Subdivide ────────────────────
                        ui.label(
                            egui::RichText::new("FLAT SILHOUETTE SUBDIVIDE")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(120, 175, 255)),
                        );
                        if ui
                            .button(egui::RichText::new("Flat Subdivide Once").size(9.0))
                            .on_hover_text("Subdivide into quads without smoothing sharp silhouettes")
                            .clicked()
                        {
                            op = Some(UvTransferOp::FlatSubdivide);
                        }
                    });
                });
        });

    if close_hud {
        state.sculpt_uv_transfer_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("UV/Transfer: Select a mesh node first");
        return;
    };

    let uv_settings = UvSmoothSettings {
        iterations: state.uv_smooth_iters,
        strength: state.uv_smooth_strength,
        pin_borders: state.uv_smooth_pin_borders,
        respect_mask: true,
    };
    let transfer_settings = AttributeTransferSettings {
        transfer_polypaint: state.transfer_polypaint,
        transfer_mask: state.transfer_mask,
        transfer_uv: false,
        max_distance: None,
    };

    let source_mesh = if matches!(operation, UvTransferOp::TransferFromPrev) {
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
                UvTransferOp::SmoothUv => {
                    let n = base_mesh.smooth_uv_coordinates(&uv_settings);
                    status_msg = format!("UV Relax: {} vertices updated", n);
                }
                UvTransferOp::TransferFromPrev => {
                    if let Some(ref src) = source_mesh {
                        let r = base_mesh.transfer_attributes_from(src, &transfer_settings);
                        status_msg = format!(
                            "Attribute Transfer: {} verts updated (avg dist {:.4})",
                            r.transferred_vertices, r.average_distance
                        );
                    } else {
                        status_msg = "Attribute Transfer: Select source mesh first, then target"
                            .to_string();
                    }
                }
                UvTransferOp::FlatSubdivide => {
                    let r = base_mesh.flat_subdivide_once();
                    status_msg = format!(
                        "Flat Subdivide: {} -> {} faces ({} verts)",
                        r.original_faces, r.resulting_faces, r.resulting_vertices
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
