//! Sketch-Based 3D Inflation (Teddy) & Photo-Match Camera Projection (fSpy) Studio Window.

use core_math::{Transform, Vec2};
use geo_kernel::{
    inflate_2d_silhouette, solve_two_vanishing_point_camera, PhotoMatchResult, Primitives,
};
use graph_engine::SceneNode;

use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SketchPhotoTab {
    #[default]
    TeddyInflate,
    PhotoMatch,
}

#[derive(Debug, Clone)]
pub struct SketchPhotoStudioState {
    pub is_open: bool,
    pub tab: SketchPhotoTab,
    // Teddy Sketch-Based Inflation
    pub contour: Vec<Vec2>,
    pub thickness: f32,
    pub rings: usize,
    // fSpy Vanishing-Point Solver
    pub image_size: [f32; 2],
    pub vp1: [f32; 2],
    pub vp2: [f32; 2],
    pub last_solve: Option<PhotoMatchResult>,
    pub status: Option<String>,
}

impl Default for SketchPhotoStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            tab: SketchPhotoTab::TeddyInflate,
            contour: preset_star_contour(),
            thickness: 0.45,
            rings: 5,
            image_size: [1920.0, 1080.0],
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
    let mut open = state.sketch_photo.is_open;
    let mut do_inflate = false;
    let mut do_solve_camera = false;
    let mut do_spawn_ref_box = false;

    egui::Window::new("Sketch Inflate (Teddy) & Photo-Match (fSpy)")
        .open(&mut open)
        .default_width(320.0)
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

                    // Interactive 2D Silhouette Drawing Canvas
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
                    ui.label(
                        egui::RichText::new(
                            "Enter 2 orthogonal vanishing points (X & Z axes) in image pixels to solve camera FOV and orientation.",
                        )
                        .small()
                        .weak(),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Image:");
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.image_size[0]).prefix("W "));
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.image_size[1]).prefix("H "));
                    });
                    ui.horizontal(|ui| {
                        ui.label("VP1 (X):");
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.vp1[0]).prefix("X "));
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.vp1[1]).prefix("Y "));
                    });
                    ui.horizontal(|ui| {
                        ui.label("VP2 (Z):");
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.vp2[0]).prefix("X "));
                        ui.add(egui::DragValue::new(&mut state.sketch_photo.vp2[1]).prefix("Y "));
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Solve Camera & Align").clicked() {
                            do_solve_camera = true;
                        }
                        if ui.button("+ Reference Box").clicked() {
                            do_spawn_ref_box = true;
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
                ui.label(egui::RichText::new(msg).small().color(egui::Color32::from_rgb(150, 210, 255)));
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
            let id = state.scene.add_node(SceneNode::new_mesh(
                "Teddy_Inflated",
                Transform::from_translation(core_math::vec3(0.0, 1.0, 0.0)),
                mesh,
            ));
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.sketch_photo.status = Some("Inflated 2D silhouette into watertight 3D mesh!".to_string());
        }
    }

    if do_solve_camera {
        let vp1 = Vec2::from_array(state.sketch_photo.vp1);
        let vp2 = Vec2::from_array(state.sketch_photo.vp2);
        let img = Vec2::from_array(state.sketch_photo.image_size);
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
        let id = state.scene.add_node(SceneNode::new_mesh(
            "PhotoMatch_RefBox",
            Transform::from_translation(core_math::vec3(0.0, 1.0, 0.0)),
            Primitives::create_cube(2.0),
        ));
        state.selected_node = Some(id);
        state.sync_gpu_meshes();
        state.sketch_photo.status = Some("Spawned calibrated reference box at origin!".to_string());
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
