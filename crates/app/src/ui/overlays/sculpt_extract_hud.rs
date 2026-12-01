//! Sculpt Extract HUD (v2.19.0).
//!
//! Floating panel with three sections:
//! - **Mask Extract**: create a new sub-mesh from the masked region
//!   (ZBrush Extract equivalent), with offset and shell-thickness controls.
//! - **Noise Maker**: apply a stacked procedural noise displacement to the
//!   surface — five noise types, controllable frequency/strength/octaves.
//! - **Insert Mesh**: stamp a copy of a reference primitive onto the surface
//!   at the brush position, oriented to the surface normal.

use geo_kernel::{NoiseMakerSettings, NoiseMakerType};
use graph_engine::NodeData;

use crate::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_extract_hud_active {
        return;
    }

    let mut close_hud = false;
    let mut op: Option<&'static str> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_extract_hud"))
        .fixed_pos(egui::pos2(480.0, 50.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(10, 20, 24, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 200, 160, 220),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⚗ EXTRACT / NOISE / INSERT")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 200, 160)),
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

                        // ── Section 1: Mask Extract ─────────────────────
                        egui::CollapsingHeader::new(
                            egui::RichText::new("🔪 Mask Extract").size(10.0),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.extract_threshold, 0.0..=1.0)
                                    .text("Threshold")
                                    .fixed_decimals(2),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.extract_offset, -0.2..=0.2)
                                    .text("Offset")
                                    .fixed_decimals(3),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.extract_shell_thickness, 0.001..=0.3)
                                    .text("Shell thickness")
                                    .fixed_decimals(3),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Extract region").on_hover_text(
                                    "Build a new mesh from the masked area (open in sub-tool list)"
                                ).clicked() {
                                    op = Some("extract_region");
                                }
                                if ui.button("Extract shell").on_hover_text(
                                    "Extract masked region as a closed solid shell"
                                ).clicked() {
                                    op = Some("extract_shell");
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.button("Delete masked").on_hover_text(
                                    "Remove faces whose vertices are above threshold"
                                ).clicked() {
                                    op = Some("delete_masked");
                                }
                                if ui.button("Delete unmasked").clicked() {
                                    op = Some("delete_unmasked");
                                }
                            });
                        });

                        ui.separator();

                        // ── Section 2: Noise Maker ──────────────────────
                        egui::CollapsingHeader::new(
                            egui::RichText::new("〰 Noise Maker").size(10.0),
                        )
                        .default_open(false)
                        .show(ui, |ui| {
                            // Noise type selector.
                            let type_labels = [
                                ("Cellular", NoiseMakerType::Cellular),
                                ("Fractal",  NoiseMakerType::Fractal),
                                ("Distorted", NoiseMakerType::Distorted),
                                ("Marble",   NoiseMakerType::Marble),
                                ("Cloud",    NoiseMakerType::Cloud),
                            ];
                            egui::ComboBox::from_label("Type")
                                .selected_text(type_labels.iter()
                                    .find(|(_, t)| {
                                        let cur = build_noise_settings(state);
                                        std::mem::discriminant(t) ==
                                        std::mem::discriminant(&cur.noise_type)
                                    })
                                    .map(|(l, _)| *l)
                                    .unwrap_or("Fractal"))
                                .show_ui(ui, |ui| {
                                    for (label, ntype) in &type_labels {
                                        let selected = std::mem::discriminant(ntype) ==
                                            std::mem::discriminant(&build_noise_settings(state).noise_type);
                                        if ui.selectable_label(selected, *label).clicked() {
                                            match ntype {
                                                NoiseMakerType::Cellular  => state.noise_maker_seed = 0,
                                                NoiseMakerType::Fractal   => state.noise_maker_seed = 42,
                                                NoiseMakerType::Distorted => state.noise_maker_seed = 7,
                                                NoiseMakerType::Marble    => state.noise_maker_seed = 13,
                                                NoiseMakerType::Cloud     => state.noise_maker_seed = 99,
                                            }
                                        }
                                    }
                                });
                            ui.add(
                                egui::Slider::new(&mut state.noise_maker_scale, 0.1..=20.0)
                                    .text("Scale")
                                    .fixed_decimals(2),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.noise_maker_strength, 0.001..=0.5)
                                    .text("Strength")
                                    .fixed_decimals(3),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.noise_maker_octaves, 1..=8)
                                    .text("Octaves"),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.noise_maker_roughness, 0.0..=1.0)
                                    .text("Roughness")
                                    .fixed_decimals(2),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.noise_maker_seed, 0..=9999)
                                    .text("Seed"),
                            );
                            if ui.button("Apply Noise").clicked() {
                                op = Some("apply_noise");
                            }
                        });

                        ui.separator();

                        // ── Section 3: Insert Mesh ──────────────────────
                        egui::CollapsingHeader::new(
                            egui::RichText::new("📌 Insert Mesh").size(10.0),
                        )
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Slider::new(&mut state.insert_mesh_scale, 0.05..=5.0)
                                    .text("Scale")
                                    .fixed_decimals(2),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.insert_mesh_twist, -180.0_f32.to_radians()..=180.0_f32.to_radians())
                                    .text("Twist (°)")
                                    .fixed_decimals(1),
                            );
                            ui.add(
                                egui::Slider::new(&mut state.insert_mesh_normal_offset, -0.5..=0.5)
                                    .text("Normal offset")
                                    .fixed_decimals(3),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Insert Sphere")
                                    .on_hover_text("Stamp a UV sphere onto the surface at cursor").clicked()
                                {
                                    op = Some("insert_sphere");
                                }
                                if ui.button("Insert Cube").clicked() {
                                    op = Some("insert_cube");
                                }
                            });
                        });
                    });
                });
        });

    // ── Execute the selected operation ─────────────────────────────────────
    if let Some(op_name) = op {
        exec_op(state, op_name);
    }
    if close_hud {
        state.sculpt_extract_hud_active = false;
    }
}

// ─── Build NoiseMakerSettings from AppState ───────────────────────────────────

fn build_noise_settings(state: &AppState) -> NoiseMakerSettings {
    // Map seed value to noise type (seed==0 → Cellular, 42 → Fractal, etc.)
    let noise_type = match state.noise_maker_seed {
        0  => NoiseMakerType::Cellular,
        7  => NoiseMakerType::Distorted,
        13 => NoiseMakerType::Marble,
        99 => NoiseMakerType::Cloud,
        _  => NoiseMakerType::Fractal,
    };
    NoiseMakerSettings {
        noise_type,
        scale:     state.noise_maker_scale,
        strength:  state.noise_maker_strength,
        octaves:   state.noise_maker_octaves,
        roughness: state.noise_maker_roughness,
        seed:      state.noise_maker_seed,
    }
}

// ─── Operation dispatcher ─────────────────────────────────────────────────────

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

fn exec_op(state: &mut AppState, op: &str) {
    use core_math::Vec3;
    use geo_kernel::{InsertMeshSettings, Primitives};

    // Copy field values before the mutable borrow via get_mesh_mut.
    let threshold  = state.extract_threshold;
    let offset     = state.extract_offset;
    let thickness  = state.extract_shell_thickness;
    let im_scale   = state.insert_mesh_scale;
    let im_twist   = state.insert_mesh_twist;
    let im_offset  = state.insert_mesh_normal_offset;
    let noise_set  = build_noise_settings(state);

    let msg: String = match op {
        "extract_region" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let ex = mesh.extract_masked_region(threshold, offset);
            format!("Extracted {} verts", ex.vertices.len())
        }
        "extract_shell" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let sh = mesh.extract_as_shell(threshold, thickness);
            format!("Shell extracted ({} verts)", sh.vertices.len())
        }
        "delete_masked" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let r = mesh.delete_masked(threshold);
            format!("Deleted {r} masked faces")
        }
        "delete_unmasked" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            let r = mesh.delete_unmasked(threshold);
            format!("Deleted {r} unmasked faces")
        }
        "apply_noise" => {
            let Some(mesh) = get_mesh_mut(state) else { return };
            mesh.apply_noise_maker(&noise_set);
            "Noise Maker applied".to_string()
        }
        "insert_sphere" => {
            let source = Primitives::create_uv_sphere(0.1, 6, 6);
            let im_settings = InsertMeshSettings {
                scale: im_scale, twist: im_twist, normal_offset: im_offset,
                ..Default::default()
            };
            let Some(mesh) = get_mesh_mut(state) else { return };
            let added = mesh.insert_mesh_at(&source, Vec3::ZERO, Vec3::Y, &im_settings);
            format!("Inserted sphere ({added} verts)")
        }
        "insert_cube" => {
            let source = Primitives::create_cube(0.1);
            let im_settings = InsertMeshSettings {
                scale: im_scale, twist: im_twist, normal_offset: im_offset,
                ..Default::default()
            };
            let Some(mesh) = get_mesh_mut(state) else { return };
            let added = mesh.insert_mesh_at(&source, Vec3::ZERO, Vec3::Y, &im_settings);
            format!("Inserted cube ({added} verts)")
        }
        _ => return,
    };
    mark_dirty(state);
    state.set_status_message(msg);
}
