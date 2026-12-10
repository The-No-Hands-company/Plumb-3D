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
        ui.checkbox(&mut state.select_through, "Select Through (X-Ray Selection)")
            .on_hover_text("Allow Box, Lasso, Circle, and click selection through backfaces");
        ui.checkbox(&mut state.quad_view, "Quad View (Ctrl+Alt+Q)")
            .on_hover_text("Split viewport into simultaneous Top / Front / Right / Perspective panes");
        ui.checkbox(&mut state.show_motion_paths, "Motion Paths")
            .on_hover_text("Display 3D animation trajectory & keyframe ticks for selected object");
        ui.horizontal(|ui| {
            if ui.small_button("+ Custom Orientation").on_hover_text("Create transform orientation from current selection normal").clicked() {
                let rot = state.get_gizmo_orientation();
                let idx = state.custom_orientations.len() + 1;
                state.custom_orientations.push(crate::types::CustomOrientation {
                    name: format!("Custom {idx}"),
                    rotation: rot,
                });
                state.active_custom_orientation = Some(idx - 1);
                state.set_status_message(format!("Created Custom Orientation {idx}"));
            }
            if state.active_custom_orientation.is_some() && ui.small_button("Clear").clicked() {
                state.active_custom_orientation = None;
            }
        });
        if !state.custom_orientations.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (i, custom) in state.custom_orientations.iter().enumerate() {
                    if ui
                        .selectable_label(state.active_custom_orientation == Some(i), &custom.name)
                        .clicked()
                    {
                        state.active_custom_orientation = Some(i);
                    }
                }
            });
        }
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

    ui.collapsing("Camera Bookmarks & Turntable", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut state.live_turntable_active, "Live Turntable");
            if state.live_turntable_active {
                ui.add(
                    egui::DragValue::new(&mut state.live_turntable_speed)
                        .speed(0.05)
                        .range(-5.0..=5.0)
                        .prefix("Rad/s: "),
                );
            }
        });
        if ui.small_button("+ Save Current View").clicked() {
            let idx = state.camera_bookmarks.len() + 1;
            state.camera_bookmarks.push(crate::types::CameraBookmark {
                name: format!("View {}", idx),
                target: state.camera.target.to_array(),
                distance: state.camera.distance,
                yaw: state.camera.yaw,
                pitch: state.camera.pitch,
                fov_y: state.camera.fov_y,
                is_ortho: state.camera.projection == render_viewport::CameraProjection::Orthographic,
            });
            state.set_status_message(format!("Saved Camera Bookmark 'View {}'", idx));
        }

        let mut remove_bm = None;
        let mut jump_bm = None;
        for (i, bm) in state.camera_bookmarks.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.button(&bm.name).clicked() {
                    jump_bm = Some(i);
                }
                if ui.small_button("X").clicked() {
                    remove_bm = Some(i);
                }
            });
        }
        if let Some(i) = jump_bm {
            let bm = state.camera_bookmarks[i].clone();
            state.camera.projection = if bm.is_ortho {
                render_viewport::CameraProjection::Orthographic
            } else {
                render_viewport::CameraProjection::Perspective
            };
            state.set_status_message(format!("Gliding to '{}'", bm.name));
            state.camera_bookmark_target = Some(bm);
        }
        if let Some(i) = remove_bm {
            state.camera_bookmarks.remove(i);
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
