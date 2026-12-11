use crate::state::AppState;
use crate::ui::actions::UiActions;
use graph_engine::LightGroup;

pub fn draw_light_groups_panel(ui: &mut egui::Ui, state: &mut AppState, _actions: &mut UiActions) {
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);

    ui.label(egui::RichText::new("Light Groups").strong().color(tokens.text_primary));
    ui.add_space(4.0);

    if ui.button("+ New Light Group").clicked() {
        let name = format!("LightGroup.{:03}", state.light_groups.groups.len() + 1);
        state.light_groups.add(LightGroup::new(name));
    }

    ui.add_space(6.0);

    let n = state.light_groups.groups.len();
    if n == 0 {
        ui.label(
            egui::RichText::new("No light groups. Create one to bundle lights for compositing.")
                .small()
                .color(tokens.text_muted),
        );
        return;
    }

    let mut remove_idx = None;

    for idx in 0..n {
        let group = &mut state.light_groups.groups[idx];
        tokens.card_frame(egui::Margin::symmetric(6.0, 4.0)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut group.enabled, egui::RichText::new(&group.name).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("X").clicked() {
                        remove_idx = Some(idx);
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Lights:").small().color(tokens.text_muted));
                ui.label(
                    egui::RichText::new(format!("{}", group.lights.len()))
                        .small()
                        .color(tokens.text_primary),
                );
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Receivers:").small().color(tokens.text_muted));
                ui.label(
                    egui::RichText::new(format!("{}", group.receivers.len()))
                        .small()
                        .color(tokens.text_primary),
                );
            });

            ui.checkbox(&mut group.exclusive, "Exclusive (block unlisted)");

            ui.separator();
            ui.horizontal(|ui| {
                ui.checkbox(&mut group.aov_enabled, "AOV Channel");
                if group.aov_enabled {
                    ui.text_edit_singleline(&mut group.aov_channel_name);
                }
            });

            if group.aov_enabled {
                ui.label(
                    egui::RichText::new(format!("Pass: {}", group.aov_channel_name))
                        .small()
                        .color(tokens.accent),
                );
            }
        });
        ui.add_space(4.0);
    }

    if let Some(idx) = remove_idx {
        state.light_groups.remove(idx);
    }
}
