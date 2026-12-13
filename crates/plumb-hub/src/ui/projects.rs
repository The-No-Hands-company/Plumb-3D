//! New project bar and recent/shared `.plmb` project list panel.

use crate::projects::ProjectEntry;

use super::dashboard::{HubUiAction, HubUiState};
use super::palette::*;

pub(super) fn draw_new_project_bar(
    ui: &mut egui::Ui,
    ui_state: &mut HubUiState,
    action: &mut Option<HubUiAction>,
) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("New Project:")
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut ui_state.new_project_name)
                        .desired_width(180.0)
                        .hint_text("Scene name"),
                );

                let target_label = match ui_state.new_project_target {
                    "plumb-sculptor" => "Sculptor",
                    "plumb-cad" => "CAD",
                    "plumb-painter" => "Painter",
                    _ => "Modeler",
                };
                egui::ComboBox::from_id_salt("hub_new_project_target")
                    .selected_text(target_label)
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut ui_state.new_project_target,
                            "plumb-modeler",
                            "Modeler",
                        );
                        ui.selectable_value(
                            &mut ui_state.new_project_target,
                            "plumb-sculptor",
                            "Sculptor",
                        );
                        ui.selectable_value(&mut ui_state.new_project_target, "plumb-cad", "CAD");
                        ui.selectable_value(
                            &mut ui_state.new_project_target,
                            "plumb-painter",
                            "Painter",
                        );
                    });

                let create_btn = egui::Button::new(
                    egui::RichText::new(format!("+ Create .plmb & Open in {target_label}"))
                        .strong(),
                );
                if ui.add(create_btn).clicked() {
                    *action = Some(HubUiAction::CreateAndOpen(ui_state.new_project_target));
                }
            });
        });
}

pub(super) fn draw_projects_panel(
    ui: &mut egui::Ui,
    ui_state: &mut HubUiState,
    action: &mut Option<HubUiAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Recent & Shared .plmb Projects")
                .strong()
                .size(14.5)
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ui_state.search_query)
                    .hint_text("Filter projects…")
                    .desired_width(190.0),
            );
        });
    });
    ui.add_space(6.0);

    let query = ui_state.search_query.trim().to_lowercase();
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(155.0)
                .show(ui, |ui| {
                    let filtered: Vec<ProjectEntry> = ui_state
                        .projects
                        .iter()
                        .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
                        .cloned()
                        .collect();

                    if filtered.is_empty() {
                        ui.label(
                            egui::RichText::new(
                                "No matching .plmb files found. Create one above or click Browse .plmb…",
                            )
                            .color(TEXT_MUTED),
                        );
                        return;
                    }

                    for entry in &filtered {
                        draw_project_row(ui, entry, ui_state, action);
                    }
                });
        });
}

fn draw_project_row(
    ui: &mut egui::Ui,
    entry: &ProjectEntry,
    ui_state: &mut HubUiState,
    action: &mut Option<HubUiAction>,
) {
    let selected = ui_state.selected_project.as_ref() == Some(&entry.path);
    let is_renaming = ui_state.renaming_path.as_ref() == Some(&entry.path);
    let row_w = ui.available_width();
    let narrow = row_w < 700.0;

    let draw_identity = |ui: &mut egui::Ui, ui_state: &mut HubUiState, action: &mut Option<HubUiAction>| {
        if is_renaming {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut ui_state.rename_draft).desired_width(150.0),
            );
            if ui.small_button("Save").clicked()
                || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                *action = Some(HubUiAction::RenameProject(
                    entry.path.clone(),
                    ui_state.rename_draft.clone(),
                ));
                ui_state.renaming_path = None;
            }
            if ui.small_button("Cancel").clicked() {
                ui_state.renaming_path = None;
            }
        } else {
            let short = truncate_label(&entry.name, 28);
            if ui
                .selectable_label(selected, short)
                .on_hover_text(entry.path.to_string_lossy())
                .clicked()
            {
                ui_state.selected_project = Some(entry.path.clone());
            }
            ui.label(
                egui::RichText::new(format!("{}  •  {}", entry.size_label, entry.age_label))
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        }
    };

    let draw_buttons = |ui: &mut egui::Ui, ui_state: &mut HubUiState, action: &mut Option<HubUiAction>| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui.small_button("Model").clicked() {
            *action = Some(HubUiAction::Launch("plumb-modeler", Some(entry.path.clone())));
        }
        if ui.small_button("Sculpt").clicked() {
            *action = Some(HubUiAction::Launch("plumb-sculptor", Some(entry.path.clone())));
        }
        if ui.small_button("CAD").clicked() {
            *action = Some(HubUiAction::Launch("plumb-cad", Some(entry.path.clone())));
        }
        if ui.small_button("Paint").clicked() {
            *action = Some(HubUiAction::Launch("plumb-painter", Some(entry.path.clone())));
        }
        if ui
            .small_button("Folder")
            .on_hover_text("Open containing folder")
            .clicked()
        {
            *action = Some(HubUiAction::OpenFolder(entry.path.clone()));
        }
        if ui
            .small_button("Ren")
            .on_hover_text("Rename .plmb file")
            .clicked()
        {
            ui_state.renaming_path = Some(entry.path.clone());
            ui_state.rename_draft = entry
                .path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("MyScene")
                .to_string();
        }
        if ui
            .small_button("Del")
            .on_hover_text("Delete .plmb file")
            .clicked()
        {
            *action = Some(HubUiAction::DeleteProject(entry.path.clone()));
        }
    };

    if narrow {
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| draw_identity(ui, ui_state, action));
            ui.horizontal_wrapped(|ui| draw_buttons(ui, ui_state, action));
        });
        ui.add_space(4.0);
    } else {
        ui.horizontal(|ui| {
            draw_identity(ui, ui_state, action);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui.small_button("Del").on_hover_text("Delete .plmb file").clicked() {
                    *action = Some(HubUiAction::DeleteProject(entry.path.clone()));
                }
                if ui.small_button("Ren").on_hover_text("Rename .plmb file").clicked() {
                    ui_state.renaming_path = Some(entry.path.clone());
                    ui_state.rename_draft = entry
                        .path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("MyScene")
                        .to_string();
                }
                if ui.small_button("Folder").on_hover_text("Open containing folder").clicked() {
                    *action = Some(HubUiAction::OpenFolder(entry.path.clone()));
                }
                if ui.small_button("Paint").clicked() {
                    *action = Some(HubUiAction::Launch("plumb-painter", Some(entry.path.clone())));
                }
                if ui.small_button("CAD").clicked() {
                    *action = Some(HubUiAction::Launch("plumb-cad", Some(entry.path.clone())));
                }
                if ui.small_button("Sculpt").clicked() {
                    *action = Some(HubUiAction::Launch("plumb-sculptor", Some(entry.path.clone())));
                }
                if ui.small_button("Model").clicked() {
                    *action = Some(HubUiAction::Launch("plumb-modeler", Some(entry.path.clone())));
                }
            });
        });
    }
}

