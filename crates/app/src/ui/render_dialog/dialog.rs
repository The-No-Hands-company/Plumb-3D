//! Industry-standard landscape Render View window (`Plumb 3D Render View`).

use core_math::Vec3;
use render_pathtracer::{PathTracerScene, PathtracerCamera, RenderBuffer, RenderPassView};
use std::time::Instant;

use super::render_layers::draw_render_layers_panel;
use super::sidebar::draw_sidebar_controls;
use super::types::{RenderEngine, RenderEnvironmentPreset};
use crate::state::AppState;

/// Draws the floating Production Render View window with a centered framebuffer and right sidebar.
pub fn draw_render_dialog(state: &mut AppState) {
    if !state.production_render.show_dialog {
        return;
    }

    step_progressive_render(state);

    let ctx = state.egui_ctx.clone();
    let mut show = state.production_render.show_dialog;
    let screen = ctx.screen_rect();
    let max_win = (screen.size() - egui::vec2(24.0, 48.0)).max(egui::vec2(480.0, 360.0));
    let default_win = egui::vec2(960.0, 600.0).min(max_win);

    egui::Window::new("Plumb 3D Render View")
        .open(&mut show)
        .constrain_to(screen)
        .default_pos(screen.left_top() + egui::vec2(12.0, 36.0))
        .default_size(default_win)
        .max_size(max_win)
        .min_width(480.0_f32.min(max_win.x))
        .min_height(360.0_f32.min(max_win.y))
        .resizable(true)
        .show(&ctx, |ui| {
            let total_h = ui.available_height().max(280.0);
            let sidebar_w = (285.0_f32).min(ui.available_width() * 0.36).max(200.0);
            let canvas_w = (ui.available_width() - sidebar_w - 16.0).max(220.0);

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(canvas_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        draw_preview_canvas(state, ui, total_h);
                    },
                );

                ui.separator();

                ui.allocate_ui_with_layout(
                    egui::vec2(sidebar_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("render_dialog_sidebar_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                draw_sidebar_controls(state, ui);
                            });
                    },
                );
            });
        });

    state.production_render.show_dialog = show;
}

fn draw_preview_canvas(state: &mut AppState, ui: &mut egui::Ui, total_h: f32) {
    let current_samples = state
        .production_render
        .buffer
        .as_ref()
        .map(|b| b.samples_rendered)
        .unwrap_or(0);
    let target_samples = state.production_render.settings.target_samples.max(1);
    let is_rendering = state.production_render.is_rendering;
    let is_paused = state.production_render.is_paused;

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Framebuffer")
                .strong()
                .color(egui::Color32::WHITE),
        );
        ui.label(
            egui::RichText::new(format!(
                "{}x{} | {}/{} SPP",
                state.production_render.settings.width,
                state.production_render.settings.height,
                current_samples,
                target_samples
            ))
            .small()
            .color(egui::Color32::from_rgb(140, 160, 190)),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !is_rendering {
                let btn_text = if current_samples > 0 {
                    "Re-render (F12)"
                } else {
                    "Start Render (F12)"
                };
                if ui
                    .button(
                        egui::RichText::new(btn_text)
                            .strong()
                            .color(egui::Color32::from_rgb(226, 179, 87)),
                    )
                    .clicked()
                {
                    start_production_render(state);
                }
            } else {
                if ui.button("Stop").clicked() {
                    state.production_render.is_rendering = false;
                    state.production_render.status_message = "Render stopped by user".to_string();
                }
                let pause_text = if is_paused { "Resume" } else { "Pause" };
                if ui.button(pause_text).clicked() {
                    state.production_render.is_paused = !is_paused;
                }
            }

            let mut aov_changed = false;
            for (pv, lbl) in [
                (RenderPassView::Beauty, "Beauty"),
                (RenderPassView::Albedo, "Albedo"),
                (RenderPassView::Normal, "Normal"),
                (RenderPassView::Depth, "Depth"),
                (RenderPassView::ObjectId, "Object ID"),
                (RenderPassView::Emission, "Emission"),
                (RenderPassView::Roughness, "Roughness"),
                (RenderPassView::Metallic, "Metallic"),
                (RenderPassView::AmbientOcclusion, "AO"),
            ] {
                if ui
                    .selectable_label(state.production_render.pass_view == pv, lbl)
                    .clicked()
                {
                    state.production_render.pass_view = pv;
                    aov_changed = true;
                }
            }
            if aov_changed {
                refresh_render_preview_texture(state, true);
            }
            ui.separator();
            if ui
                .selectable_label(state.production_render.show_render_layers, "Layers")
                .on_hover_text("Show / hide the Render Layers panel")
                .clicked()
            {
                state.production_render.show_render_layers =
                    !state.production_render.show_render_layers;
            }
        });
    });

    ui.add_space(4.0);

    let footer_h = if state.production_render.buffer.is_some() {
        44.0
    } else {
        6.0
    };
    let canvas_h = (total_h - 36.0 - footer_h).max(220.0);
    let canvas_size = egui::vec2(ui.available_width(), canvas_h);

    egui::Frame::none()
        .fill(egui::Color32::from_rgb(14, 16, 20))
        .stroke(egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgb(38, 44, 56),
        ))
        .rounding(egui::Rounding::same(6.0))
        .show(ui, |ui| {
            ui.set_min_size(canvas_size);
            if let Some(tex) = &state.production_render.texture_handle {
                let img_size = tex.size_vec2();
                let aspect = img_size.x / img_size.y.max(1.0);
                let max_w = (canvas_size.x - 16.0).max(64.0);
                let max_h = (canvas_size.y - 16.0).max(64.0);
                let (draw_w, draw_h) = if max_w / max_h > aspect {
                    (max_h * aspect, max_h)
                } else {
                    (max_w, max_w / aspect)
                };
                ui.allocate_ui_with_layout(
                    canvas_size,
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(draw_w, draw_h)));
                    },
                );
            } else {
                ui.allocate_ui_with_layout(
                    canvas_size,
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Plumb 3D Render View")
                                    .size(17.0)
                                    .color(egui::Color32::WHITE),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(
                                    "Click 'Start Render (F12)' to begin path tracing",
                                )
                                .size(12.0)
                                .color(egui::Color32::GRAY),
                            );
                        });
                    },
                );
            }
        });

    // ── Render Layers side panel (collapsible) ────────────────────────────────
    if state.production_render.show_render_layers {
        ui.separator();
        draw_render_layers_panel(ui, &mut state.production_render.render_layers);
    }

    if let Some(buf) = &state.production_render.buffer {
        ui.add_space(6.0);
        let current = buf.samples_rendered;
        let target = state.production_render.settings.target_samples.max(1);
        let progress = (current as f32 / target as f32).clamp(0.0, 1.0);

        ui.add(egui::ProgressBar::new(progress).text(format!(
            "Sample {} / {} ({:.0}%)",
            current,
            target,
            progress * 100.0
        )));

        let elapsed = state.production_render.total_elapsed_secs;
        let sps = if elapsed > 0.05 {
            current as f32 / elapsed
        } else {
            0.0
        };
        ui.label(
            egui::RichText::new(format!("Elapsed: {:.1}s  |  Speed: {:.1} spp/s", elapsed, sps))
                .size(11.0)
                .color(egui::Color32::LIGHT_GRAY),
        );
    }
}

/// Initializes scene BVH, environment preset, and camera, then starts rendering.
pub fn start_production_render(state: &mut AppState) {
    state.sync_gpu_meshes();

    let width = state.production_render.settings.width;
    let height = state.production_render.settings.height;
    let aspect_ratio = width as f32 / height as f32;

    let mut scene = PathTracerScene::from_scene_graph_with_floor(
        &state.scene,
        state.production_render.include_studio_floor,
    );
    scene.bevel_radius = state.production_render.bevel_radius;

    match state.production_render.env_preset {
        RenderEnvironmentPreset::StudioNeutral => {
            scene = scene.with_background(
                Vec3::new(0.22, 0.24, 0.28),
                Vec3::new(0.34, 0.36, 0.40),
                Vec3::new(0.12, 0.13, 0.15),
            );
        }
        RenderEnvironmentPreset::PhysicalSky => {
            scene = scene.with_background(
                Vec3::new(0.32, 0.52, 0.92),
                Vec3::new(0.82, 0.86, 0.94),
                Vec3::new(0.16, 0.17, 0.20),
            );
        }
        RenderEnvironmentPreset::DarkBackdrop => {
            scene = scene.with_background(
                Vec3::new(0.04, 0.045, 0.055),
                Vec3::new(0.07, 0.075, 0.09),
                Vec3::new(0.025, 0.025, 0.03),
            );
        }
        RenderEnvironmentPreset::CustomHdri => {
            if let Some(ref path) = state.production_render.custom_hdri_path {
                scene = scene.with_environment_map_path(path);
            }
        }
    }

    let aperture = if state.production_render.dof_enabled {
        state.production_render.aperture
    } else {
        0.0
    };
    let focus_dist = state.production_render.focus_distance;

    let camera = if let (true, Some(cam_id)) = (
        state.production_render.use_scene_camera,
        state.active_camera_node,
    ) {
        if let Some(cam_node) = state.scene.nodes.get(cam_id) {
            let look_from = cam_node.world_matrix.transform_point3(Vec3::ZERO);
            let look_dir = -cam_node
                .world_matrix
                .transform_vector3(Vec3::Z)
                .normalize_or_zero();
            let look_at = look_from + look_dir * focus_dist;
            let vup = cam_node
                .world_matrix
                .transform_vector3(Vec3::Y)
                .normalize_or_zero();
            let fov = if let graph_engine::NodeData::Camera { fov_y_radians, .. } = cam_node.data {
                fov_y_radians
            } else {
                45.0_f32.to_radians()
            };
            PathtracerCamera::new_thin_lens(
                look_from,
                look_at,
                vup,
                fov,
                aspect_ratio,
                aperture,
                focus_dist,
            )
        } else {
            create_viewport_pathtracer_camera(state, aspect_ratio)
        }
    } else {
        create_viewport_pathtracer_camera(state, aspect_ratio)
    };

    if matches!(
        state.production_render.engine,
        RenderEngine::DirectPbr | RenderEngine::Draft
    ) {
        let mut buffer = RenderBuffer::new(width, height);
        for _ in 0..4 {
            buffer.render_sample_pass(&scene, &camera, 1, None);
        }
        buffer.samples_rendered = 4;

        let mut post = state.production_render.post_process;
        post.denoise_enabled = true;
        let rgba = buffer.to_rgba8_post_processed(&post);
        let color_image =
            egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
        if let Some(tex) = &mut state.production_render.texture_handle {
            tex.set(color_image, egui::TextureOptions::LINEAR);
        } else {
            state.production_render.texture_handle = Some(state.egui_ctx.load_texture(
                "render_preview_tex",
                color_image,
                egui::TextureOptions::LINEAR,
            ));
        }
        state.production_render.buffer = Some(buffer);
        state.production_render.scene = Some(scene);
        state.production_render.camera = Some(camera);
        state.production_render.is_rendering = false;
        state.production_render.is_paused = false;
        state.production_render.total_elapsed_secs = 0.05;
        state.production_render.status_message =
            "Direct PBR Snapshot Complete (Instant / Zero Noise)".to_string();
        return;
    }

    state.production_render.buffer = Some(RenderBuffer::new(width, height));
    state.production_render.scene = Some(scene);
    state.production_render.camera = Some(camera);
    state.production_render.is_rendering = true;
    state.production_render.is_paused = false;
    state.production_render.render_start_instant = Some(Instant::now());
    state.production_render.total_elapsed_secs = 0.0;
    state.production_render.status_message = format!(
        "Rendering {}x{} at {} target SPP...",
        width, height, state.production_render.settings.target_samples
    );
}

fn create_viewport_pathtracer_camera(state: &AppState, aspect_ratio: f32) -> PathtracerCamera {
    let look_from = state.camera.eye_position();
    let look_at = state.camera.target;
    let vup = Vec3::Y;
    let fov = state.camera.fov_y;
    let aperture = if state.production_render.dof_enabled {
        state.production_render.aperture
    } else {
        0.0
    };
    PathtracerCamera::new_thin_lens(
        look_from,
        look_at,
        vup,
        fov,
        aspect_ratio,
        aperture,
        state.production_render.focus_distance,
    )
}

fn step_progressive_render(state: &mut AppState) {
    if !state.production_render.is_rendering || state.production_render.is_paused {
        return;
    }

    let target = state.production_render.settings.target_samples.max(1);
    let max_bounces = state.production_render.settings.max_bounces;
    let adaptive_thresh = state.production_render.settings.adaptive_threshold;
    let spf = state.production_render.samples_per_frame.max(1);

    let mut finished = false;
    if let (Some(buf), Some(scene), Some(cam)) = (
        &mut state.production_render.buffer,
        &state.production_render.scene,
        &state.production_render.camera,
    ) {
        for _ in 0..spf {
            if buf.samples_rendered >= target {
                finished = true;
                break;
            }
            buf.render_sample_pass_adaptive(scene, cam, max_bounces, adaptive_thresh, None);
        }

        if buf.samples_rendered >= target {
            finished = true;
        }

        if let Some(start) = state.production_render.render_start_instant {
            state.production_render.total_elapsed_secs = start.elapsed().as_secs_f32();
        }

        let samples_done = buf.samples_rendered;
        if finished {
            state.production_render.is_rendering = false;
            state.production_render.status_message = format!(
                "Completed {} samples in {:.1}s",
                samples_done, state.production_render.total_elapsed_secs
            );
        } else {
            state.window.request_redraw();
        }
    }
    refresh_render_preview_texture(state, finished);
}

fn refresh_render_preview_texture(state: &mut AppState, allow_denoise: bool) {
    let Some(buf) = &state.production_render.buffer else {
        return;
    };
    let rgba = if state.production_render.pass_view != RenderPassView::Beauty {
        buf.to_rgba8_pass(
            state.production_render.pass_view,
            &state.production_render.post_process,
        )
    } else if state.production_render.post_process.enabled {
        let mut post = state.production_render.post_process;
        if !allow_denoise {
            post.denoise_enabled = false;
        }
        buf.to_rgba8_post_processed(&post)
    } else {
        buf.to_rgba8_filmic()
    };

    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [buf.width as usize, buf.height as usize],
        &rgba,
    );
    if let Some(tex) = &mut state.production_render.texture_handle {
        tex.set(color_image, egui::TextureOptions::LINEAR);
    } else {
        state.production_render.texture_handle = Some(state.egui_ctx.load_texture(
            "render_preview_tex",
            color_image,
            egui::TextureOptions::LINEAR,
        ));
    }
}
