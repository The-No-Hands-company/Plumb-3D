//! Unified dark-slate palette and small shared widget helpers for Plumb Studio Hub.

pub(super) const BG_CANVAS: egui::Color32 = egui::Color32::from_rgb(14, 16, 21);
pub(super) const BG_CARD: egui::Color32 = egui::Color32::from_rgb(22, 26, 35);
pub(super) const BG_CARD_MUTED: egui::Color32 = egui::Color32::from_rgb(18, 21, 28);
pub(super) const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(40, 47, 62);
pub(super) const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(232, 236, 244);
pub(super) const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(156, 166, 186);
pub(super) const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(112, 122, 142);
pub(super) const BRAND_GOLD: egui::Color32 = egui::Color32::from_rgb(226, 179, 87);
pub(super) const STATUS_OK: egui::Color32 = egui::Color32::from_rgb(92, 214, 142);
pub(super) const STATUS_ERR: egui::Color32 = egui::Color32::from_rgb(235, 112, 102);

pub(super) fn draw_section_label(ui: &mut egui::Ui, title: &str, meta: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).size(14.5).strong().color(TEXT_PRIMARY));
        ui.add_space(6.0);
        ui.label(egui::RichText::new(meta).size(11.5).color(TEXT_MUTED));
    });
}

pub(super) fn draw_pill(ui: &mut egui::Ui, text: &str, fg: egui::Color32, bg: egui::Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(egui::Rounding::same(4.0))
        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.0).strong().color(fg));
        });
}

pub(super) fn truncate_label(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = text.chars().take(keep).collect();
    out.push('…');
    out
}
