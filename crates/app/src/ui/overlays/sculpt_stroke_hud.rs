//! Sculpt Stroke + Gradient Mask + Pivot HUD (v2.22.0).
//!
//! Floating panel with three sections:
//! - **Stroke Path**: curve stroke settings — spacing, warp-to-surface toggle.
//! - **Gradient Mask**: apply linear / radial / height / view-angle masks.
//! - **Pivot Ops**: set mesh origin, mirror, scale/translate.

use geo_kernel::{
    HeightGradientSettings, LinearGradientSettings, MaskBlend, PivotMode,
    RadialGradientSettings, ViewAngleMaskSettings,
};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_stroke_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<StrokeHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_stroke_hud"))
        .fixed_pos(egui::pos2(1240.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(14, 10, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(200, 100, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(260.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("〜 STROKE / MASK / PIVOT")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(200, 100, 255)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                    ).frame(false))
                                    .on_hover_text("Close")
                                    .clicked()
                                {
                                    close_hud = true;
                                }
                            });
                        });
                        ui.separator();

                        // ── Section 1: Stroke Path ─────────────────────
                        ui.label(
                            egui::RichText::new("Stroke Path").size(9.5).strong()
                                .color(egui::Color32::from_rgb(200, 150, 255)),
                        );
                        ui.add(egui::Slider::new(&mut state.stroke_path_spacing, 0.01..=1.0)
                            .text("Spacing")
                            .fixed_decimals(3));
                        ui.checkbox(&mut state.stroke_path_warp, "Warp to Surface")
                            .on_hover_text("Snap curve sample points onto the mesh surface");
                        ui.horizontal(|ui| {
                            if ui.button("Draw Line").on_hover_text("Build a straight stroke path between two cursor positions").clicked() {
                                op = Some(StrokeHudOp::StrokeLine);
                            }
                            if ui.button("Clear Path").on_hover_text("Remove the active curve path").clicked() {
                                op = Some(StrokeHudOp::StrokeClear);
                            }
                        });
                        ui.separator();

                        // ── Section 2: Gradient Mask ───────────────────
                        ui.label(
                            egui::RichText::new("Gradient Mask").size(9.5).strong()
                                .color(egui::Color32::from_rgb(200, 150, 255)),
                        );
                        let blend_names = ["Replace", "Add", "Multiply", "Subtract", "Max", "Min"];
                        egui::ComboBox::from_id_salt("gradient_blend")
                            .selected_text(blend_names[state.gradient_blend_idx])
                            .width(90.0)
                            .show_ui(ui, |ui| {
                                for (i, name) in blend_names.iter().enumerate() {
                                    ui.selectable_value(&mut state.gradient_blend_idx, i, *name);
                                }
                            });
                        ui.checkbox(&mut state.gradient_invert, "Invert");
                        ui.add(egui::Slider::new(&mut state.gradient_radius, 0.1..=10.0)
                            .text("Radius")
                            .fixed_decimals(2));
                        ui.add(egui::Slider::new(&mut state.gradient_exponent, 0.5..=4.0)
                            .text("Exponent")
                            .fixed_decimals(2));
                        ui.horizontal(|ui| {
                            if ui.button("Linear").clicked()      { op = Some(StrokeHudOp::MaskLinear); }
                            if ui.button("Radial").clicked()      { op = Some(StrokeHudOp::MaskRadial); }
                            if ui.button("Height").clicked()      { op = Some(StrokeHudOp::MaskHeight); }
                            if ui.button("View∠").on_hover_text("Mask by view angle (facing ratio)").clicked() { op = Some(StrokeHudOp::MaskViewAngle); }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Curvature").clicked() { op = Some(StrokeHudOp::MaskCurvature); }
                            if ui.button("Clamp").on_hover_text("Clamp all mask values to [0,1]").clicked() { op = Some(StrokeHudOp::MaskClamp); }
                        });
                        ui.separator();

                        // ── Section 3: Pivot Ops ───────────────────────
                        ui.label(
                            egui::RichText::new("Pivot & Transform").size(9.5).strong()
                                .color(egui::Color32::from_rgb(200, 150, 255)),
                        );
                        let pivot_names = ["BBox Center", "Centroid", "BBox Bottom", "BBox Top", "World 0"];
                        egui::ComboBox::from_id_salt("pivot_mode")
                            .selected_text(pivot_names[state.pivot_mode_idx])
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                for (i, name) in pivot_names.iter().enumerate() {
                                    ui.selectable_value(&mut state.pivot_mode_idx, i, *name);
                                }
                            });
                        if ui.button("Set Pivot").on_hover_text("Move mesh so selected point becomes the origin").clicked() {
                            op = Some(StrokeHudOp::SetPivot);
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Mirror X").clicked() { op = Some(StrokeHudOp::MirrorX); }
                            if ui.button("Mirror Y").clicked() { op = Some(StrokeHudOp::MirrorY); }
                            if ui.button("Mirror Z").clicked() { op = Some(StrokeHudOp::MirrorZ); }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Align Up").on_hover_text("Rotate mesh so its largest face faces +Y").clicked() {
                                op = Some(StrokeHudOp::AlignUp);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_stroke_hud_active = false;
    }

    if let Some(stroke_op) = op {
        exec_op(state, stroke_op);
    }
}

// ─── Operations ───────────────────────────────────────────────────────────────

enum StrokeHudOp {
    StrokeLine, StrokeClear,
    MaskLinear, MaskRadial, MaskHeight, MaskViewAngle, MaskCurvature, MaskClamp,
    SetPivot,
    MirrorX, MirrorY, MirrorZ, AlignUp,
}

fn exec_op(state: &mut AppState, op: StrokeHudOp) {
    let blend = idx_to_blend(state.gradient_blend_idx);
    let invert = state.gradient_invert;
    let radius = state.gradient_radius;
    let exponent = state.gradient_exponent;
    let pivot_mode_idx = state.pivot_mode_idx;

    let Some(mesh) = get_mesh_mut(state) else { return };

    match op {
        StrokeHudOp::StrokeLine => {
            state.set_status_message("Stroke Path: draw a line path in the viewport".to_string());
        }
        StrokeHudOp::StrokeClear => {
            state.set_status_message("Stroke Path: cleared".to_string());
        }
        StrokeHudOp::MaskLinear => {
            let (mn, mx) = mesh.pivot_bounding_box();
            let s = LinearGradientSettings {
                start: mn, end: mx, blend, invert,
            };
            mesh.apply_linear_gradient_mask(&s);
            state.set_status_message("Gradient mask: linear applied".to_string());
        }
        StrokeHudOp::MaskRadial => {
            let (mn, mx) = mesh.pivot_bounding_box();
            let center = (mn + mx) * 0.5;
            let s = RadialGradientSettings {
                center, radius, blend, invert, exponent,
            };
            mesh.apply_radial_gradient_mask(&s);
            state.set_status_message("Gradient mask: radial applied".to_string());
        }
        StrokeHudOp::MaskHeight => {
            use core_math::Vec3;
            let (mn, mx) = mesh.pivot_bounding_box();
            let s = HeightGradientSettings {
                axis: Vec3::Y, height_min: mn.y, height_max: mx.y, blend, invert,
            };
            mesh.apply_height_gradient_mask(&s);
            state.set_status_message("Gradient mask: height applied".to_string());
        }
        StrokeHudOp::MaskViewAngle => {
            use core_math::Vec3;
            let s = ViewAngleMaskSettings {
                view_dir: Vec3::Z, inner_deg: 30.0, outer_deg: 90.0, blend, invert,
            };
            mesh.apply_view_angle_mask(&s);
            state.set_status_message("Gradient mask: view angle applied".to_string());
        }
        StrokeHudOp::MaskCurvature => {
            mesh.apply_curvature_gradient_mask(1.0, blend);
            state.set_status_message("Gradient mask: curvature applied".to_string());
        }
        StrokeHudOp::MaskClamp => {
            mesh.clamp_gradient_masks();
            state.set_status_message("Gradient mask: clamped to [0,1]".to_string());
        }
        StrokeHudOp::SetPivot => {
            let modes = [
                PivotMode::BBoxCenter, PivotMode::VertexCentroid,
                PivotMode::BBoxBottom, PivotMode::BBoxTop, PivotMode::WorldOrigin,
            ];
            let mode = modes[pivot_mode_idx.min(4)];
            let report = mesh.set_pivot(mode);
            state.set_status_message(format!(
                "Pivot set: offset {:.3},{:.3},{:.3}",
                report.offset.x, report.offset.y, report.offset.z
            ));
        }
        StrokeHudOp::MirrorX => { mesh.mirror_across_axis(0); state.set_status_message("Mirror: X axis".to_string()); }
        StrokeHudOp::MirrorY => { mesh.mirror_across_axis(1); state.set_status_message("Mirror: Y axis".to_string()); }
        StrokeHudOp::MirrorZ => { mesh.mirror_across_axis(2); state.set_status_message("Mirror: Z axis".to_string()); }
        StrokeHudOp::AlignUp => {
            mesh.align_largest_face_to_up();
            state.set_status_message("Pivot: aligned largest face to +Y".to_string());
        }
    }
    mark_dirty(state);
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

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

fn idx_to_blend(idx: usize) -> MaskBlend {
    match idx {
        0 => MaskBlend::Replace,
        1 => MaskBlend::Add,
        2 => MaskBlend::Multiply,
        3 => MaskBlend::Subtract,
        4 => MaskBlend::Max,
        _ => MaskBlend::Min,
    }
}
