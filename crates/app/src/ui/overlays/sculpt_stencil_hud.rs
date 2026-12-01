//! Stencil Mask + UV Seam Tools + Polypaint Projection HUD (v2.23.0).
//!
//! Floating panel with three sections:
//! - **Stencil Mask**: project a grayscale image as sculpt mask (planar/UV/triplanar).
//! - **UV Seam Tools**: auto-seam by angle/face-set, clear seams, smooth seam UVs.
//! - **Polypaint Projection**: project an image as vertex colours via UV or planar mapping.

use geo_kernel::{MaskBlend, PaintProjection, StencilProjection};
use graph_engine::NodeData;
use crate::state::AppState;

const STENCIL_PROJECTIONS: &[&str] = &["UV", "Planar X", "Planar Y", "Planar Z", "Triplanar"];
const BLEND_MODES: &[&str] = &["Replace", "Add", "Multiply", "Subtract", "Max", "Min"];
const PAINT_PROJECTIONS: &[&str] = &["UV", "Planar X", "Planar Y", "Planar Z", "Triplanar"];

pub fn render(state: &mut AppState) {
    if !state.sculpt_stencil_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<StencilHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_stencil_hud"))
        .fixed_pos(egui::pos2(1240.0, 400.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(10, 16, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(50, 200, 255, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(265.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("◧ STENCIL / SEAM / PAINT PROJ")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(50, 200, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(
                                    egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                ).frame(false)).on_hover_text("Close").clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });
                        ui.separator();

                        // ── Section: Stencil Mask ───────────────────────────
                        ui.label(egui::RichText::new("STENCIL MASK").size(9.0).color(
                            egui::Color32::from_rgb(180, 230, 255)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Mode").size(9.5));
                            egui::ComboBox::from_id_salt("stencil_proj_combo")
                                .selected_text(STENCIL_PROJECTIONS[state.stencil_projection_idx])
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in STENCIL_PROJECTIONS.iter().enumerate() {
                                        ui.selectable_value(&mut state.stencil_projection_idx, i, *name);
                                    }
                                });
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Blend").size(9.5));
                            egui::ComboBox::from_id_salt("stencil_blend_combo")
                                .selected_text(BLEND_MODES[state.stencil_blend_idx])
                                .width(100.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in BLEND_MODES.iter().enumerate() {
                                        ui.selectable_value(&mut state.stencil_blend_idx, i, *name);
                                    }
                                });
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strength").size(9.5));
                            ui.add(egui::Slider::new(&mut state.stencil_strength, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.checkbox(&mut state.stencil_invert, egui::RichText::new("Invert").size(9.5));

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Checker UV").size(9.5)).clicked() {
                                op = Some(StencilHudOp::CheckerUv);
                            }
                            if ui.button(egui::RichText::new("Apply White").size(9.5)).clicked() {
                                op = Some(StencilHudOp::ApplyWhiteStencil);
                            }
                        });

                        ui.separator();

                        // ── Section: UV Seam Tools ──────────────────────────
                        ui.label(egui::RichText::new("UV SEAM TOOLS").size(9.0).color(
                            egui::Color32::from_rgb(180, 230, 255)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Angle").size(9.5));
                            ui.add(egui::Slider::new(&mut state.uv_seam_angle, 1.0..=179.0)
                                .suffix("°").show_value(true));
                        });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Auto Seam °").size(9.5))
                                .on_hover_text("Mark seams by dihedral angle").clicked()
                            {
                                op = Some(StencilHudOp::AutoSeamByAngle);
                            }
                            if ui.button(egui::RichText::new("By Face Set").size(9.5))
                                .on_hover_text("Mark seams at face-set boundaries").clicked()
                            {
                                op = Some(StencilHudOp::AutoSeamByFaceSet);
                            }
                        });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Clear Seams").size(9.5)).clicked() {
                                op = Some(StencilHudOp::ClearSeams);
                            }
                            if ui.button(egui::RichText::new("Smooth UVs").size(9.5))
                                .on_hover_text("Smooth seam UV paths (3 passes)").clicked()
                            {
                                op = Some(StencilHudOp::SmoothSeamUvs);
                            }
                        });

                        ui.separator();

                        // ── Section: Polypaint Projection ───────────────────
                        ui.label(egui::RichText::new("POLYPAINT PROJECTION").size(9.0).color(
                            egui::Color32::from_rgb(180, 230, 255)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Mode").size(9.5));
                            egui::ComboBox::from_id_salt("paint_proj_combo")
                                .selected_text(PAINT_PROJECTIONS[state.paint_proj_idx])
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in PAINT_PROJECTIONS.iter().enumerate() {
                                        ui.selectable_value(&mut state.paint_proj_idx, i, *name);
                                    }
                                });
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strength").size(9.5));
                            ui.add(egui::Slider::new(&mut state.paint_proj_strength, 0.0..=1.0)
                                .show_value(true));
                        });

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Mask Thr").size(9.5));
                            ui.add(egui::Slider::new(&mut state.paint_proj_mask_threshold, 0.0..=1.0)
                                .show_value(true));
                        });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Fill Red").size(9.5))
                                .on_hover_text("Test: fill vertex colours red via planar Y").clicked()
                            {
                                op = Some(StencilHudOp::FillRed);
                            }
                            if ui.button(egui::RichText::new("Fill White").size(9.5))
                                .on_hover_text("Fill all vertex colours white (reset)").clicked()
                            {
                                op = Some(StencilHudOp::FillWhite);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_stencil_hud_active = false;
    }

    if let Some(op) = op {
        exec_op(state, op);
    }
}

// ── Operations ────────────────────────────────────────────────────────────────

#[derive(Debug)]
enum StencilHudOp {
    CheckerUv,
    ApplyWhiteStencil,
    AutoSeamByAngle,
    AutoSeamByFaceSet,
    ClearSeams,
    SmoothSeamUvs,
    FillRed,
    FillWhite,
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return None };
    Some(base_mesh)
}

fn mark_dirty(state: &mut AppState) {
    if let Some(id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(id) { n.is_dirty = true; }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

fn exec_op(state: &mut AppState, op: StencilHudOp) {
    let blend = idx_to_blend(state.stencil_blend_idx);
    let proj_idx = state.stencil_projection_idx;
    let strength = state.stencil_strength;
    let invert = state.stencil_invert;
    let seam_angle = state.uv_seam_angle;
    let paint_idx = state.paint_proj_idx;
    let paint_str = state.paint_proj_strength;
    let paint_mask = state.paint_proj_mask_threshold;

    let Some(mesh) = get_mesh_mut(state) else { return };

    match op {
        StencilHudOp::CheckerUv => {
            mesh.apply_checker_stencil(4, blend);
        }
        StencilHudOp::ApplyWhiteStencil => {
            let proj = idx_to_stencil_proj(proj_idx);
            let stencil = geo_kernel::StencilImage::white(64, 64);
            let settings = geo_kernel::StencilSettings { projection: proj, blend,
                strength, invert, ..Default::default() };
            mesh.apply_stencil_mask(&stencil, &settings);
        }
        StencilHudOp::AutoSeamByAngle => {
            mesh.auto_seam_by_angle(seam_angle);
        }
        StencilHudOp::AutoSeamByFaceSet => {
            mesh.auto_seam_by_face_set();
        }
        StencilHudOp::ClearSeams => {
            mesh.clear_seams();
        }
        StencilHudOp::SmoothSeamUvs => {
            mesh.smooth_seam_uvs(3);
        }
        StencilHudOp::FillRed => {
            let proj = idx_to_paint_proj(paint_idx);
            let image = geo_kernel::ProjectionImage::solid(4, 4, [255, 0, 0, 255]);
            let settings = geo_kernel::PolyPaintProjectionSettings { projection: proj,
                strength: paint_str, mask_threshold: paint_mask, ..Default::default() };
            mesh.project_polypaint(&image, &settings);
        }
        StencilHudOp::FillWhite => {
            mesh.fill_vertex_color_rgba([1.0, 1.0, 1.0, 1.0]);
        }
    }

    state.set_status_message(format!("Stencil HUD: {:?}", op));
    mark_dirty(state);
}

fn idx_to_blend(idx: usize) -> MaskBlend {
    match idx {
        0 => MaskBlend::Replace, 1 => MaskBlend::Add, 2 => MaskBlend::Multiply,
        3 => MaskBlend::Subtract, 4 => MaskBlend::Max, _ => MaskBlend::Min,
    }
}

fn idx_to_stencil_proj(idx: usize) -> StencilProjection {
    match idx {
        0 => StencilProjection::Uv, 1 => StencilProjection::PlanarX,
        2 => StencilProjection::PlanarY, 3 => StencilProjection::PlanarZ,
        _ => StencilProjection::Triplanar,
    }
}

fn idx_to_paint_proj(idx: usize) -> PaintProjection {
    match idx {
        0 => PaintProjection::Uv, 1 => PaintProjection::PlanarX,
        2 => PaintProjection::PlanarY, 3 => PaintProjection::PlanarZ,
        _ => PaintProjection::Triplanar,
    }
}
