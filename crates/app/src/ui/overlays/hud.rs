use core_math::Vec3;
use graph_engine::NodeData;
use render_viewport::ViewportCamera;

use crate::state::AppState;
use crate::types::*;

/// Interactive 6-Axis 3D Viewport Navigation Orbit Gizmo (Blender 4.x / Maya / Plasticity Style)
fn draw_viewport_orientation_compass(camera: &mut ViewportCamera, ui: &mut egui::Ui) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(76.0, 76.0), egui::Sense::click_and_drag());
    let center = rect.center();
    let painter = ui.painter();

    // 1. Sleek dark frosted glass disc background
    painter.circle_filled(center, 34.0, egui::Color32::from_black_alpha(175));
    painter.circle_stroke(
        center,
        34.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(60, 65, 78)),
    );

    let view_mat = camera.view_matrix();
    let mut changed = false;

    // Handle direct click-and-drag orbiting on the navigation sphere
    if response.dragged() {
        let delta = response.drag_delta();
        camera.orbit(delta.x * 2.0, delta.y * 2.0);
        changed = true;
    }

    // 6 Directional Cardinal View Axes (+X, -X, +Y, -Y, +Z, -Z)
    let axes = [
        // +X: Right
        (
            Vec3::X,
            egui::Color32::from_rgb(250, 60, 60),
            "X",
            -std::f32::consts::FRAC_PI_2,
            0.0_f32,
            "Right View (+X)",
        ),
        // -X: Left
        (
            -Vec3::X,
            egui::Color32::from_rgb(140, 40, 40),
            "",
            std::f32::consts::FRAC_PI_2,
            0.0_f32,
            "Left View (-X)",
        ),
        // +Y: Top
        (
            Vec3::Y,
            egui::Color32::from_rgb(50, 225, 75),
            "Y",
            0.0_f32,
            std::f32::consts::FRAC_PI_2 - 0.001_f32,
            "Top View (+Y)",
        ),
        // -Y: Bottom
        (
            -Vec3::Y,
            egui::Color32::from_rgb(30, 120, 45),
            "",
            0.0_f32,
            -std::f32::consts::FRAC_PI_2 + 0.001_f32,
            "Bottom View (-Y)",
        ),
        // +Z: Front
        (
            Vec3::Z,
            egui::Color32::from_rgb(50, 135, 255),
            "Z",
            0.0_f32,
            0.0_f32,
            "Front View (+Z)",
        ),
        // -Z: Back
        (
            -Vec3::Z,
            egui::Color32::from_rgb(28, 70, 145),
            "",
            std::f32::consts::PI,
            0.0_f32,
            "Back View (-Z)",
        ),
    ];

    // Sort by Camera-Space Depth (Z) so front bubbles naturally overlap back bubbles
    let mut sorted_axes: Vec<_> = axes
        .iter()
        .map(|(axis_vec, color, label, target_yaw, target_pitch, tip)| {
            let cam_space = view_mat.transform_vector3(*axis_vec);
            (cam_space, *color, *label, *target_yaw, *target_pitch, *tip)
        })
        .collect();

    sorted_axes.sort_by(|a, b| {
        a.0.z
            .partial_cmp(&b.0.z)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (cam_space, color, label, target_yaw, target_pitch, tip) in sorted_axes {
        let len = 23.0_f32;
        let bubble_pos = egui::pos2(center.x + cam_space.x * len, center.y - cam_space.y * len);

        let is_front = cam_space.z >= -0.05;
        let bubble_r = if is_front { 6.5_f32 } else { 4.5_f32 };
        let hit_rect = egui::Rect::from_center_size(bubble_pos, egui::vec2(16.0, 16.0));
        let is_hovered = ui.rect_contains_pointer(hit_rect);

        // Draw connecting axis line from center to bubble
        let line_w = if is_front { 2.2_f32 } else { 1.2_f32 };
        painter.line_segment([center, bubble_pos], egui::Stroke::new(line_w, color));

        // Hover glow
        if is_hovered {
            painter.circle_stroke(
                bubble_pos,
                bubble_r + 2.5,
                egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(255, 235, 80)),
            );
        }

        // Draw Axis Bubble
        painter.circle_filled(bubble_pos, bubble_r, color);
        if !label.is_empty() {
            painter.text(
                bubble_pos,
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::monospace(9.0),
                egui::Color32::WHITE,
            );
        }

        if is_hovered {
            response.clone().on_hover_text(tip);
            if ui.input(|i| i.pointer.primary_clicked()) {
                camera.projection = render_viewport::CameraProjection::Orthographic;
                camera.yaw = target_yaw;
                camera.pitch = target_pitch;
                changed = true;
            }
        }
    }

    changed
}

pub fn render(state: &mut AppState) {
    let vp = state.egui_ctx.available_rect();

    // 1. Render Viewport Statistics Heads-Up Display (HUD)
    if state.show_viewport_hud {
        let left_offset = if state.show_left_toolbar { 132.0 } else { 14.0 };
        let hud_x = vp.min.x + left_offset;
        let hud_y = vp.min.y + 12.0;

        let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
        egui::Window::new("Scene Statistics")
            .id(egui::Id::new("viewport_hud_overlay_window"))
            .pivot(egui::Align2::LEFT_TOP)
            .default_pos(egui::pos2(hud_x, hud_y))
            .constrain_to(vp)
            .collapsible(true)
            .resizable(false)
            .title_bar(true)
            .frame(tokens.floating_frame(&state.egui_ctx, egui::Margin::symmetric(10.0, 7.0)))
            .show(&state.egui_ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Mode:").small().weak());
                    ui.label(
                        egui::RichText::new(format!("{:?}", state.interaction_mode))
                            .small()
                            .color(tokens.text_primary),
                    );
                });
                ui.separator();

                let mut total_verts = 0;
                let mut total_edges = 0;
                let mut total_faces = 0;
                let mut active_mesh_stats: Option<(String, usize, usize, usize, Vec3, Vec3)> = None;

                for (node_id, node) in &state.scene.nodes {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        let v_cnt = base_mesh.vertices.len();
                        let e_cnt = base_mesh.edges.len();
                        let f_cnt = base_mesh.faces.len();
                        total_verts += v_cnt;
                        total_edges += e_cnt;
                        total_faces += f_cnt;

                        if Some(node_id) == state.selected_node {
                            active_mesh_stats = Some((
                                node.name.clone(),
                                v_cnt,
                                e_cnt,
                                f_cnt,
                                base_mesh.bounding_dimensions(),
                                base_mesh.bounding_center(),
                            ));
                        }
                    }
                }

                if let Some((name, v, e, f, dims, _center)) = active_mesh_stats {
                    ui.label(
                        egui::RichText::new(format!("Active: {}", name))
                            .color(tokens.text_primary)
                            .strong(),
                    );
                    ui.horizontal(|ui| {
                        ui.monospace(format!("Verts: {} | Edges: {} | Faces: {}", v, e, f));
                    });
                    ui.horizontal(|ui| {
                        ui.monospace(format!(
                            "Dims: [{:.2}, {:.2}, {:.2}]",
                            dims.x, dims.y, dims.z
                        ));
                    });
                    if state.interaction_mode == InteractionMode::Edit {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Selected: {} v | {} e | {} f",
                                    state.selected_vertices.len(),
                                    state.selected_edges.len(),
                                    state.selected_faces.len()
                                ))
                                .color(tokens.accent),
                            );
                        });
                    }
                } else {
                    ui.label(
                        egui::RichText::new("Total Scene Mesh Stats").color(tokens.text_primary),
                    );
                    ui.monospace(format!(
                        "Verts: {} | Edges: {} | Faces: {}",
                        total_verts, total_edges, total_faces
                    ));
                }
            });
    }

    if state.isolated_hidden_nodes.is_some() {
        let vp = state.egui_ctx.available_rect();
        egui::Area::new(egui::Id::new("local_view_badge_area"))
            .fixed_pos(egui::pos2(vp.min.x + 14.0, vp.min.y + 42.0))
            .show(&state.egui_ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgba_premultiplied(35, 95, 165, 220))
                    .rounding(6.0)
                    .inner_margin(egui::Margin::symmetric(8.0, 3.0))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("LOCAL VIEW  (/ to exit)")
                                .size(11.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                    });
            });
    }

    draw_3d_cursor_overlay(state);
    render_navigation_gizmo(state);
}

fn draw_3d_cursor_overlay(state: &AppState) {
    let w = state.surface_config.width as f32;
    let h = state.surface_config.height as f32;
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let clip = state.camera.view_projection_matrix() * state.cursor_3d.extend(1.0);
    if clip.w <= 0.0001 {
        return;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.x < -1.05 || ndc.x > 1.05 || ndc.y < -1.05 || ndc.y > 1.05 {
        return;
    }
    let sx = (ndc.x * 0.5 + 0.5) * w;
    let sy = (0.5 - ndc.y * 0.5) * h;
    let center = egui::pos2(sx, sy);

    let painter = state
        .egui_ctx
        .layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("cursor_3d_layer")));
    let r = 9.0_f32;
    painter.circle_stroke(center, r, egui::Stroke::new(2.0_f32, egui::Color32::WHITE));
    painter.circle_stroke(
        center,
        r - 1.5,
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(235, 65, 65)),
    );
    let arm = 14.0_f32;
    let cross_stroke = egui::Stroke::new(1.3_f32, egui::Color32::from_rgb(235, 235, 240));
    painter.line_segment([center - egui::vec2(arm, 0.0), center + egui::vec2(arm, 0.0)], cross_stroke);
    painter.line_segment([center - egui::vec2(0.0, arm), center + egui::vec2(0.0, arm)], cross_stroke);
}

/// Shared 3D Viewport Navigation Orbit Gizmo + Persp/Ortho & Frame controls
/// used by both Plumb Modeler and Plumb Sculptor.
pub fn render_navigation_gizmo(state: &mut AppState) {
    let vp = state.egui_ctx.available_rect();
    let top_y_offset = vp.min.y + 12.0;
    let compass_x = (vp.max.x - 88.0).max(vp.min.x + 8.0);
    let mut compass_changed = false;
    let mut trigger_frame = false;

    egui::Area::new(egui::Id::new("viewport_compass_area"))
        .fixed_pos(egui::pos2(compass_x, top_y_offset))
        .show(&state.egui_ctx, |ui| {
            ui.vertical_centered(|ui| {
                if draw_viewport_orientation_compass(&mut state.camera, ui) {
                    compass_changed = true;
                }
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let is_ortho =
                        state.camera.projection == render_viewport::CameraProjection::Orthographic;
                    let proj_lbl = if is_ortho { "Ortho" } else { "Persp" };
                    if ui
                        .small_button(proj_lbl)
                        .on_hover_text("Toggle Perspective / Orthographic")
                        .clicked()
                    {
                        state.camera.projection = if is_ortho {
                            render_viewport::CameraProjection::Perspective
                        } else {
                            render_viewport::CameraProjection::Orthographic
                        };
                        compass_changed = true;
                    }
                    if ui
                        .small_button("Fit")
                        .on_hover_text("Frame Sculpture (F)")
                        .clicked()
                    {
                        trigger_frame = true;
                    }
                });
            });
        });

    if trigger_frame {
        state.frame_selected();
    } else if compass_changed {
        state.window.request_redraw();
    }
}
