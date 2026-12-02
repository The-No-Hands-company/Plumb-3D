//! Sketch-Based 3D Inflation (Teddy) & Photo-Match Camera Projection (fSpy) Studio Window.

use core_math::{Transform, Vec2};
use geo_kernel::{
    inflate_2d_silhouette, intersect_lines_2d, solve_two_vanishing_point_camera, PhotoMatchResult,
    Primitives,
};
use graph_engine::{Material, NodeData};
use std::path::PathBuf;

use crate::commands::SpawnNamedMeshCommand;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SketchPhotoTab {
    #[default]
    TeddyInflate,
    PhotoMatch,
}

#[derive(Clone)]
pub struct SketchPhotoStudioState {
    pub is_open: bool,
    pub tab: SketchPhotoTab,
    // Teddy Sketch-Based Inflation
    pub contour: Vec<Vec2>,
    pub thickness: f32,
    pub rings: usize,
    // fSpy Vanishing-Point Solver + Reference Photo
    pub photo_path: Option<PathBuf>,
    pub photo_tex: Option<egui::TextureHandle>,
    pub show_photo_in_viewport: bool,
    pub photo_opacity: f32,
    pub image_size: [f32; 2],
    /// Normalized [0..1] endpoints for two X-axis and two Z-axis perspective guide lines.
    pub x_line_a: [[f32; 2]; 2],
    pub x_line_b: [[f32; 2]; 2],
    pub z_line_a: [[f32; 2]; 2],
    pub z_line_b: [[f32; 2]; 2],
    pub dragging_handle: Option<(usize, usize)>,
    pub vp1: [f32; 2],
    pub vp2: [f32; 2],
    pub last_solve: Option<PhotoMatchResult>,
    pub status: Option<String>,
}

impl std::fmt::Debug for SketchPhotoStudioState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SketchPhotoStudioState")
            .field("is_open", &self.is_open)
            .field("tab", &self.tab)
            .field("has_photo", &self.photo_tex.is_some())
            .finish()
    }
}

impl Default for SketchPhotoStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            tab: SketchPhotoTab::TeddyInflate,
            contour: preset_star_contour(),
            thickness: 0.45,
            rings: 5,
            photo_path: None,
            photo_tex: None,
            show_photo_in_viewport: true,
            photo_opacity: 0.45,
            image_size: [1920.0, 1080.0],
            x_line_a: [[0.55, 0.72], [0.22, 0.56]],
            x_line_b: [[0.55, 0.32], [0.22, 0.44]],
            z_line_a: [[0.50, 0.72], [0.80, 0.56]],
            z_line_b: [[0.50, 0.32], [0.80, 0.44]],
            dragging_handle: None,
            vp1: [120.0, 520.0],
            vp2: [1800.0, 520.0],
            last_solve: None,
            status: None,
        }
    }
}

/// Renders the Sketch-Based 3D Inflation & Photo-Match floating studio window.
pub fn render(state: &mut AppState) {
    if !state.sketch_photo.is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    if state.sketch_photo.tab == SketchPhotoTab::PhotoMatch && state.sketch_photo.show_photo_in_viewport {
        if let Some(ref tex) = state.sketch_photo.photo_tex {
            let vp = ctx.available_rect();
            let alpha = (state.sketch_photo.photo_opacity.clamp(0.05, 0.95) * 255.0) as u8;
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("fspy_viewport_photo_backdrop"),
            ))
            .image(
                tex.id(),
                vp,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::from_white_alpha(alpha),
            );
        }
    }
    let mut open = state.sketch_photo.is_open;
    let mut do_inflate = false;
    let mut do_load_photo = false;
    let mut do_solve_camera = false;
    let mut do_spawn_ref_box = false;
    let mut do_project_texture = false;

    let vp = ctx.available_rect();
    egui::Window::new("Sketch Inflate (Teddy) & Photo-Match (fSpy)")
        .open(&mut open)
        .default_pos(super::studio_panel_default_pos(vp, state.show_left_toolbar))
        .default_width(350.0)
        .constrain_to(vp)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut state.sketch_photo.tab,
                    SketchPhotoTab::TeddyInflate,
                    "Sketch Inflate (Teddy)",
                );
                ui.selectable_value(
                    &mut state.sketch_photo.tab,
                    SketchPhotoTab::PhotoMatch,
                    "Photo-Match (fSpy)",
                );
            });
            ui.separator();

            match state.sketch_photo.tab {
                SketchPhotoTab::TeddyInflate => {
                    ui.label(
                        egui::RichText::new(
                            "Drag inside the canvas below to sketch a 2D silhouette, or pick a preset, then inflate it into a 3D mesh.",
                        )
                        .small()
                        .weak(),
                    );
                    ui.horizontal(|ui| {
                        if ui.small_button("Star").clicked() {
                            state.sketch_photo.contour = preset_star_contour();
                        }
                        if ui.small_button("Heart").clicked() {
                            state.sketch_photo.contour = preset_heart_contour();
                        }
                        if ui.small_button("Clear").clicked() {
                            state.sketch_photo.contour.clear();
                        }
                    });

                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width().max(220.0), 170.0),
                        egui::Sense::click_and_drag(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(18, 21, 28));
                    painter.rect_stroke(
                        rect,
                        6.0,
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 65, 85)),
                    );

                    if resp.drag_started() {
                        state.sketch_photo.contour.clear();
                    }
                    if resp.dragged() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let c = rect.center();
                            let scale = rect.height().min(rect.width()) * 0.4;
                            let p = Vec2::new((pos.x - c.x) / scale, (c.y - pos.y) / scale);
                            let push = state
                                .sketch_photo
                                .contour
                                .last()
                                .map(|&prev| (prev - p).length() > 0.08)
                                .unwrap_or(true);
                            if push {
                                state.sketch_photo.contour.push(p);
                            }
                        }
                    }

                    if state.sketch_photo.contour.len() >= 2 {
                        let c = rect.center();
                        let scale = rect.height().min(rect.width()) * 0.4;
                        let screen_pts: Vec<egui::Pos2> = state
                            .sketch_photo
                            .contour
                            .iter()
                            .map(|p| egui::pos2(c.x + p.x * scale, c.y - p.y * scale))
                            .collect();
                        for i in 0..screen_pts.len() {
                            let j = (i + 1) % screen_pts.len();
                            painter.line_segment(
                                [screen_pts[i], screen_pts[j]],
                                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(110, 200, 255)),
                            );
                        }
                    }

                    ui.add(
                        egui::Slider::new(&mut state.sketch_photo.thickness, 0.1..=1.5)
                            .text("Thickness"),
                    );
                    ui.add(
                        egui::Slider::new(&mut state.sketch_photo.rings, 2..=12)
                            .text("Smooth Rings"),
                    );
                    if ui
                        .add_enabled(
                            state.sketch_photo.contour.len() >= 3,
                            egui::Button::new("Inflate to 3D Mesh"),
                        )
                        .clicked()
                    {
                        do_inflate = true;
                    }
                }
                SketchPhotoTab::PhotoMatch => {
                    ui.horizontal(|ui| {
                        if ui.button("Load Reference Photo...").clicked() {
                            do_load_photo = true;
                        }
                        ui.label(format!(
                            "{:.0}x{:.0}",
                            state.sketch_photo.image_size[0], state.sketch_photo.image_size[1]
                        ));
                    });
                    if state.sketch_photo.photo_tex.is_some() {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut state.sketch_photo.show_photo_in_viewport, "Viewport Overlay");
                            ui.add(
                                egui::Slider::new(&mut state.sketch_photo.photo_opacity, 0.05..=0.95)
                                    .text("Alpha"),
                            );
                        });
                    }

                    // Interactive VP Calibration Canvas with optional reference photo
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width().max(260.0), 175.0),
                        egui::Sense::click_and_drag(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(18, 21, 28));
                    if let Some(ref tex) = state.sketch_photo.photo_tex {
                        painter.image(
                            tex.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    draw_and_drag_vp_lines(&mut state.sketch_photo, rect, &resp, &painter);

                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Solve Camera & Align").clicked() {
                            do_solve_camera = true;
                        }
                        if ui.button("+ Reference Box").clicked() {
                            do_spawn_ref_box = true;
                        }
                        if ui
                            .add_enabled(
                                state.sketch_photo.photo_path.is_some()
                                    && state.selected_node.is_some(),
                                egui::Button::new("Project Photo Texture"),
                            )
                            .clicked()
                        {
                            do_project_texture = true;
                        }
                    });
                    if let Some(res) = state.sketch_photo.last_solve {
                        ui.label(format!(
                            "Solved Focal: {:.1}px | FOV: {:.1} deg",
                            res.focal_length_px, res.fov_y_degrees
                        ));
                    }
                }
            }

            if let Some(ref msg) = state.sketch_photo.status {
                ui.separator();
                ui.label(
                    egui::RichText::new(msg)
                        .small()
                        .color(egui::Color32::from_rgb(150, 210, 255)),
                );
            }
        });

    state.sketch_photo.is_open = open;

    if do_inflate {
        let mesh = inflate_2d_silhouette(
            &state.sketch_photo.contour,
            state.sketch_photo.thickness,
            state.sketch_photo.rings,
        );
        if !mesh.faces.is_empty() {
            let cmd = Box::new(SpawnNamedMeshCommand {
                name: "Teddy_Inflated".to_string(),
                transform: Transform::from_translation(core_math::vec3(0.0, 1.0, 0.0)),
                mesh,
                created_id: None,
            });
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.sketch_photo.status =
                    Some("Inflated 2D silhouette into watertight 3D mesh (Ctrl+Z to Undo)!".to_string());
            }
        }
    }

    if do_load_photo {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            if let Ok(img) = image::open(&path) {
                let rgba = img.to_rgba8();
                let w = rgba.width();
                let h = rgba.height();
                let color_img =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                let tex = ctx.load_texture(
                    "photomatch_ref_tex",
                    color_img,
                    egui::TextureOptions::LINEAR,
                );
                state.sketch_photo.photo_tex = Some(tex);
                state.sketch_photo.photo_path = Some(path);
                state.sketch_photo.image_size = [w as f32, h as f32];
                state.sketch_photo.status =
                    Some("Loaded reference photo! Drag red (X) & blue (Z) guide lines.".to_string());
            }
        }
    }

    if do_solve_camera {
        let img = Vec2::from_array(state.sketch_photo.image_size);
        let to_px = |uv: [f32; 2]| Vec2::new(uv[0] * img.x, uv[1] * img.y);
        let vp1 = intersect_lines_2d(
            to_px(state.sketch_photo.x_line_a[0]),
            to_px(state.sketch_photo.x_line_a[1]),
            to_px(state.sketch_photo.x_line_b[0]),
            to_px(state.sketch_photo.x_line_b[1]),
        )
        .unwrap_or_else(|| Vec2::from_array(state.sketch_photo.vp1));
        let vp2 = intersect_lines_2d(
            to_px(state.sketch_photo.z_line_a[0]),
            to_px(state.sketch_photo.z_line_a[1]),
            to_px(state.sketch_photo.z_line_b[0]),
            to_px(state.sketch_photo.z_line_b[1]),
        )
        .unwrap_or_else(|| Vec2::from_array(state.sketch_photo.vp2));
        state.sketch_photo.vp1 = [vp1.x, vp1.y];
        state.sketch_photo.vp2 = [vp2.x, vp2.y];

        match solve_two_vanishing_point_camera(vp1, vp2, img) {
            Ok(res) => {
                state.camera.fov_y = res.fov_y_radians;
                state.camera.yaw = res.yaw;
                state.camera.pitch = res.pitch.clamp(-1.4, 1.4);
                state.sketch_photo.last_solve = Some(res);
                state.sketch_photo.status = Some(format!(
                    "Aligned viewport camera (FOV {:.1} deg)!",
                    res.fov_y_degrees
                ));
            }
            Err(e) => {
                state.sketch_photo.status = Some(e);
            }
        }
    }

    if do_spawn_ref_box {
        let cmd = Box::new(SpawnNamedMeshCommand {
            name: "PhotoMatch_RefBox".to_string(),
            transform: Transform::from_translation(core_math::vec3(0.0, 1.0, 0.0)),
            mesh: Primitives::create_cube(2.0),
            created_id: None,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
            state.sketch_photo.status = Some("Spawned calibrated reference box at origin!".to_string());
        }
    }

    if do_project_texture {
        if let (Some(path), Some(sel_id)) = (
            state.sketch_photo.photo_path.as_ref(),
            state.selected_node,
        ) {
            let path_str = path.to_string_lossy().to_string();
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    materials,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    let vp = state.camera.view_projection_matrix();
                    for v in base_mesh.vertices.values_mut() {
                        let world = node.world_matrix.transform_point3(v.position);
                        let clip = vp.project_point3(world);
                        v.uv = Vec2::new(clip.x * 0.5 + 0.5, 0.5 - clip.y * 0.5);
                    }
                    let mut mat = Material::new("PhotoProjected", [1.0; 4], 0.0, 0.75, 0.0, 0);
                    mat.albedo_texture_path = Some(path_str);
                    if materials.is_empty() {
                        materials.push(mat);
                    } else {
                        materials[0] = mat;
                    }
                    *cached_render_mesh = None;
                }
            }
            state.scene.mark_dirty(sel_id);
            state.sync_gpu_meshes();
            state.sketch_photo.status =
                Some("Projected reference photo onto selected mesh UVs!".to_string());
        }
    }
}

fn draw_and_drag_vp_lines(
    st: &mut SketchPhotoStudioState,
    rect: egui::Rect,
    resp: &egui::Response,
    painter: &egui::Painter,
) {
    let to_pos = |uv: [f32; 2]| {
        egui::pos2(
            rect.min.x + uv[0] * rect.width(),
            rect.min.y + uv[1] * rect.height(),
        )
    };

    if resp.drag_started() {
        if let Some(mp) = resp.interact_pointer_pos() {
            let handles = [
                st.x_line_a[0],
                st.x_line_a[1],
                st.x_line_b[0],
                st.x_line_b[1],
                st.z_line_a[0],
                st.z_line_a[1],
                st.z_line_b[0],
                st.z_line_b[1],
            ];
            let mut best = None;
            let mut best_d = 18.0_f32 * 18.0_f32;
            for (idx, uv) in handles.iter().enumerate() {
                let d = to_pos(*uv).distance_sq(mp);
                if d < best_d {
                    best_d = d;
                    best = Some((idx / 2, idx % 2));
                }
            }
            st.dragging_handle = best;
        }
    }
    if resp.drag_stopped() {
        st.dragging_handle = None;
    }
    if resp.dragged() {
        if let (Some((li, ei)), Some(mp)) = (st.dragging_handle, resp.interact_pointer_pos()) {
            let u = ((mp.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            let v = ((mp.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0);
            let line = match li {
                0 => &mut st.x_line_a,
                1 => &mut st.x_line_b,
                2 => &mut st.z_line_a,
                _ => &mut st.z_line_b,
            };
            line[ei] = [u, v];
        }
    }

    let lines = [
        (st.x_line_a, egui::Color32::from_rgb(245, 90, 90)),
        (st.x_line_b, egui::Color32::from_rgb(245, 90, 90)),
        (st.z_line_a, egui::Color32::from_rgb(90, 175, 255)),
        (st.z_line_b, egui::Color32::from_rgb(90, 175, 255)),
    ];
    for (pts, col) in lines {
        let p0 = to_pos(pts[0]);
        let p1 = to_pos(pts[1]);
        painter.line_segment([p0, p1], egui::Stroke::new(2.0_f32, col));
        painter.circle_filled(p0, 4.5, col);
        painter.circle_filled(p1, 4.5, col);
    }
}

fn preset_star_contour() -> Vec<Vec2> {
    (0..10)
        .map(|i| {
            let a = (i as f32 / 10.0) * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 1.0 } else { 0.45 };
            Vec2::new(r * a.cos(), r * a.sin())
        })
        .collect()
}

fn preset_heart_contour() -> Vec<Vec2> {
    (0..24)
        .map(|i| {
            let t = (i as f32 / 24.0) * std::f32::consts::TAU;
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            Vec2::new(x / 16.0, y / 16.0)
        })
        .collect()
}
