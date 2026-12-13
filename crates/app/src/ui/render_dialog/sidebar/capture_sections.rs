//! Scrollable right-hand settings sidebar for the Plumb 3D Render View.


use super::super::types::{RenderEngine, RenderEnvironmentPreset, ResolutionPreset, SamplePreset};
use crate::state::AppState;

/// Draws all production render settings, environment controls, post-processing, and export tools.
use super::post_and_export::{draw_export_section, draw_post_process_section, draw_viewport_fx_section};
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
    super::super::color_management_panel::draw_color_management_section(state, ui);
    super::super::scene_output_panel::draw_scene_properties_section(state, ui);
    super::super::scene_output_panel::draw_output_properties_section(state, ui);
    super::super::scene_output_panel::draw_render_passes_section(state, ui);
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

