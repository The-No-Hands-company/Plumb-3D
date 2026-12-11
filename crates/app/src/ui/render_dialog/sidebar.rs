//! Scrollable right-hand settings sidebar for the Plumb 3D Render View.

use core_math::Vec3;
use render_pathtracer::{PathTracerScene, PathtracerCamera, RenderBuffer};

use super::dialog::start_production_render;
use super::types::{RenderEngine, RenderEnvironmentPreset, ResolutionPreset, SamplePreset};
use crate::state::AppState;

/// Draws all production render settings, environment controls, post-processing, and export tools.
pub fn draw_sidebar_controls(state: &mut AppState, ui: &mut egui::Ui) {
    ui.heading("Render Settings");
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut state.production_render.engine,
            RenderEngine::PathTracer,
            "Plumb Ray",
        );
        ui.selectable_value(
            &mut state.production_render.engine,
            RenderEngine::DirectPbr,
            "Plumb Prism",
        );
        ui.selectable_value(
            &mut state.production_render.engine,
            RenderEngine::Draft,
            "Plumb Slate",
        );
    });
    let desc = match state.production_render.engine {
        RenderEngine::PathTracer => "Plumb Ray — Monte Carlo Path Tracing & Multi-Bounce GI",
        RenderEngine::DirectPbr => "Plumb Prism — Real-Time Direct PBR, IBL & Zero Noise",
        RenderEngine::Draft => "Plumb Slate — Fast Modeling, MatCap & CAD Diagnostics",
    };
    ui.label(
        egui::RichText::new(desc)
            .size(10.5)
            .color(egui::Color32::GRAY),
    );
    ui.add_space(6.0);

    draw_resolution_section(state, ui);
    draw_sampling_section(state, ui);
    draw_environment_section(state, ui);
    draw_camera_dof_section(state, ui);
    draw_post_process_section(state, ui);
    draw_viewport_fx_section(state, ui);
    super::color_management_panel::draw_color_management_section(state, ui);
    super::scene_output_panel::draw_scene_properties_section(state, ui);
    super::scene_output_panel::draw_output_properties_section(state, ui);
    super::scene_output_panel::draw_render_passes_section(state, ui);
    draw_export_section(state, ui);

    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(&state.production_render.status_message)
            .size(11.0)
            .color(egui::Color32::GOLD),
    );
}

fn draw_resolution_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Resolution")
        .default_open(true)
        .show(ui, |ui| {
            let current_preset = state.production_render.resolution_preset;
            egui::ComboBox::from_label("Preset")
                .selected_text(current_preset.label())
                .show_ui(ui, |ui| {
                    for preset in [
                        ResolutionPreset::Preview360p,
                        ResolutionPreset::Hd720p,
                        ResolutionPreset::FullHd1080p,
                        ResolutionPreset::Qhd1440p,
                        ResolutionPreset::Custom,
                    ] {
                        if ui
                            .selectable_value(
                                &mut state.production_render.resolution_preset,
                                preset,
                                preset.label(),
                            )
                            .clicked()
                            && preset != ResolutionPreset::Custom
                        {
                            let (w, h) = preset.dimensions();
                            state.production_render.settings.width = w;
                            state.production_render.settings.height = h;
                        }
                    }
                });

            ui.horizontal(|ui| {
                ui.label("W:");
                if ui
                    .add(
                        egui::DragValue::new(&mut state.production_render.settings.width)
                            .range(160..=3840)
                            .suffix(" px"),
                    )
                    .changed()
                {
                    state.production_render.resolution_preset = ResolutionPreset::Custom;
                }
                ui.label("H:");
                if ui
                    .add(
                        egui::DragValue::new(&mut state.production_render.settings.height)
                            .range(90..=2160)
                            .suffix(" px"),
                    )
                    .changed()
                {
                    state.production_render.resolution_preset = ResolutionPreset::Custom;
                }
            });
        });
}

fn draw_sampling_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Quality & Sampling")
        .default_open(true)
        .show(ui, |ui| {
            let current_sample_preset = state.production_render.sample_preset;
            egui::ComboBox::from_label("Samples")
                .selected_text(current_sample_preset.label())
                .show_ui(ui, |ui| {
                    for preset in [
                        SamplePreset::Draft16,
                        SamplePreset::Preview64,
                        SamplePreset::Medium128,
                        SamplePreset::High256,
                        SamplePreset::Ultra512,
                        SamplePreset::Custom,
                    ] {
                        if ui
                            .selectable_value(
                                &mut state.production_render.sample_preset,
                                preset,
                                preset.label(),
                            )
                            .clicked()
                            && preset != SamplePreset::Custom
                        {
                            state.production_render.settings.target_samples =
                                preset.target_samples();
                        }
                    }
                });

            ui.horizontal(|ui| {
                ui.label("Target SPP:");
                if ui
                    .add(
                        egui::DragValue::new(&mut state.production_render.settings.target_samples)
                            .range(1..=4096),
                    )
                    .changed()
                {
                    state.production_render.sample_preset = SamplePreset::Custom;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Max Bounces:");
                ui.add(egui::Slider::new(
                    &mut state.production_render.settings.max_bounces,
                    1..=12,
                ));
            });
            ui.horizontal(|ui| {
                ui.label("Adaptive Threshold:");
                ui.add(egui::Slider::new(
                    &mut state.production_render.settings.adaptive_threshold,
                    0.0..=0.1,
                ).text("(0 = off)"));
            });
            ui.horizontal(|ui| {
                ui.label("Motion Blur Shutter:");
                ui.add(egui::Slider::new(
                    &mut state.production_render.settings.motion_blur_shutter,
                    0.0..=1.0,
                ).text("frames"));
            });
            ui.horizontal(|ui| {
                ui.label("Shadow Cascades:");
                ui.add(egui::Slider::new(
                    &mut state.production_render.settings.shadow_cascade_count,
                    1..=4,
                ));
            });
        });
}

fn draw_environment_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Environment & Floor")
        .default_open(true)
        .show(ui, |ui| {
            let current_env = state.production_render.env_preset;
            egui::ComboBox::from_label("World")
                .selected_text(current_env.label())
                .show_ui(ui, |ui| {
                    for preset in [
                        RenderEnvironmentPreset::StudioNeutral,
                        RenderEnvironmentPreset::PhysicalSky,
                        RenderEnvironmentPreset::DarkBackdrop,
                        RenderEnvironmentPreset::CustomHdri,
                    ] {
                        ui.selectable_value(
                            &mut state.production_render.env_preset,
                            preset,
                            preset.label(),
                        );
                    }
                });

            if state.production_render.env_preset == RenderEnvironmentPreset::CustomHdri {
                ui.horizontal(|ui| {
                    if ui.button("Browse HDRI / Env...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Environment Image", &["hdr", "exr", "png", "jpg", "jpeg"])
                            .pick_file()
                        {
                            state.production_render.custom_hdri_path =
                                Some(path.to_string_lossy().to_string());
                        }
                    }
                    if state.production_render.custom_hdri_path.is_some()
                        && ui.small_button("Clear").clicked()
                    {
                        state.production_render.custom_hdri_path = None;
                    }
                });
                let label = state
                    .production_render
                    .custom_hdri_path
                    .as_deref()
                    .unwrap_or("No HDRI loaded (using Studio Neutral)");
                ui.label(egui::RichText::new(label).small().weak());
            }

            ui.checkbox(
                &mut state.production_render.include_studio_floor,
                "Include Studio Floor Plane",
            )
            .on_hover_text("Adds an optional ground pedestal below scene geometry.");
        });
}

fn draw_camera_dof_section(state: &mut AppState, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Camera & Depth of Field")
        .default_open(false)
        .show(ui, |ui| {
            let has_scene_camera = state.active_camera_node.is_some();
            ui.radio_value(
                &mut state.production_render.use_scene_camera,
                false,
                "Viewport Orbit Camera",
            );
            let scene_cam_resp = ui.add_enabled(
                has_scene_camera,
                egui::RadioButton::new(
                    state.production_render.use_scene_camera,
                    "Active Scene Camera Node",
                ),
            );
            if scene_cam_resp.clicked() {
                state.production_render.use_scene_camera = true;
            }

            ui.separator();
            ui.checkbox(
                &mut state.production_render.dof_enabled,
                "Enable Optical Blur (DoF)",
            );
            if state.production_render.dof_enabled {
                ui.add(
                    egui::Slider::new(&mut state.production_render.aperture, 0.01..=0.8)
                        .logarithmic(true)
                        .text("Aperture"),
                );
                ui.add(
                    egui::DragValue::new(&mut state.production_render.focus_distance)
                        .range(0.1..=100.0)
                        .speed(0.1)
                        .prefix("Focus: ")
                        .suffix(" m"),
                );
                if ui.button("Autofocus to Target").clicked() {
                    let eye = state.camera.eye_position();
                    state.production_render.focus_distance =
                        (eye - state.camera.target).length().max(0.1);
                }
            }

            ui.separator();
            ui.add(
                egui::Slider::new(&mut state.production_render.bevel_radius, 0.0..=0.08)
                    .suffix(" m")
                    .text("Edge Bevel"),
            );
        });
}

fn draw_post_process_section(state: &mut AppState, ui: &mut egui::Ui) {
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

fn draw_viewport_fx_section(state: &mut AppState, ui: &mut egui::Ui) {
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

fn draw_export_section(state: &mut AppState, ui: &mut egui::Ui) {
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
