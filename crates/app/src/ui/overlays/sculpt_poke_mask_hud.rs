//! Poke Faces + Mask Blur/Sharpen/Grow + Wall Thickness Diagnostics HUD (v2.32.0).

use geo_kernel::{
    MaskFilterOp, MaskFilterSettings, PokeSettings, WallThicknessSettings,
};
use graph_engine::NodeData;

use crate::state::AppState;

enum PokeMaskOp {
    PokeFaces,
    MaskBlur,
    MaskSharpen,
    MaskGrow,
    MaskShrink,
    WallThickness,
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_poke_mask_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<PokeMaskOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_poke_mask_hud"))
        .fixed_pos(egui::pos2(1180.0, 560.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 16, 26, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(235, 115, 165, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(275.0);
                    ui.vertical(|ui| {
                        // Title
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬡ POKE / MASK FILTER / WALL CHECK")
                                    .size(9.8)
                                    .strong()
                                    .color(egui::Color32::from_rgb(235, 115, 165)),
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

                        // ── Poke Faces ─────────────────────────────────────
                        ui.label(
                            egui::RichText::new("POKE FACES (STAR-SPLIT)")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(235, 115, 165)),
                        );
                        egui::Grid::new("poke_faces_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Spike Offset").size(9.0));
                                ui.add(egui::Slider::new(&mut state.poke_offset, -0.5..=0.5));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Poke Unmasked Faces").size(9.0))
                            .on_hover_text("Split faces into radial triangles around center vertex")
                            .clicked()
                        {
                            op = Some(PokeMaskOp::PokeFaces);
                        }
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Mask Filters ───────────────────────────────────
                        ui.label(
                            egui::RichText::new("MASK BLUR / SHARPEN / GROW")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(235, 115, 165)),
                        );
                        egui::Grid::new("mask_filter_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Iterations").size(9.0));
                                let mut iters = state.mask_filter_iters as i32;
                                if ui.add(egui::Slider::new(&mut iters, 1..=10)).changed() {
                                    state.mask_filter_iters = iters as usize;
                                }
                                ui.end_row();
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.mask_filter_strength, 0.1..=1.0));
                                ui.end_row();
                            });
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Blur").size(9.0)).clicked() {
                                op = Some(PokeMaskOp::MaskBlur);
                            }
                            if ui.button(egui::RichText::new("Sharpen").size(9.0)).clicked() {
                                op = Some(PokeMaskOp::MaskSharpen);
                            }
                            if ui.button(egui::RichText::new("Grow").size(9.0)).clicked() {
                                op = Some(PokeMaskOp::MaskGrow);
                            }
                            if ui.button(egui::RichText::new("Shrink").size(9.0)).clicked() {
                                op = Some(PokeMaskOp::MaskShrink);
                            }
                        });
                        ui.add_space(4.0);
                        ui.separator();

                        // ── Wall Thickness ─────────────────────────────────
                        ui.label(
                            egui::RichText::new("WALL THICKNESS DIAGNOSTIC")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(235, 115, 165)),
                        );
                        egui::Grid::new("wall_thick_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Min Thick").size(9.0));
                                ui.add(egui::Slider::new(&mut state.wall_min_threshold, 0.02..=2.0));
                                ui.end_row();
                            });
                        if ui
                            .button(egui::RichText::new("Analyze & Bake Heatmap").size(9.0))
                            .on_hover_text("Cast inward rays to detect thin walls and bake heatmap")
                            .clicked()
                        {
                            op = Some(PokeMaskOp::WallThickness);
                        }
                    });
                });
        });

    if close_hud {
        state.sculpt_poke_mask_hud_active = false;
        state.window.request_redraw();
        return;
    }

    let Some(operation) = op else { return };
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Poke/Mask: Select a mesh node first");
        return;
    };

    let poke_settings = PokeSettings {
        offset: state.poke_offset,
        respect_mask: true,
    };
    let iters = state.mask_filter_iters;
    let strength = state.mask_filter_strength;
    let wall_settings = WallThicknessSettings {
        min_threshold: state.wall_min_threshold,
        max_probe_distance: 20.0,
        bake_heatmap_to_polypaint: true,
    };

    let mut status_msg = String::new();
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            match operation {
                PokeMaskOp::PokeFaces => {
                    let r = base_mesh.poke_faces(&poke_settings);
                    status_msg = format!(
                        "Poke Faces: {} faces -> {} tris ({} new verts)",
                        r.poked_faces, r.created_triangles, r.created_vertices
                    );
                }
                PokeMaskOp::MaskBlur => {
                    let n = base_mesh.filter_sculpt_mask(&MaskFilterSettings {
                        op: MaskFilterOp::Blur,
                        iterations: iters,
                        strength,
                    });
                    status_msg = format!("Mask Blur: {} vertices updated", n);
                }
                PokeMaskOp::MaskSharpen => {
                    let n = base_mesh.filter_sculpt_mask(&MaskFilterSettings {
                        op: MaskFilterOp::Sharpen,
                        iterations: iters,
                        strength,
                    });
                    status_msg = format!("Mask Sharpen: {} vertices updated", n);
                }
                PokeMaskOp::MaskGrow => {
                    let n = base_mesh.filter_sculpt_mask(&MaskFilterSettings {
                        op: MaskFilterOp::Grow,
                        iterations: iters,
                        strength,
                    });
                    status_msg = format!("Mask Grow: {} vertices updated", n);
                }
                PokeMaskOp::MaskShrink => {
                    let n = base_mesh.filter_sculpt_mask(&MaskFilterSettings {
                        op: MaskFilterOp::Shrink,
                        iterations: iters,
                        strength,
                    });
                    status_msg = format!("Mask Shrink: {} vertices updated", n);
                }
                PokeMaskOp::WallThickness => {
                    let r = base_mesh.analyze_wall_thickness(&wall_settings);
                    status_msg = format!(
                        "Wall Thickness: min {:.3}, mean {:.3}, {} thin verts (< {:.2})",
                        r.min_thickness,
                        r.mean_thickness,
                        r.thin_vertices,
                        wall_settings.min_threshold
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
