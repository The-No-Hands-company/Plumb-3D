use graph_engine::NodeData;
use render_viewport::{CameraProjection, GizmoMode};

use crate::state::AppState;
use crate::types::*;

/// Draws the bottom status bar with FPS, active mode, gizmo, selection stats,
/// autosave indicator, transient toasts, and right-aligned Modeler shortcut hints.
pub fn draw_status_bar(state: &mut AppState) {
    let modeler_hint = crate::ui::viewport_hints::modeler_status_hint(state);
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    egui::TopBottomPanel::bottom("bottom_status_bar").show(&state.egui_ctx, |ui| {
        ui.horizontal(|ui| {
            // Right-aligned hint first so it never gets pushed off-screen or collides with stats.
            if matches!(state.app_profile, AppProfile::Modeler | AppProfile::Cad) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(modeler_hint)
                                .size(11.0)
                                .color(tokens.text_muted),
                        )
                        .truncate(),
                    );
                });
            }

            egui::ScrollArea::horizontal()
                .id_salt("status_bar_left_scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("FPS: {:.0}", state.fps));
                        ui.separator();

                        let mode_label = match state.interaction_mode {
                            InteractionMode::Object => egui::RichText::new("OBJECT MODE")
                                .strong()
                                .color(egui::Color32::from_rgb(100, 200, 255)),
                            InteractionMode::Edit => egui::RichText::new(format!(
                                "EDIT MODE: {:?}",
                                state.sub_element_level
                            ))
                            .strong()
                            .color(egui::Color32::from_rgb(255, 150, 70)),
                            InteractionMode::WeightPaint => {
                                let group = state.active_vertex_group.as_deref().unwrap_or("None");
                                let tool_str = match state.weight_paint_tool {
                                    WeightPaintTool::Brush => {
                                        format!("Brush W: {:.2}", state.weight_brush_target)
                                    }
                                    WeightPaintTool::LinearGradient => format!(
                                        "Gradient: {:.2} -> {:.2}",
                                        state.weight_gradient_start_w, state.weight_gradient_end_w
                                    ),
                                    WeightPaintTool::NormalizeBrush => {
                                        "Normalize Bone Weights".to_string()
                                    }
                                };
                                egui::RichText::new(format!(
                                    "WEIGHT PAINT: {} ({})",
                                    group, tool_str
                                ))
                                .strong()
                                .color(egui::Color32::from_rgb(255, 120, 40))
                            }
                            InteractionMode::VertexPaint => egui::RichText::new(format!(
                                "VERTEX PAINT: Color [{:.2}, {:.2}, {:.2}]",
                                state.vertex_paint_color[0],
                                state.vertex_paint_color[1],
                                state.vertex_paint_color[2]
                            ))
                            .strong()
                            .color(egui::Color32::from_rgb(255, 120, 180)),
                            InteractionMode::TexturePaint => egui::RichText::new(format!(
                                "TEXTURE PAINT: {:?} ({:?})",
                                state.texture_paint_brush.channel,
                                state.texture_paint_brush.blend_mode
                            ))
                            .strong()
                            .color(egui::Color32::from_rgb(255, 180, 50)),
                            InteractionMode::Pose => egui::RichText::new("POSE MODE (RIGGING)")
                                .strong()
                                .color(egui::Color32::from_rgb(80, 240, 200)),
                            InteractionMode::CurveEdit => egui::RichText::new("CURVE EDIT MODE")
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 255)),
                            InteractionMode::Sketch => egui::RichText::new("2D CAD SKETCH MODE")
                                .strong()
                                .color(egui::Color32::from_rgb(0, 240, 255)),
                            _ => egui::RichText::new("").color(tokens.text_primary),
                        };
                        ui.label(mode_label);
                        ui.separator();

                        let gizmo_label = match state.gizmo.mode {
                            GizmoMode::Translate => "Translate (W)",
                            GizmoMode::Rotate => "Rotate (E)",
                            GizmoMode::Scale => "Scale (R)",
                        };
                        ui.label(format!("Gizmo: {}", gizmo_label));
                        ui.separator();

                        let orient_label = match state.transform_orientation {
                            TransformOrientation::Global => "Global",
                            TransformOrientation::Local => "Local",
                            TransformOrientation::Normal => "Normal",
                            TransformOrientation::View => "View",
                        };
                        if ui.button(format!("Space (,): {}", orient_label)).clicked() {
                            state.transform_orientation = match state.transform_orientation {
                                TransformOrientation::Global => TransformOrientation::Local,
                                TransformOrientation::Local => TransformOrientation::Normal,
                                TransformOrientation::Normal => TransformOrientation::View,
                                TransformOrientation::View => TransformOrientation::Global,
                            };
                        }
                        ui.separator();

                        let cam_label = match state.camera.projection {
                            CameraProjection::Perspective => "Persp",
                            CameraProjection::Orthographic => "Ortho",
                        };
                        ui.label(format!("Cam: {}", cam_label));
                        ui.separator();

                        if let Some(sel_id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get(sel_id) {
                                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                    ui.label(format!("V: {}", base_mesh.vertex_count()));
                                    ui.separator();
                                    ui.label(format!("E: {}", base_mesh.edge_count()));
                                    ui.separator();
                                    ui.label(format!("F: {}", base_mesh.face_count()));
                                    ui.separator();
                                    ui.label(format!(
                                        "Euler Chi: {}",
                                        base_mesh.euler_characteristic()
                                    ));
                                    ui.separator();
                                    match state.sub_element_level {
                                        SubElementLevel::Vertex => {
                                            ui.label(format!(
                                                "Selected Vertices: {}",
                                                state.selected_vertices.len()
                                            ));
                                        }
                                        SubElementLevel::Edge => {
                                            ui.label(format!(
                                                "Selected Edges: {}",
                                                state.selected_edges.len()
                                            ));
                                        }
                                        SubElementLevel::Face => {
                                            ui.label(format!(
                                                "Selected Faces: {}",
                                                state.selected_faces.len()
                                            ));
                                        }
                                    }
                                }
                            }
                        } else {
                            ui.label("No selection (Click in viewport to select)");
                        }

                        if let Some(ref display) = state.autosave.last_autosave_display {
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!("Auto: {}", display))
                                    .size(11.0)
                                    .color(tokens.text_muted),
                            );
                        }

                        if let Some((ref msg, time)) = state.status_toast {
                            if time.elapsed().as_secs() < 5 {
                                ui.separator();
                                ui.label(egui::RichText::new(msg).strong().color(tokens.accent));
                            }
                        }
                    });
                });
        });
    });
}
