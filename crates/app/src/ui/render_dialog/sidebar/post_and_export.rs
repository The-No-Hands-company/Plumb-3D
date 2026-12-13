//! Scrollable right-hand settings sidebar for the Plumb 3D Render View.

use core_math::Vec3;
use render_pathtracer::{PathTracerScene, PathtracerCamera, RenderBuffer};

use super::super::dialog::start_production_render;
use crate::state::AppState;

/// Draws all production render settings, environment controls, post-processing, and export tools.
pub(super) fn draw_post_process_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Post-Processing & Denoiser")
        .default_open(false)
        .show(ui, |ui| {
            let post = &mut state.production_render.post_process;
            ui.checkbox(&mut post.enabled, "Enable Post-Processing");
            if !post.enabled {
                return;
            }
            ui.checkbox(&mut post.filmic_tonemap, "Filmic Tone Mapping");
            if post.filmic_tonemap {
                ui.checkbox(&mut post.agx_tonemap, "AgX (Highlight Preserving)");
            }
            ui.checkbox(&mut post.denoise_enabled, "Wavelet Denoiser");
            if post.denoise_enabled {
                ui.add(egui::Slider::new(&mut post.denoise_settings.passes, 1..=4).text("Passes"));
            }
            ui.checkbox(&mut post.bloom_enabled, "Optical Bloom");
            if post.bloom_enabled {
                ui.add(egui::Slider::new(&mut post.bloom_intensity, 0.0..=1.0).text("Intensity"));
                ui.add(egui::Slider::new(&mut post.bloom_threshold, 0.5..=3.0).text("Threshold"));
            }
            ui.add(egui::Slider::new(&mut post.exposure, 0.2..=3.0).text("Exposure EV"));
            ui.add(egui::Slider::new(&mut post.contrast, 0.7..=1.5).text("Contrast"));
            ui.add(egui::Slider::new(&mut post.saturation, 0.0..=2.0).text("Saturation"));
            ui.add(egui::Slider::new(&mut post.temperature, -1.0..=1.0).text("Temperature"));
            ui.add(egui::Slider::new(&mut post.vignette_intensity, 0.0..=0.8).text("Vignette"));
            ui.add(
                egui::Slider::new(&mut post.chromatic_aberration, 0.0..=1.0).text("Chromatic"),
            );
            ui.add(egui::Slider::new(&mut post.lens_distortion, -1.0..=1.0).text("Lens Distort"));
            ui.add(egui::Slider::new(&mut post.sharpen_amount, 0.0..=2.0).text("Sharpen"));
            ui.add(egui::Slider::new(&mut post.film_grain_intensity, 0.0..=1.0).text("Film Grain"));

            egui::CollapsingHeader::new("3-Way Color Balance")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Lift (Shadows)").small());
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut post.color_lift[0]).speed(0.005).range(-0.5..=0.5_f32).prefix("R:"));
                        ui.add(egui::DragValue::new(&mut post.color_lift[1]).speed(0.005).range(-0.5..=0.5_f32).prefix("G:"));
                        ui.add(egui::DragValue::new(&mut post.color_lift[2]).speed(0.005).range(-0.5..=0.5_f32).prefix("B:"));
                    });
                    ui.label(egui::RichText::new("Gamma (Midtones)").small());
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut post.color_gamma[0]).speed(0.01).range(0.1..=4.0_f32).prefix("R:"));
                        ui.add(egui::DragValue::new(&mut post.color_gamma[1]).speed(0.01).range(0.1..=4.0_f32).prefix("G:"));
                        ui.add(egui::DragValue::new(&mut post.color_gamma[2]).speed(0.01).range(0.1..=4.0_f32).prefix("B:"));
                    });
                    ui.label(egui::RichText::new("Gain (Highlights)").small());
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut post.color_gain[0]).speed(0.01).range(0.0..=4.0_f32).prefix("R:"));
                        ui.add(egui::DragValue::new(&mut post.color_gain[1]).speed(0.01).range(0.0..=4.0_f32).prefix("G:"));
                        ui.add(egui::DragValue::new(&mut post.color_gain[2]).speed(0.01).range(0.0..=4.0_f32).prefix("B:"));
                    });
                    if ui.button("Reset Balance").clicked() {
                        post.color_lift = [0.0; 3];
                        post.color_gamma = [1.0; 3];
                        post.color_gain = [1.0; 3];
                    }
                });
        });
}

pub(super) fn draw_viewport_fx_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Viewport FX (SSAO · Bloom · IBL · Hair)")
        .default_open(false)
        .show(ui, |ui| {
            // SSAO
            ui.separator();
            ui.label(egui::RichText::new("Screen-Space AO").strong());
            ui.checkbox(&mut state.ssao.enabled, "Enable SSAO");
            if state.ssao.enabled {
                ui.add(egui::Slider::new(&mut state.ssao.radius, 0.05..=2.0).text("Radius"));
                ui.add(egui::Slider::new(&mut state.ssao.bias, 0.001..=0.1).text("Bias").logarithmic(true));
                ui.add(egui::Slider::new(&mut state.ssao.samples, 4..=64).text("Samples"));
                ui.add(egui::Slider::new(&mut state.ssao.power, 0.5..=4.0).text("Power"));
            }
            // Viewport Bloom
            ui.separator();
            ui.label(egui::RichText::new("Viewport Bloom").strong());
            ui.checkbox(&mut state.viewport_bloom.enabled, "Enable Bloom");
            if state.viewport_bloom.enabled {
                ui.add(egui::Slider::new(&mut state.viewport_bloom.threshold, 0.3..=3.0).text("Threshold"));
                ui.add(egui::Slider::new(&mut state.viewport_bloom.knee, 0.0..=1.0).text("Knee"));
                ui.add(egui::Slider::new(&mut state.viewport_bloom.intensity, 0.0..=2.0).text("Intensity"));
                ui.add(egui::Slider::new(&mut state.viewport_bloom.radius, 1.0..=12.0).text("Radius px"));
            }
            // IBL Probe
            ui.separator();
            ui.label(egui::RichText::new("IBL Light Probe (SH9)").strong());
            ui.checkbox(&mut state.ibl_probe.enabled, "Enable IBL Probe");
            if state.ibl_probe.enabled {
                ui.add(egui::Slider::new(&mut state.ibl_probe.intensity, 0.0..=4.0).text("Intensity"));
                ui.add(egui::Slider::new(&mut state.ibl_probe.rotation_deg, 0.0..=360.0).text("Env Rotation°"));
                ui.horizontal(|ui| {
                    ui.label("Sky Tint:");
                    ui.color_edit_button_rgb(&mut state.ibl_probe.sky_tint);
                });
                ui.horizontal(|ui| {
                    ui.label("Horizon Tint:");
                    ui.color_edit_button_rgb(&mut state.ibl_probe.horizon_tint);
                });
                ui.horizontal(|ui| {
                    ui.label("Ground Tint:");
                    ui.color_edit_button_rgb(&mut state.ibl_probe.ground_tint);
                });
            }
            // Hair / Fur
            ui.separator();
            ui.label(egui::RichText::new("Hair / Fur Strands").strong());
            ui.checkbox(&mut state.hair_viewport.enabled, "Enable Hair Rendering");
            if state.hair_viewport.enabled {
                ui.add(egui::Slider::new(&mut state.hair_viewport.strands_per_guide, 1..=32).text("Strands/Guide"));
                ui.add(egui::Slider::new(&mut state.hair_viewport.strand_length, 0.02..=1.0).text("Length"));
                ui.add(egui::Slider::new(&mut state.hair_viewport.segments, 2..=16).text("Segments"));
                ui.add(egui::Slider::new(&mut state.hair_viewport.curl_radius, 0.0..=0.2).text("Curl Radius"));
                ui.add(egui::Slider::new(&mut state.hair_viewport.specular_exp, 10.0..=200.0).text("Specular"));
                ui.horizontal(|ui| {
                    ui.label("Root Color:");
                    ui.color_edit_button_rgb(&mut state.hair_viewport.root_color);
                });
                ui.horizontal(|ui| {
                    ui.label("Tip Color:");
                    ui.color_edit_button_rgb(&mut state.hair_viewport.tip_color);
                });
            }
        });
}

pub(super) fn draw_export_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Export & Turntable")
        .default_open(true)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Path:");
                ui.text_edit_singleline(&mut state.production_render.export_path);
            });
            let can_save = state
                .production_render
                .buffer
                .as_ref()
                .is_some_and(|b| b.samples_rendered > 0);
            if ui
                .add_enabled(can_save, egui::Button::new("Save Image as PNG"))
                .clicked()
            {
                if let Some(buf) = &state.production_render.buffer {
                    let path = state.production_render.export_path.clone();
                    let res = if state.production_render.post_process.enabled {
                        buf.save_png_post_processed(&path, &state.production_render.post_process)
                    } else {
                        buf.save_png_filmic(&path, true)
                    };
                    state.production_render.status_message = match res {
                        Ok(()) => format!("Saved successfully to {}", path),
                        Err(e) => format!("Error: {}", e),
                    };
                }
            }

            let tt_id = ui.make_persistent_id("turntable_frame_count");
            let mut frames = ui
                .data_mut(|d| d.get_temp::<usize>(tt_id))
                .unwrap_or(16);
            ui.horizontal(|ui| {
                ui.label("Turntable:");
                ui.add(egui::DragValue::new(&mut frames).range(4..=72));
                if ui.button("Export PNGs...").clicked() {
                    export_turntable_sequence(state, frames);
                }
            });
            ui.data_mut(|d| d.insert_temp(tt_id, frames));
        });

    ui.add_space(6.0);
    if !state.production_render.is_rendering {
        let btn_text = if state.production_render.buffer.is_some() {
            "Re-render (F12)"
        } else {
            "Start Render (F12)"
        };
        if ui
            .add_sized(
                [ui.available_width(), 30.0],
                egui::Button::new(egui::RichText::new(btn_text).strong().size(13.5)),
            )
            .clicked()
        {
            start_production_render(state);
        }
    }
}

fn export_turntable_sequence(state: &mut AppState, frames: usize) {
    let Some(folder) = rfd::FileDialog::new().pick_folder() else {
        return;
    };
    let w = state.production_render.settings.width.max(128);
    let h = state.production_render.settings.height.max(128);
    let samples = state.production_render.settings.target_samples.clamp(1, 16);
    let bounces = state.production_render.settings.max_bounces;
    let scene = PathTracerScene::from_scene_graph_with_floor(
        &state.scene,
        state.production_render.include_studio_floor,
    );
    let eye0 = state.camera.eye_position();
    let target = state.camera.target;
    let rel = eye0 - target;
    let aspect = w as f32 / h as f32;
    for idx in 0..frames {
        let ang = (idx as f32 / frames as f32) * std::f32::consts::TAU;
        let (s, c) = ang.sin_cos();
        let rotated = Vec3::new(rel.x * c - rel.z * s, rel.y, rel.x * s + rel.z * c);
        let cam = PathtracerCamera::new_thin_lens(
            target + rotated,
            target,
            Vec3::Y,
            state.camera.fov_y,
            aspect,
            0.0,
            state.production_render.focus_distance,
        );
        let mut buf = RenderBuffer::new(w, h);
        for _ in 0..samples {
            buf.render_sample_pass(&scene, &cam, bounces, None);
        }
        let out_file = folder.join(format!("turntable_{:03}.png", idx));
        let _ = buf.save_png_filmic(&out_file.to_string_lossy(), true);
    }
    state.production_render.status_message = format!(
        "Exported {} turntable frames to {}",
        frames,
        folder.display()
    );
}
