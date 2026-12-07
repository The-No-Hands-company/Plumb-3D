use crate::render::reference_planes::add_reference_image_from_path;
use crate::state::AppState;
use crate::types::{ReferenceImagePreset, TransformPivotMode};

/// Draws the 3D Cursor, Transform Pivot Mode, and Viewport Reference Image Planes controls.
pub fn draw_reference_images_section(state: &mut AppState, ui: &mut egui::Ui) {
    ui.separator();
    ui.collapsing("3D Cursor & Pivot", |ui| {
        ui.horizontal(|ui| {
            ui.label("Pivot:");
            for mode in [
                TransformPivotMode::Median,
                TransformPivotMode::ActiveElement,
                TransformPivotMode::IndividualOrigins,
                TransformPivotMode::Cursor3D,
            ] {
                if ui
                    .selectable_label(state.transform_pivot_mode == mode, mode.label())
                    .clicked()
                {
                    state.transform_pivot_mode = mode;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Cursor:");
            ui.add(
                egui::DragValue::new(&mut state.cursor_3d.x)
                    .speed(0.05)
                    .prefix("X:"),
            );
            ui.add(
                egui::DragValue::new(&mut state.cursor_3d.y)
                    .speed(0.05)
                    .prefix("Y:"),
            );
            ui.add(
                egui::DragValue::new(&mut state.cursor_3d.z)
                    .speed(0.05)
                    .prefix("Z:"),
            );
        });
        ui.horizontal(|ui| {
            if ui.small_button("Reset (0,0,0)").clicked() {
                state.cursor_3d = core_math::Vec3::ZERO;
            }
            if ui.small_button("Cursor to Selected").clicked() {
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        state.cursor_3d = node.local_transform.translation;
                    }
                }
            }
            if ui.small_button("Selected to Cursor").clicked() {
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                        node.local_transform.translation = state.cursor_3d;
                        state.scene.mark_dirty(sel_id);
                    }
                }
            }
        });
        ui.label(
            egui::RichText::new("Tip: Shift+Right-Click in viewport places 3D Cursor.")
                .small()
                .weak(),
        );
    });

    ui.collapsing("Viewport Reference Images", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (lbl, preset) in [
                ("+ Front", ReferenceImagePreset::Front),
                ("+ Side (R)", ReferenceImagePreset::Right),
                ("+ Top", ReferenceImagePreset::Top),
            ] {
                if ui.small_button(lbl).clicked() {
                    open_reference_dialog(state, preset);
                }
            }
        });

        if state.reference_images.is_empty() {
            ui.label(
                egui::RichText::new("No reference planes loaded. Excluded from F12 renders & selection.")
                    .small()
                    .weak(),
            );
            return;
        }

        let mut remove_idx = None;
        for (idx, img) in state.reference_images.iter_mut().enumerate() {
            ui.push_id(img.id, |ui| {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut img.visible, "");
                        ui.strong(&img.name);
                        if ui.small_button("X").on_hover_text("Remove Reference").clicked() {
                            remove_idx = Some(idx);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Preset:");
                        egui::ComboBox::from_id_salt(("ref_preset", img.id))
                            .selected_text(img.preset.label())
                            .show_ui(ui, |ui| {
                                for p in [
                                    ReferenceImagePreset::Front,
                                    ReferenceImagePreset::Back,
                                    ReferenceImagePreset::Right,
                                    ReferenceImagePreset::Left,
                                    ReferenceImagePreset::Top,
                                    ReferenceImagePreset::Bottom,
                                    ReferenceImagePreset::Custom,
                                ] {
                                    if ui.selectable_label(img.preset == p, p.label()).clicked() {
                                        img.preset = p;
                                        if p != ReferenceImagePreset::Custom {
                                            img.rotation_deg = p.default_rotation_deg();
                                        }
                                    }
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Slider::new(&mut img.opacity, 0.05..=1.0)
                                .text("Opacity")
                                .fixed_decimals(2),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Size (m):");
                        ui.add(
                            egui::DragValue::new(&mut img.size[0])
                                .speed(0.05)
                                .range(0.05..=50.0)
                                .prefix("W:"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut img.size[1])
                                .speed(0.05)
                                .range(0.05..=50.0)
                                .prefix("H:"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Pos:");
                        ui.add(egui::DragValue::new(&mut img.position[0]).speed(0.05).prefix("X:"));
                        ui.add(egui::DragValue::new(&mut img.position[1]).speed(0.05).prefix("Y:"));
                        ui.add(egui::DragValue::new(&mut img.position[2]).speed(0.05).prefix("Z:"));
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut img.ortho_only, "Ortho Only");
                        ui.checkbox(&mut img.show_in_front, "In Front");
                    });
                });
            });
        }
        if let Some(idx) = remove_idx {
            state.reference_images.remove(idx);
        }
    });
}

/// Opens a native file dialog to pick an image and spawn a Viewport Reference Image Plane.
pub fn open_reference_dialog(state: &mut AppState, preset: ReferenceImagePreset) {
    let file = rfd::FileDialog::new()
        .add_filter("Images (*.png, *.jpg, *.jpeg, *.webp)", &["png", "jpg", "jpeg", "webp"])
        .pick_file();
    if let Some(path) = file {
        let path_str = path.to_string_lossy().to_string();
        match add_reference_image_from_path(state, path_str, preset) {
            Ok(_) => state.set_status_message(format!("Added {} reference image", preset.label())),
            Err(e) => state.set_status_message(e),
        }
    }
}
