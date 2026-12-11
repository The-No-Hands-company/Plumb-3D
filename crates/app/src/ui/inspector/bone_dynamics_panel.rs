use crate::state::AppState;
use crate::ui::actions::UiActions;
use geo_kernel::{BoneDynamicsSettings, DampingMode};

pub fn draw_bone_dynamics_panel(ui: &mut egui::Ui, state: &mut AppState, _actions: &mut UiActions) {
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);

    ui.label(egui::RichText::new("Bone Dynamics").strong().color(tokens.text_primary));
    ui.add_space(4.0);

    if ui.button("+ Add Bone").clicked() {
        let name = format!("Bone.{:03}", state.bone_dynamics.bones.len() + 1);
        state.bone_dynamics.add_bone(name, BoneDynamicsSettings::default());
    }

    ui.add_space(6.0);

    let n = state.bone_dynamics.bones.len();
    if n == 0 {
        ui.label(
            egui::RichText::new("No dynamic bones. Click '+ Add Bone' to add one.")
                .small()
                .color(tokens.text_muted),
        );
        return;
    }

    let mut remove_idx = None;

    for idx in 0..n {
        let (name, settings, _state) = &mut state.bone_dynamics.bones[idx];
        tokens.card_frame(egui::Margin::symmetric(6.0, 4.0)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut settings.enabled, egui::RichText::new(name.as_str()).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("X").clicked() {
                        remove_idx = Some(idx);
                    }
                });
            });

            if !settings.enabled { return; }

            ui.add_space(4.0);

            egui::ComboBox::from_id_salt(format!("dyn_mode_{}", idx))
                .selected_text(match settings.mode {
                    DampingMode::Spring  => "Spring",
                    DampingMode::Inertia => "Inertia",
                    DampingMode::Rubber  => "Rubber",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut settings.mode, DampingMode::Spring,  "Spring");
                    ui.selectable_value(&mut settings.mode, DampingMode::Inertia, "Inertia");
                    ui.selectable_value(&mut settings.mode, DampingMode::Rubber,  "Rubber");
                });

            ui.add(egui::Slider::new(&mut settings.stiffness, 0.0..=1.0).text("Stiffness"));
            ui.add(egui::Slider::new(&mut settings.damping, 0.0..=1.0).text("Damping"));
            ui.add(egui::Slider::new(&mut settings.mass, 0.001..=10.0).text("Mass"));
            ui.add(egui::Slider::new(&mut settings.gravity_influence, 0.0..=1.0).text("Gravity"));
            ui.add(egui::DragValue::new(&mut settings.radius).speed(0.001).range(0.0..=1.0_f32).prefix("Radius: "));

            ui.checkbox(&mut settings.use_spherical_limit, "Spherical Limit");
            if settings.use_spherical_limit {
                ui.add(egui::Slider::new(&mut settings.angle_limit_deg, 1.0..=180.0).text("Angle Limit °"));
            }
        });
        ui.add_space(4.0);
    }

    if let Some(idx) = remove_idx {
        state.bone_dynamics.bones.remove(idx);
    }

    ui.separator();
    if ui.button("Reset All").on_hover_text("Clear simulation state (restart from base pose)").clicked() {
        state.bone_dynamics.reset();
    }
}
