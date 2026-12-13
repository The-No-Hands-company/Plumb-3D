//! Responsive studio app and Coming Soon roadmap cards.

use std::path::Path;

use crate::launcher::{primary_studio_apps, StudioAppSpec, COMING_SOON_APPS};

use super::dashboard::{HubUiAction, HubUiState};
use super::palette::*;

pub(super) fn draw_primary_apps(
    ui: &mut egui::Ui,
    ui_state: &HubUiState,
    action: &mut Option<HubUiAction>,
) {
    let apps = primary_studio_apps();
    let avail_w = ui.available_width().max(320.0);
    let gap = 12.0_f32;
    let col_count: usize = if avail_w >= 1360.0 { 4 } else { 2 };
    let card_w = ((avail_w - gap * (col_count - 1) as f32) / col_count as f32).max(240.0);

    for (row_idx, chunk) in apps.chunks(col_count).enumerate() {
        if row_idx > 0 {
            ui.add_space(gap);
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (offset, spec) in chunk.iter().enumerate() {
                let idx = row_idx * col_count + offset;
                let installed = ui_state.installed_flags.get(idx).copied().unwrap_or(false);
                if let Some(open_sel) = render_app_card(
                    ui,
                    card_w,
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
}

fn render_app_card(
    ui: &mut egui::Ui,
    card_w: f32,
    spec: &StudioAppSpec,
    installed: bool,
    selected_project: Option<&Path>,
) -> Option<bool> {
    let mut action: Option<bool> = None;
    let accent = egui::Color32::from_rgb(spec.accent_rgb.0, spec.accent_rgb.1, spec.accent_rgb.2);
    let pad = 14.0_f32;
    let inner_w = (card_w - pad * 2.0 - 2.0).max(160.0);

    let resp = egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(pad))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.set_min_height(118.0);

            // Top color accent strip
            let (bar_rect, _) =
                ui.allocate_exact_size(egui::vec2(inner_w, 3.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(bar_rect, egui::Rounding::same(1.5), accent);
            ui.add_space(10.0);

            // Title + status badge (strictly bounded inside inner_w)
            ui.allocate_ui(egui::vec2(inner_w, 22.0), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(spec.title)
                            .size(16.0)
                            .strong()
                            .color(accent),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if installed {
                            draw_pill(
                                ui,
                                "INSTALLED",
                                STATUS_OK,
                                egui::Color32::from_rgb(24, 52, 38),
                            );
                        } else {
                            draw_pill(
                                ui,
                                "MISSING",
                                STATUS_ERR,
                                egui::Color32::from_rgb(56, 26, 26),
                            );
                        }
                        ui.label(
                            egui::RichText::new(format!("v{}", spec.version))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                });
            });

            ui.add_space(6.0);

            // Wrapped left-aligned description
            ui.add(
                egui::Label::new(
                    egui::RichText::new(spec.description)
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                )
                .wrap(),
            );

            ui.add_space(12.0);

            // Action row (bounded width, truncated project button name)
            ui.allocate_ui(egui::vec2(inner_w, 28.0), |ui| {
                ui.horizontal(|ui| {
                    let launch_btn = egui::Button::new(
                        egui::RichText::new("Launch App").strong().color(BG_CANVAS),
                    )
                    .fill(accent)
                    .min_size(egui::vec2(96.0, 26.0));
                    if ui.add(launch_btn).clicked() {
                        action = Some(false);
                    }

                    if let Some(proj) = selected_project {
                        let raw_name = proj
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Selected");
                        let short = truncate_label(raw_name, 20);
                        let open_btn = egui::Button::new(format!("Open {short}"))
                            .min_size(egui::vec2(0.0, 26.0));
                        if ui
                            .add(open_btn)
                            .on_hover_text(format!("Open {}", proj.display()))
                            .clicked()
                        {
                            action = Some(true);
                        }
                    }
                });
            });
        });

    if resp.response.hovered() {
        ui.painter().rect_stroke(
            resp.response.rect,
            egui::Rounding::same(10.0),
            egui::Stroke::new(1.0_f32, accent.linear_multiply(0.65)),
        );
    }

    action
}


pub(super) fn draw_coming_soon_grid(ui: &mut egui::Ui, ui_state: &mut HubUiState) {
    let avail_w = ui.available_width().max(320.0);
    let gap = 10.0_f32;
    let col_count: usize = if avail_w >= 1240.0 {
        4
    } else if avail_w >= 760.0 {
        3
    } else {
        2
    };
    let card_w = ((avail_w - gap * (col_count - 1) as f32) / col_count as f32).max(180.0);

    for (row_idx, row) in COMING_SOON_APPS.chunks(col_count).enumerate() {
        if row_idx > 0 {
            ui.add_space(gap);
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &(title, desc, (r, g, b)) in row {
                if render_coming_soon_card(
                    ui,
                    card_w,
                    title,
                    desc,
                    egui::Color32::from_rgb(r, g, b),
                ) {
                    ui_state.status_message = format!(
                        "{title} is in active development (stubbed in workspace) — Coming Soon!"
                    );
                }
            }
        });
    }
}

fn render_coming_soon_card(
    ui: &mut egui::Ui,
    card_w: f32,
    title: &str,
    desc: &str,
    accent: egui::Color32,
) -> bool {
    let mut clicked = false;
    let pad = 11.0_f32;
    let inner_w = (card_w - pad * 2.0 - 2.0).max(120.0);

    let resp = egui::Frame::none()
        .fill(BG_CARD_MUTED)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(pad))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.set_min_height(68.0);

            ui.allocate_ui(egui::vec2(inner_w, 18.0), |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 3.5, accent);
                    ui.label(
                        egui::RichText::new(title)
                            .size(13.0)
                            .strong()
                            .color(accent),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        draw_pill(ui, "SOON", TEXT_MUTED, egui::Color32::from_rgb(28, 32, 42));
                    });
                });
            });
            ui.add_space(5.0);
            ui.add(
                egui::Label::new(egui::RichText::new(desc).size(11.0).color(TEXT_SECONDARY)).wrap(),
            );
        });

    if ui
        .interact(
            resp.response.rect,
            ui.id().with(title),
            egui::Sense::click(),
        )
        .clicked()
    {
        clicked = true;
    }
    clicked
}

