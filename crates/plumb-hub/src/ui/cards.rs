//! Responsive studio app and Coming Soon roadmap cards.

use std::path::Path;

use crate::launcher::{primary_studio_apps, StudioAppSpec, COMING_SOON_APPS};

use super::dashboard::{HubUiAction, HubUiState};
use super::palette::*;

/// Computes how many columns fit for the primary studio app cards at `avail_w`.
#[must_use]
fn primary_column_count(avail_w: f32) -> usize {
    if avail_w >= 1180.0 {
        4
    } else if avail_w >= 580.0 {
        2
    } else {
        1
    }
}

/// Computes how many columns fit for the Coming Soon roadmap cards at `avail_w`.
#[must_use]
fn roadmap_column_count(avail_w: f32) -> usize {
    if avail_w >= 1120.0 {
        4
    } else if avail_w >= 760.0 {
        3
    } else if avail_w >= 480.0 {
        2
    } else {
        1
    }
}

pub(super) fn draw_primary_apps(
    ui: &mut egui::Ui,
    ui_state: &HubUiState,
    action: &mut Option<HubUiAction>,
) {
    let apps = primary_studio_apps();
    let avail_w = ui.available_width().max(260.0);
    let gap = 12.0_f32;
    let col_count = primary_column_count(avail_w);
    let card_w = ((avail_w - gap * (col_count - 1) as f32) / col_count as f32).floor();
    let card_h = if col_count == 4 { 168.0 } else { 148.0 };

    for (row_idx, chunk) in apps.chunks(col_count).enumerate() {
        if row_idx > 0 {
            ui.add_space(gap);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (offset, spec) in chunk.iter().enumerate() {
                let idx = row_idx * col_count + offset;
                let installed = ui_state.installed_flags.get(idx).copied().unwrap_or(false);
                if let Some(open_sel) = render_app_card(
                    ui,
                    card_w,
                    card_h,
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
    card_h: f32,
    spec: &StudioAppSpec,
    installed: bool,
    selected_project: Option<&Path>,
) -> Option<bool> {
    let mut action: Option<bool> = None;
    let accent = egui::Color32::from_rgb(spec.accent_rgb.0, spec.accent_rgb.1, spec.accent_rgb.2);
    let pad = 14.0_f32;
    let inner_w = (card_w - pad * 2.0).max(120.0);

    let (card_rect, card_resp) =
        ui.allocate_exact_size(egui::vec2(card_w, card_h), egui::Sense::hover());
    let border = if card_resp.hovered() {
        egui::Stroke::new(1.2_f32, accent.linear_multiply(0.8))
    } else {
        egui::Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    let painter = ui.painter();
    painter.rect_filled(card_rect, egui::Rounding::same(10.0), BG_CARD);
    painter.rect_stroke(card_rect, egui::Rounding::same(10.0), border);

    // Top accent bar clipped cleanly inside card width
    let bar_rect = egui::Rect::from_min_size(
        egui::pos2(card_rect.left() + pad, card_rect.top() + pad),
        egui::vec2(inner_w, 3.0),
    );
    painter.rect_filled(bar_rect, egui::Rounding::same(1.5), accent);

    let content_rect = egui::Rect::from_min_max(
        egui::pos2(card_rect.left() + pad, card_rect.top() + pad + 11.0),
        egui::pos2(card_rect.right() - pad, card_rect.bottom() - pad),
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(content_rect));

    // Header row: title left, version + status pill right
    child.horizontal(|ui| {
        ui.label(
            egui::RichText::new(spec.title)
                .size(15.5)
                .strong()
                .color(accent),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if installed {
                draw_pill(ui, "INSTALLED", STATUS_OK, egui::Color32::from_rgb(24, 52, 38));
            } else {
                draw_pill(ui, "MISSING", STATUS_ERR, egui::Color32::from_rgb(56, 26, 26));
            }
            if inner_w >= 260.0 {
                ui.label(
                    egui::RichText::new(format!("v{}", spec.version))
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
            }
        });
    });

    child.add_space(6.0);

    // Clean left-aligned wrapped description
    child.add(
        egui::Label::new(
            egui::RichText::new(spec.description)
                .size(11.5)
                .color(TEXT_SECONDARY),
        )
        .wrap(),
    );

    // Bottom-anchored button bar with balanced bottom padding
    child.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let launch_btn = egui::Button::new(
                egui::RichText::new("Launch App").strong().color(BG_CANVAS),
            )
            .fill(accent)
            .min_size(egui::vec2(94.0, 26.0));
            if ui.add(launch_btn).clicked() {
                action = Some(false);
            }

            if let Some(proj) = selected_project {
                let raw_name = proj
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Selected");
                let max_chars = if inner_w < 240.0 { 12 } else { 20 };
                let short = truncate_label(raw_name, max_chars);
                let open_btn =
                    egui::Button::new(format!("Open {short}")).min_size(egui::vec2(0.0, 26.0));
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

    action
}

pub(super) fn draw_coming_soon_grid(ui: &mut egui::Ui, ui_state: &mut HubUiState) {
    let avail_w = ui.available_width().max(260.0);
    let gap = 10.0_f32;
    let col_count = roadmap_column_count(avail_w);
    let card_w = ((avail_w - gap * (col_count - 1) as f32) / col_count as f32).floor();
    let card_h = 86.0_f32;

    for (row_idx, row) in COMING_SOON_APPS.chunks(col_count).enumerate() {
        if row_idx > 0 {
            ui.add_space(gap);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &(title, desc, (r, g, b)) in row {
                if render_coming_soon_card(
                    ui,
                    card_w,
                    card_h,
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
    card_h: f32,
    title: &str,
    desc: &str,
    accent: egui::Color32,
) -> bool {
    let pad = 11.0_f32;
    let (card_rect, card_resp) =
        ui.allocate_exact_size(egui::vec2(card_w, card_h), egui::Sense::click());
    let border = if card_resp.hovered() {
        egui::Stroke::new(1.0_f32, accent.linear_multiply(0.55))
    } else {
        egui::Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    let painter = ui.painter();
    painter.rect_filled(card_rect, egui::Rounding::same(8.0), BG_CARD_MUTED);
    painter.rect_stroke(card_rect, egui::Rounding::same(8.0), border);

    let content_rect = card_rect.shrink(pad);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(content_rect));

    child.horizontal(|ui| {
        let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 3.5, accent);
        ui.label(
            egui::RichText::new(title)
                .size(12.5)
                .strong()
                .color(accent),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            draw_pill(ui, "SOON", TEXT_MUTED, egui::Color32::from_rgb(28, 32, 42));
        });
    });

    child.add_space(4.0);
    child.add(
        egui::Label::new(egui::RichText::new(desc).size(10.8).color(TEXT_SECONDARY)).wrap(),
    );

    card_resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_column_counts_when_resizing_should_scale_smoothly() {
        assert_eq!(primary_column_count(480.0), 1);
        assert_eq!(primary_column_count(860.0), 2);
        assert_eq!(primary_column_count(1280.0), 4);
        assert_eq!(roadmap_column_count(400.0), 1);
        assert_eq!(roadmap_column_count(640.0), 2);
        assert_eq!(roadmap_column_count(960.0), 3);
        assert_eq!(roadmap_column_count(1280.0), 4);
    }
}
