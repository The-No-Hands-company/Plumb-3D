//! Plumb Studio Hub egui UI rendering.

use std::path::{Path, PathBuf};

use crate::launcher::{primary_studio_apps, StudioAppSpec, COMING_SOON_APPS};
use crate::projects::ProjectEntry;

/// Actions emitted by the Hub UI during a frame.
pub enum HubUiAction {
    Refresh,
    Browse,
    CreateAndOpen(&'static str),
    OpenDocs,
    Launch(&'static str, Option<PathBuf>),
    OpenFolder(PathBuf),
    RenameProject(PathBuf, String),
    DeleteProject(PathBuf),
}

/// Mutable UI state owned by `HubState` for rendering the Hub dashboard.
pub struct HubUiState {
    pub projects: Vec<ProjectEntry>,
    pub selected_project: Option<PathBuf>,
    pub new_project_name: String,
    pub new_project_target: &'static str,
    pub search_query: String,
    pub renaming_path: Option<PathBuf>,
    pub rename_draft: String,
    pub installed_flags: [bool; 4],
    pub status_message: String,
}

impl HubUiState {
    #[must_use]
    pub fn new(projects: Vec<ProjectEntry>, installed_flags: [bool; 4]) -> Self {
        let selected_project = projects.first().map(|p| p.path.clone());
        Self {
            projects,
            selected_project,
            new_project_name: "MyScene".to_string(),
            new_project_target: "plumb-modeler",
            search_query: String::new(),
            renaming_path: None,
            rename_draft: String::new(),
            installed_flags,
            status_message: "Ready. Click any studio button or project below to launch.".to_string(),
        }
    }
}

/// Renders the full Plumb Studio Hub dashboard and returns any triggered action.
pub fn draw_hub_ui(ctx: &egui::Context, ui_state: &mut HubUiState) -> Option<HubUiAction> {
    let mut action: Option<HubUiAction> = None;

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(16, 18, 23))
                .inner_margin(egui::Margin::same(22.0)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    draw_header(ui, &mut action);
                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(14.0);

                    draw_primary_apps(ui, ui_state, &mut action);
                    ui.add_space(14.0);

                    draw_new_project_bar(ui, ui_state, &mut action);
                    ui.add_space(14.0);

                    draw_projects_panel(ui, ui_state, &mut action);
                    ui.add_space(14.0);

                    draw_coming_soon_grid(ui, ui_state);
                    ui.add_space(8.0);

                    ui.label(
                        egui::RichText::new(&ui_state.status_message)
                            .small()
                            .color(egui::Color32::from_rgb(160, 175, 195)),
                    );
                });
        });

    action
}

fn draw_header(ui: &mut egui::Ui, action: &mut Option<HubUiAction>) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(concat!("PLUMB STUDIO HUB  v", env!("CARGO_PKG_VERSION")))
                    .size(22.0)
                    .strong()
                    .color(egui::Color32::from_rgb(226, 179, 87)),
            );
            ui.label(
                egui::RichText::new(
                    "The No Hands Company  |  Choose an app or open a shared .plmb project",
                )
                .size(12.0)
                .color(egui::Color32::from_rgb(155, 165, 185)),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new("Docs Portal"))
                .on_hover_text("Open Plumb 3D Documentation in your browser")
                .clicked()
            {
                *action = Some(HubUiAction::OpenDocs);
            }
            if ui.add(egui::Button::new("Refresh")).clicked() {
                *action = Some(HubUiAction::Refresh);
            }
            if ui.add(egui::Button::new("Browse .plmb...")).clicked() {
                *action = Some(HubUiAction::Browse);
            }
        });
    });
}

fn draw_primary_apps(
    ui: &mut egui::Ui,
    ui_state: &HubUiState,
    action: &mut Option<HubUiAction>,
) {
    let apps = primary_studio_apps();
    ui.columns(apps.len(), |cols| {
        for (idx, spec) in apps.iter().enumerate() {
            let installed = ui_state.installed_flags.get(idx).copied().unwrap_or(false);
            if let Some(open_sel) = render_app_card(
                &mut cols[idx],
                spec,
                installed,
                ui_state.selected_project.as_deref(),
            ) {
                let proj = if open_sel {
                    ui_state.selected_project.clone()
                } else {
                    None
                };
                *action = Some(HubUiAction::Launch(spec.bin_name, proj));
            }
        }
    });
}

fn draw_new_project_bar(
    ui: &mut egui::Ui,
    ui_state: &mut HubUiState,
    action: &mut Option<HubUiAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("New Project:")
                .strong()
                .color(egui::Color32::WHITE),
        );
        ui.add(egui::TextEdit::singleline(&mut ui_state.new_project_name).desired_width(170.0));

        let target_label = match ui_state.new_project_target {
            "plumb-sculptor" => "Sculptor",
            "plumb-cad" => "CAD",
            "plumb-painter" => "Painter",
            _ => "Modeler",
        };
        egui::ComboBox::from_id_salt("hub_new_project_target")
            .selected_text(target_label)
            .width(90.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut ui_state.new_project_target, "plumb-modeler", "Modeler");
                ui.selectable_value(&mut ui_state.new_project_target, "plumb-sculptor", "Sculptor");
                ui.selectable_value(&mut ui_state.new_project_target, "plumb-cad", "CAD");
                ui.selectable_value(&mut ui_state.new_project_target, "plumb-painter", "Painter");
            });

        if ui.button(format!("+ Create .plmb & Open in {}", target_label)).clicked() {
            *action = Some(HubUiAction::CreateAndOpen(ui_state.new_project_target));
        }
    });
}

fn draw_projects_panel(
    ui: &mut egui::Ui,
    ui_state: &mut HubUiState,
    action: &mut Option<HubUiAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Recent & Shared .plmb Projects")
                .strong()
                .size(14.0)
                .color(egui::Color32::WHITE),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ui_state.search_query)
                    .hint_text("Filter projects...")
                    .desired_width(180.0),
            );
        });
    });
    ui.add_space(6.0);

    let query = ui_state.search_query.trim().to_lowercase();
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(22, 25, 32))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(45, 52, 66)))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(10.0))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(165.0).show(ui, |ui| {
                let filtered: Vec<ProjectEntry> = ui_state
                    .projects
                    .iter()
                    .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
                    .cloned()
                    .collect();

                if filtered.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "No matching .plmb files found. Create one above or click Browse .plmb...",
                        )
                        .color(egui::Color32::from_rgb(140, 150, 170)),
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

    ui.horizontal(|ui| {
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
            if ui
                .selectable_label(selected, &entry.name)
                .on_hover_text(entry.path.to_string_lossy())
                .clicked()
            {
                ui_state.selected_project = Some(entry.path.clone());
            }
            ui.label(
                egui::RichText::new(format!("{} | {}", entry.size_label, entry.age_label))
                    .size(10.5)
                    .color(egui::Color32::from_rgb(130, 140, 160)),
            );
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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

fn draw_coming_soon_grid(ui: &mut egui::Ui, ui_state: &mut HubUiState) {
    ui.label(
        egui::RichText::new("Plumb Studio Suite — Coming Soon (15 Specialized Apps)")
            .strong()
            .size(14.0)
            .color(egui::Color32::from_rgb(226, 179, 87)),
    );
    ui.add_space(6.0);

    for row in COMING_SOON_APPS.chunks(4) {
        ui.columns(4, |cols| {
            for (idx, &(title, desc, (r, g, b))) in row.iter().enumerate() {
                if render_coming_soon_card(
                    &mut cols[idx],
                    title,
                    desc,
                    egui::Color32::from_rgb(r, g, b),
                ) {
                    ui_state.status_message = format!(
                        "{} is in active development (stubbed in workspace) — Coming Soon!",
                        title
                    );
                }
            }
        });
        ui.add_space(6.0);
    }
}

fn render_app_card(
    ui: &mut egui::Ui,
    spec: &StudioAppSpec,
    installed: bool,
    selected_project: Option<&Path>,
) -> Option<bool> {
    let mut action: Option<bool> = None;
    let accent = egui::Color32::from_rgb(spec.accent_rgb.0, spec.accent_rgb.1, spec.accent_rgb.2);

    egui::Frame::none()
        .fill(egui::Color32::from_rgb(24, 28, 36))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(50, 58, 74)))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_height(155.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(spec.title).size(16.0).strong().color(accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (badge_text, badge_color) = if installed {
                        ("INSTALLED", egui::Color32::from_rgb(100, 215, 145))
                    } else {
                        ("MISSING", egui::Color32::from_rgb(235, 115, 105))
                    };
                    ui.label(egui::RichText::new(badge_text).size(9.5).strong().color(badge_color));
                    ui.label(
                        egui::RichText::new(format!("v{}", spec.version))
                            .size(11.0)
                            .color(egui::Color32::from_rgb(145, 155, 175)),
                    );
                });
            });
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(spec.description)
                    .size(12.0)
                    .color(egui::Color32::from_rgb(190, 200, 218)),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(
                        egui::RichText::new("Launch App").strong().color(accent),
                    ))
                    .clicked()
                {
                    action = Some(false);
                }
                if let Some(proj) = selected_project {
                    let name = proj
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Selected");
                    if ui.button(format!("Open {}", name)).clicked() {
                        action = Some(true);
                    }
                }
            });
        });
    action
}

fn render_coming_soon_card(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    accent: egui::Color32,
) -> bool {
    let mut clicked = false;
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(20, 23, 30))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 48, 62)))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_min_height(92.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(13.5).strong().color(accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(
                            egui::RichText::new("COMING SOON")
                                .size(9.5)
                                .color(egui::Color32::from_rgb(200, 210, 225)),
                        )
                        .clicked()
                    {
                        clicked = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(desc)
                    .size(11.0)
                    .color(egui::Color32::from_rgb(155, 165, 185)),
            );
        });
    clicked
}
