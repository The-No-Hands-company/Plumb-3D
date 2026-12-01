//! Fiber Mesh + Volume Displace + ZRemesh Guides HUD (v2.25.0).
//!
//! Floating panel with three sections:
//! - **Fiber Mesh**: grow hair strands from face normals; control length/width/taper/curl.
//! - **Volume Displace**: 3D volumetric noise displacement with five noise types.
//! - **ZRemesh Guides**: add guide curves that bias QuadriFlow topology flow.

use core_math::Vec3;
use geo_kernel::{
    FiberMeshSettings, GuideMode, GuideNetwork, GuideStroke, VolumeDisplaceSettings, VolumeNoiseType,
};
use graph_engine::NodeData;
use crate::state::AppState;

const NOISE_NAMES: &[&str] = &["Value", "Turbulence", "Ridged", "Cell", "Sine Wave"];
const GUIDE_MODE_NAMES: &[&str] = &["Flow", "Cut"];

pub fn render(state: &mut AppState) {
    if !state.sculpt_fiber_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<FiberHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_fiber_hud"))
        .fixed_pos(egui::pos2(40.0, 440.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(20, 12, 5, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(255, 160, 50, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(265.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("❧ FIBER / VOL-DISPLACE / GUIDES")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(255, 160, 50)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(
                                    egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                ).frame(false)).on_hover_text("Close").clicked() {
                                    close_hud = true;
                                }
                            });
                        });
                        ui.separator();

                        // ── Section: Fiber Mesh ────────────────────────────
                        ui.label(egui::RichText::new("FIBER MESH").size(9.0)
                            .color(egui::Color32::from_rgb(255, 200, 100)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Length").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_length, 0.05..=2.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Width").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_width, 0.002..=0.2)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Taper").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_taper, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Segments").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_segments, 1..=16)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Gravity").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_gravity, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Curl").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_curl, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Density").size(9.5));
                            ui.add(egui::Slider::new(&mut state.fiber_density, 0.01..=1.0)
                                .show_value(true));
                        });
                        if ui.button(egui::RichText::new("Generate Fibers").size(9.5))
                            .on_hover_text("Grow fiber strands from selected mesh faces").clicked()
                        {
                            op = Some(FiberHudOp::GenerateFibers);
                        }

                        ui.separator();

                        // ── Section: Volume Displace ───────────────────────
                        ui.label(egui::RichText::new("VOLUME DISPLACE").size(9.0)
                            .color(egui::Color32::from_rgb(255, 200, 100)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Noise").size(9.5));
                            egui::ComboBox::from_id_salt("vol_noise_combo")
                                .selected_text(NOISE_NAMES[state.volume_noise_idx.min(NOISE_NAMES.len() - 1)])
                                .width(100.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in NOISE_NAMES.iter().enumerate() {
                                        ui.selectable_value(&mut state.volume_noise_idx, i, *name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Freq").size(9.5));
                            ui.add(egui::Slider::new(&mut state.volume_displace_freq, 0.1..=20.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Amplitude").size(9.5));
                            ui.add(egui::Slider::new(&mut state.volume_displace_amp, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Octaves").size(9.5));
                            ui.add(egui::Slider::new(&mut state.volume_displace_octaves, 1..=8)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strength").size(9.5));
                            ui.add(egui::Slider::new(&mut state.volume_displace_strength, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Apply Displace").size(9.5))
                                .on_hover_text("Displace mesh vertices by 3D volumetric noise").clicked()
                            {
                                op = Some(FiberHudOp::ApplyVolumeDisplace);
                            }
                            if ui.button(egui::RichText::new("Preview Range").size(9.5))
                                .on_hover_text("Show min/max displacement range").clicked()
                            {
                                op = Some(FiberHudOp::PreviewDisplaceRange);
                            }
                        });

                        ui.separator();

                        // ── Section: ZRemesh Guides ────────────────────────
                        ui.label(egui::RichText::new("ZREMESH GUIDES").size(9.0)
                            .color(egui::Color32::from_rgb(255, 200, 100)));

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Influence R").size(9.5));
                            ui.add(egui::Slider::new(&mut state.guide_influence_radius, 0.05..=2.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Mode").size(9.5));
                            egui::ComboBox::from_id_salt("guide_mode_combo")
                                .selected_text(GUIDE_MODE_NAMES[state.guide_mode_idx.min(1)])
                                .width(80.0)
                                .show_ui(ui, |ui| {
                                    for (i, name) in GUIDE_MODE_NAMES.iter().enumerate() {
                                        ui.selectable_value(&mut state.guide_mode_idx, i, *name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Weight").size(9.5));
                            ui.add(egui::Slider::new(&mut state.guide_weight, 0.0..=1.0)
                                .show_value(true));
                        });
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Add Test Stroke").size(9.5))
                                .on_hover_text("Add a horizontal guide stroke across the mesh").clicked()
                            {
                                op = Some(FiberHudOp::AddTestGuide);
                            }
                            if ui.button(egui::RichText::new("Apply Guides").size(9.5))
                                .on_hover_text("Apply guide crease weights to mesh edges").clicked()
                            {
                                op = Some(FiberHudOp::ApplyGuides);
                            }
                        });
                    });
                });
        });

    if close_hud {
        state.sculpt_fiber_hud_active = false;
    }

    if let Some(op) = op {
        exec_op(state, op);
    }
}

// ── Operations ────────────────────────────────────────────────────────────────

#[derive(Debug)]
enum FiberHudOp {
    GenerateFibers,
    ApplyVolumeDisplace,
    PreviewDisplaceRange,
    AddTestGuide,
    ApplyGuides,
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

fn exec_op(state: &mut AppState, op: FiberHudOp) {
    match op {
        FiberHudOp::GenerateFibers => {
            let length = state.fiber_length;
            let width = state.fiber_width;
            let taper = state.fiber_taper;
            let segments = state.fiber_segments;
            let gravity = state.fiber_gravity;
            let curl = state.fiber_curl;
            let density = state.fiber_density;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let settings = FiberMeshSettings {
                length, width, taper, segments, gravity, curl,
                density, mask_threshold: 0.5,
            };
            let fibers = mesh.generate_fiber_mesh(&settings);
            state.set_status_message(format!(
                "Fiber Mesh: {}v {}f ({}px density)",
                fibers.vertices.len(), fibers.faces.len(),
                (density * 100.0) as u32
            ));
        }
        FiberHudOp::ApplyVolumeDisplace => {
            let noise_type = idx_to_noise(state.volume_noise_idx);
            let frequency = state.volume_displace_freq;
            let amplitude = state.volume_displace_amp;
            let octaves = state.volume_displace_octaves;
            let strength = state.volume_displace_strength;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let settings = VolumeDisplaceSettings {
                noise_type, frequency, amplitude, octaves, strength,
                ..Default::default()
            };
            mesh.apply_volume_displace(&settings);
            state.set_status_message(format!(
                "Volume Displace: {:?} freq={frequency:.1} amp={amplitude:.2}",
                noise_type
            ));
            mark_dirty(state);
        }
        FiberHudOp::PreviewDisplaceRange => {
            let noise_type = idx_to_noise(state.volume_noise_idx);
            let frequency = state.volume_displace_freq;
            let amplitude = state.volume_displace_amp;
            let octaves = state.volume_displace_octaves;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let settings = VolumeDisplaceSettings {
                noise_type, frequency, amplitude, octaves,
                ..Default::default()
            };
            let (lo, hi) = mesh.volume_displace_preview_range(&settings);
            state.set_status_message(format!(
                "Volume Displace range: {lo:.4} .. {hi:.4}"
            ));
        }
        FiberHudOp::AddTestGuide => {
            let radius = state.guide_influence_radius;
            let mode = idx_to_guide_mode(state.guide_mode_idx);
            let weight = state.guide_weight;
            let Some(mesh) = get_mesh_mut(state) else { return };
            let (bb_min, bb_max) = mesh.bounding_box();
            let cy = (bb_min.y + bb_max.y) * 0.5;
            let cx = (bb_min.x + bb_max.x) * 0.5;
            let cz = (bb_min.z + bb_max.z) * 0.5;
            let r = (bb_max.x - bb_min.x) * 0.5;
            let stroke = GuideStroke::new(
                vec![
                    Vec3::new(cx - r, cy, cz),
                    Vec3::new(cx,     cy, cz),
                    Vec3::new(cx + r, cy, cz),
                ],
                mode, weight,
            );
            let mut net = GuideNetwork::new(radius);
            net.add_stroke(stroke);
            let updated = net.apply_to_mesh(mesh);
            state.set_status_message(format!(
                "ZRemesh Guide: {} edges influenced", updated
            ));
            mark_dirty(state);
        }
        FiberHudOp::ApplyGuides => {
            let radius = state.guide_influence_radius;
            let weight = state.guide_weight;
            let mode = idx_to_guide_mode(state.guide_mode_idx);
            let Some(mesh) = get_mesh_mut(state) else { return };
            let (bb_min, bb_max) = mesh.bounding_box();
            let cy = (bb_min.y + bb_max.y) * 0.5;
            let cx = (bb_min.x + bb_max.x) * 0.5;
            let cz = (bb_min.z + bb_max.z) * 0.5;
            let r = (bb_max.x - bb_min.x) * 0.5;
            let stroke = GuideStroke::new(
                vec![
                    Vec3::new(cx - r, cy, cz),
                    Vec3::new(cx + r, cy, cz),
                ],
                mode, weight,
            );
            let mut net = GuideNetwork::new(radius);
            net.add_stroke(stroke);
            net.snap_to_surface(mesh);
            let updated = net.apply_to_mesh(mesh);
            state.set_status_message(format!(
                "ZRemesh Guides applied: {} edge(s) updated", updated
            ));
            mark_dirty(state);
        }
    }
}

fn idx_to_noise(idx: usize) -> VolumeNoiseType {
    match idx {
        0 => VolumeNoiseType::ValueNoise,
        1 => VolumeNoiseType::Turbulence,
        2 => VolumeNoiseType::RidgedNoise,
        3 => VolumeNoiseType::CellNoise,
        _ => VolumeNoiseType::SineWave,
    }
}

fn idx_to_guide_mode(idx: usize) -> GuideMode {
    if idx == 0 { GuideMode::Flow } else { GuideMode::Cut }
}
