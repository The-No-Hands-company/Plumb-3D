use crate::state::AppState;
use crate::ui::actions::UiActions;
use graph_engine::{Action, Fcurve};

pub fn draw_actions_panel(ui: &mut egui::Ui, state: &mut AppState, _actions: &mut UiActions) {
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);

    ui.label(
        egui::RichText::new("Action Library")
            .strong()
            .color(tokens.text_primary),
    );
    ui.add_space(4.0);

    if ui.button("+ New Action").clicked() {
        let name = format!("Action.{:03}", state.action_library.actions.len() + 1);
        state.action_library.add(Action::new(name));
    }

    ui.add_space(6.0);

    let n = state.action_library.actions.len();
    if n == 0 {
        ui.label(
            egui::RichText::new("No actions. Click '+ New Action' to create one.")
                .small()
                .color(tokens.text_muted),
        );
        return;
    }

    for idx in 0..n {
        let action = &mut state.action_library.actions[idx];
        tokens.card_frame(egui::Margin::symmetric(6.0, 4.0)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&action.name)
                        .strong()
                        .color(tokens.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} curves", action.fcurves.len()))
                            .small()
                            .color(tokens.text_muted),
                    );
                });
            });

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Range:").small().color(tokens.text_muted));
                ui.add(egui::DragValue::new(&mut action.frame_start).speed(0.5).suffix(" f"));
                ui.label(egui::RichText::new("→").small().color(tokens.text_muted));
                ui.add(egui::DragValue::new(&mut action.frame_end).speed(0.5).suffix(" f"));
            });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("F-Curves")
                    .small()
                    .strong()
                    .color(tokens.accent),
            );

            for fc in &action.fcurves {
                ui.horizontal(|ui| {
                    let label = if fc.muted { "🔇" } else { "◆" };
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}[{}]  ({} keys)",
                            label,
                            fc.data_path,
                            fc.array_index,
                            fc.points.len()
                        ))
                        .small()
                        .color(if fc.muted { tokens.text_muted } else { tokens.text_primary }),
                    );
                });
            }

            if ui
                .small_button("+ Add F-Curve")
                .on_hover_text("Add a location[0] F-Curve as an example")
                .clicked()
            {
                action.add_fcurve(Fcurve::new(
                    "location".to_string(),
                    action.fcurves.len() as u32,
                ));
            }
        });
        ui.add_space(4.0);
    }
}
