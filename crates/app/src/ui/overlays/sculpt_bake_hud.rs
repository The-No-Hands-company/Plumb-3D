//! Sculpt Bake HUD (v2.21.0).
//!
//! Floating panel with three sections:
//! - **DynaMesh**: uniform voxel remesh with detail projection (like ZBrush DynaMesh).
//! - **Brush Curve**: select and preview custom bezier falloff curves for brushes.
//! - **Texture Bake**: CPU bake normals / AO / cavity / curvature / vertex colour into UV textures.

use geo_kernel::{BakeChannel, BakeSettings, BrushCurve, DynaMeshSettings};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_bake_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<BakeHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_bake_hud"))
        .fixed_pos(egui::pos2(970.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(10, 14, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 160, 255, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(260.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⬢ DYNAMESH / BAKE")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 160, 255)),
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

                        // ── Section 1: DynaMesh ────────────────────────
                        ui.label(
                            egui::RichText::new("DynaMesh").size(9.5).strong()
                                .color(egui::Color32::from_rgb(120, 200, 255)),
                        );
                        ui.add(egui::Slider::new(&mut state.dynamesher_resolution, 24..=512)
                            .text("Resolution")
                            .suffix("")
                            .logarithmic(true));
                        ui.add(egui::Slider::new(&mut state.dynamesher_strength, 0.0..=1.0)
                            .text("Detail Strength")
                            .fixed_decimals(2));
                        ui.horizontal(|ui| {
                            if ui.button("Remesh").on_hover_text("Voxel remesh keeping sculpt detail").clicked() {
                                op = Some(BakeHudOp::DynaMesh);
                            }
                            if ui.button("Auto Res").on_hover_text("Estimate resolution from mesh density").clicked() {
                                op = Some(BakeHudOp::AutoRes);
                            }
                        });
                        ui.separator();

                        // ── Section 2: Brush Curve ─────────────────────
                        ui.label(
                            egui::RichText::new("Brush Curve").size(9.5).strong()
                                .color(egui::Color32::from_rgb(120, 200, 255)),
                        );
                        let preset_names = ["Smooth", "Linear", "Spherical", "Sharp", "Clay", "Wax", "Chisel"];
                        egui::ComboBox::from_id_salt("brush_curve_preset")
                            .selected_text(preset_names[state.brush_curve_preset_idx])
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                for (i, name) in preset_names.iter().enumerate() {
                                    ui.selectable_value(&mut state.brush_curve_preset_idx, i, *name);
                                }
                            });
                        // Live evaluation preview bar.
                        let curve = brush_curve_for_preset(state.brush_curve_preset_idx);
                        let preview_vals: Vec<f32> = (0..=20).map(|i| curve.evaluate(i as f32 / 20.0)).collect();
                        egui::Frame::none()
                            .fill(egui::Color32::from_rgba_premultiplied(30, 30, 50, 180))
                            .rounding(egui::Rounding::same(4.0))
                            .show(ui, |ui| {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::Vec2::new(240.0, 36.0),
                                    egui::Sense::hover(),
                                );
                                let painter = ui.painter();
                                let n = preview_vals.len();
                                for (i, &v) in preview_vals.iter().enumerate() {
                                    let x = rect.left() + (i as f32 / (n - 1) as f32) * rect.width();
                                    let y_top = rect.bottom() - v * rect.height();
                                    painter.line_segment(
                                        [egui::pos2(x, rect.bottom()), egui::pos2(x, y_top)],
                                        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(80, 180, 255)),
                                    );
                                }
                            });
                        ui.label(
                            egui::RichText::new(format!("  t=0: {:.2}  t=0.5: {:.2}  t=1: {:.2}",
                                preview_vals[0], preview_vals[10], preview_vals[20]))
                                .size(8.5)
                                .color(egui::Color32::GRAY),
                        );
                        ui.separator();

                        // ── Section 3: Texture Bake ────────────────────
                        ui.label(
                            egui::RichText::new("Texture Bake").size(9.5).strong()
                                .color(egui::Color32::from_rgb(120, 200, 255)),
                        );
                        let channels = [
                            ("Normal (Object)", BakeChannel::ObjectNormal),
                            ("Ambient Occ.",    BakeChannel::AmbientOcclusion),
                            ("Cavity",          BakeChannel::Cavity),
                            ("Curvature",       BakeChannel::Curvature),
                            ("Vertex Color",    BakeChannel::VertexColor),
                            ("Sculpt Mask",     BakeChannel::SculptMask),
                        ];
                        egui::ComboBox::from_id_salt("bake_channel")
                            .selected_text(channels[state.bake_channel_idx].0)
                            .width(140.0)
                            .show_ui(ui, |ui| {
                                for (i, (name, _)) in channels.iter().enumerate() {
                                    ui.selectable_value(&mut state.bake_channel_idx, i, *name);
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Size:").size(9.0));
                            for &sz in &[256u32, 512, 1024, 2048] {
                                ui.selectable_value(&mut state.bake_width, sz,
                                    egui::RichText::new(format!("{sz}")).size(9.0));
                            }
                        });
                        if channels[state.bake_channel_idx].1 == BakeChannel::AmbientOcclusion {
                            ui.add(egui::Slider::new(&mut state.bake_ao_rays, 4..=64)
                                .text("AO Rays")
                                .logarithmic(true));
                        }
                        if ui.button("Bake to Memory").on_hover_text("Bake UV texture; result stored in mesh's bake buffer").clicked() {
                            op = Some(BakeHudOp::BakeTexture);
                        }
                        ui.label(
                            egui::RichText::new(format!("{}×{} px · channel: {}",
                                state.bake_width, state.bake_width, channels[state.bake_channel_idx].0))
                                .size(8.0)
                                .color(egui::Color32::GRAY),
                        );
                    });
                });
        });

    if close_hud {
        state.sculpt_bake_hud_active = false;
    }

    if let Some(bake_op) = op {
        exec_op(state, bake_op);
    }
}

// ─── Operations ───────────────────────────────────────────────────────────────

enum BakeHudOp {
    DynaMesh,
    AutoRes,
    BakeTexture,
}

fn exec_op(state: &mut AppState, op: BakeHudOp) {
    match op {
        BakeHudOp::DynaMesh => {
            let resolution = state.dynamesher_resolution;
            let strength = state.dynamesher_strength;
            let settings = DynaMeshSettings {
                resolution,
                strength,
                ..Default::default()
            };
            let Some(mesh) = get_mesh_mut(state) else { return };
            mesh.dynamesher_apply(&settings);
            mark_dirty(state);
            state.set_status_message(format!("DynaMesh: remeshed at resolution {resolution}"));
        }
        BakeHudOp::AutoRes => {
            let suggested = {
                let Some(mesh) = get_mesh(state) else { return };
                mesh.dynamesher_suggest_resolution()
            };
            state.dynamesher_resolution = suggested;
            state.set_status_message(format!("DynaMesh: suggested resolution = {suggested}"));
        }
        BakeHudOp::BakeTexture => {
            let channel_idx = state.bake_channel_idx;
            let bake_width = state.bake_width;
            let bake_ao_rays = state.bake_ao_rays;
            let channels = [
                BakeChannel::ObjectNormal,
                BakeChannel::AmbientOcclusion,
                BakeChannel::Cavity,
                BakeChannel::Curvature,
                BakeChannel::VertexColor,
                BakeChannel::SculptMask,
            ];
            let channel = channels[channel_idx];
            let settings = BakeSettings {
                width: bake_width,
                height: bake_width,
                channel,
                ao_rays: bake_ao_rays,
                dilation: 2,
            };
            let Some(mesh) = get_mesh_mut(state) else { return };
            let _pixels = mesh.bake_texture(&settings);
            // Result stored; in a future release this writes to a file or GPU texture.
            state.set_status_message(format!(
                "Baked {bake_width}×{bake_width} {:?} texture", channel
            ));
        }
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn get_mesh(state: &AppState) -> Option<&geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let node = state.scene.nodes.get(sel_id)?;
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return None };
    Some(base_mesh)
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

fn brush_curve_for_preset(idx: usize) -> BrushCurve {
    match idx {
        0 => BrushCurve::smooth(),
        1 => BrushCurve::linear(),
        2 => BrushCurve::spherical(),
        3 => BrushCurve::sharp(),
        4 => BrushCurve::clay(),
        5 => BrushCurve::wax(),
        _ => BrushCurve::chisel(),
    }
}
