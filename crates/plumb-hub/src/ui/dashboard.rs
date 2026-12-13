//! Top-level Hub dashboard layout, header bar, and state types.

use std::path::PathBuf;

use crate::launcher::COMING_SOON_APPS;
use crate::projects::ProjectEntry;

use super::cards::{draw_coming_soon_grid, draw_primary_apps};
use super::palette::*;
use super::projects::{draw_new_project_bar, draw_projects_panel};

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
            status_message: "Ready — pick a studio app or open a shared .plmb project.".to_string(),
        }
    }
}

/// Renders the full Plumb Studio Hub dashboard and returns any triggered action.
pub fn draw_hub_ui(ctx: &egui::Context, ui_state: &mut HubUiState) -> Option<HubUiAction> {
    let mut action: Option<HubUiAction> = None;

    egui::TopBottomPanel::bottom("hub_status_bar")
        .exact_height(28.0)
        .frame(
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(11, 13, 18))
                .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(egui::Margin::symmetric(20.0, 5.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&ui_state.status_message).size(11.0).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(concat!("Platform v", env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                });
            });
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(BG_CANVAS)
                .inner_margin(egui::Margin::symmetric(24.0, 20.0)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    draw_header(ui, &mut action);
                    ui.add_space(16.0);

                    draw_section_label(ui, "Studio Applications", "4 Installed Core Apps");
                    ui.add_space(8.0);
                    draw_primary_apps(ui, ui_state, &mut action);
                    ui.add_space(18.0);

                    draw_new_project_bar(ui, ui_state, &mut action);
                    ui.add_space(12.0);

                    draw_projects_panel(ui, ui_state, &mut action);
                    ui.add_space(20.0);

                    let count_label = format!("{} Specialized Apps", COMING_SOON_APPS.len());
                    draw_section_label(ui, "Suite Roadmap — Coming Soon", &count_label);
                    ui.add_space(8.0);
                    draw_coming_soon_grid(ui, ui_state);
                    ui.add_space(12.0);
                });
        });

    action
}


fn draw_header(ui: &mut egui::Ui, action: &mut Option<HubUiAction>) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(18.0, 14.0))
        .show(ui, |ui| {
            let narrow = ui.available_width() < 640.0;
            let draw_title = |ui: &mut egui::Ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("PLUMB STUDIO HUB")
                                .size(20.0)
                                .strong()
                                .color(BRAND_GOLD),
                        );
                        draw_pill(
                            ui,
                            concat!("v", env!("CARGO_PKG_VERSION")),
                            BRAND_GOLD,
                            egui::Color32::from_rgb(48, 40, 26),
                        );
                    });
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("The No Hands Company  •  Unified 3D Studio Launcher")
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                });
            };
            let draw_actions = |ui: &mut egui::Ui, action: &mut Option<HubUiAction>| {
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
                if ui.add(egui::Button::new("Browse .plmb…")).clicked() {
                    *action = Some(HubUiAction::Browse);
                }
            };

            if narrow {
                draw_title(ui);
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| draw_actions(ui, action));
            } else {
                ui.horizontal(|ui| {
                    draw_title(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        draw_actions(ui, action);
                    });
                });
            }
        });
}

