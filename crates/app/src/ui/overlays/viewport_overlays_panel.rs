use crate::state::AppState;
use render_viewport::{NormalsDisplayMode, OverlaySettings};

pub fn draw_viewport_overlays_panel(ui: &mut egui::Ui, state: &mut AppState) {
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let ov = &mut state.overlay_settings;

    ui.label(egui::RichText::new("Viewport Overlays").strong().color(tokens.text_primary));
    ui.add_space(4.0);

    // ── Geometry overlays ──────────────────────────────────────────────────
    ui.collapsing("Geometry", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut ov.show_wireframe, "Wireframe");
            if ov.show_wireframe {
                ui.add(egui::Slider::new(&mut ov.wireframe_opacity, 0.0..=1.0).text("Opacity"));
            }
        });
        ui.checkbox(&mut ov.show_face_orientation, "Face Orientation");
        ui.checkbox(&mut ov.show_edge_creases, "Edge Creases");
        ui.checkbox(&mut ov.show_edge_sharps, "Sharp Edges");
        ui.checkbox(&mut ov.show_seams, "UV Seams");
        ui.checkbox(&mut ov.show_edge_bevel_weight, "Bevel Weights");
    });

    // ── Normals ────────────────────────────────────────────────────────────
    ui.collapsing("Normals", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut ov.show_normals, "Show Normals");
            if ov.show_normals {
                egui::ComboBox::from_id_salt("normals_mode")
                    .selected_text(match ov.normals_mode {
                        NormalsDisplayMode::Vertex => "Vertex",
                        NormalsDisplayMode::Face => "Face",
                        NormalsDisplayMode::Both => "Both",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ov.normals_mode, NormalsDisplayMode::Vertex, "Vertex");
                        ui.selectable_value(&mut ov.normals_mode, NormalsDisplayMode::Face, "Face");
                        ui.selectable_value(&mut ov.normals_mode, NormalsDisplayMode::Both, "Both");
                    });
            }
        });
        if ov.show_normals {
            ui.add(egui::DragValue::new(&mut ov.normals_length).speed(0.001).range(0.001..=1.0_f32).prefix("Length: "));
        }
    });

    // ── Edge analysis ──────────────────────────────────────────────────────
    ui.collapsing("Edge Analysis", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut ov.show_edge_angles, "Edge Angles");
            if ov.show_edge_angles {
                ui.add(egui::DragValue::new(&mut ov.edge_angle_threshold_deg)
                    .speed(1.0)
                    .range(0.0..=180.0_f32)
                    .suffix("°")
                    .prefix("Min: "));
            }
        });
        ui.checkbox(&mut ov.show_curvature, "Curvature Map");
        ui.checkbox(&mut ov.show_stretch_map, "UV Stretch Map");
        ui.checkbox(&mut ov.show_vertex_ao, "Vertex AO");
    });

    // ── Measurements ──────────────────────────────────────────────────────
    ui.collapsing("Measurements", |ui| {
        ui.checkbox(&mut ov.show_edge_lengths, "Edge Lengths");
        ui.checkbox(&mut ov.show_face_areas, "Face Areas");
        ui.checkbox(&mut ov.show_angle, "Angle");
    });

    // ── Rig overlays ──────────────────────────────────────────────────────
    ui.collapsing("Rigging", |ui| {
        ui.checkbox(&mut ov.show_bone_names, "Bone Names");
        ui.checkbox(&mut ov.show_bone_axes, "Bone Axes");
        ui.checkbox(&mut ov.show_bone_envelopes, "Bone Envelopes");
    });

    // ── Scene / Camera ─────────────────────────────────────────────────────
    ui.collapsing("Scene", |ui| {
        ui.checkbox(&mut ov.show_grid, "Grid");
        if ov.show_grid {
            ui.add(egui::DragValue::new(&mut ov.grid_subdivisions).speed(1).range(1..=100u32).prefix("Subdivisions: "));
            ui.add(egui::DragValue::new(&mut ov.grid_scale).speed(0.1).range(0.01..=1000.0_f32).prefix("Scale: "));
        }
        ui.checkbox(&mut ov.show_axes, "World Axes");
        ui.checkbox(&mut ov.show_origin, "Origin");
        ui.checkbox(&mut ov.show_object_origins, "Object Origins");
        ui.checkbox(&mut ov.show_camera_passepartout, "Camera Frame");
        if ov.show_camera_passepartout {
            ui.add(egui::Slider::new(&mut ov.camera_passepartout_alpha, 0.0..=1.0).text("Darkness"));
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut ov.show_background_images, "Background Images");
            if ov.show_background_images {
                ui.add(egui::Slider::new(&mut ov.background_image_opacity, 0.0..=1.0).text("Opacity"));
            }
        });
    });

    ui.add_space(4.0);
    if ui.button("Reset Defaults").clicked() {
        *ov = OverlaySettings::default();
    }
}
