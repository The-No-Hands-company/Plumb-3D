use crate::state::AppState;
use egui::Ui;
use graph_engine::{AngularLimit, RbConstraintKind, RigidBodyConstraint};

pub fn draw_constraints_tab(ui: &mut Ui, state: &mut AppState) {
    ui.label(egui::RichText::new("Rigid Body Constraints").strong());

    // Add constraint button.
    if ui.button("+ Add Constraint").clicked() {
        let id = state.physics_constraints.constraints.len() as u64;
        state.physics_constraints.add(RigidBodyConstraint::new_ball_socket(id, None, 0, core_math::Vec3::ZERO));
    }

    ui.separator();

    if state.physics_constraints.constraints.is_empty() {
        ui.label(egui::RichText::new("No constraints.").weak());
        return;
    }

    let count = state.physics_constraints.constraints.len();
    let mut to_remove: Option<u64> = None;

    for idx in 0..count {
        let cid = state.physics_constraints.constraints[idx].id;
        let kind_label = state.physics_constraints.constraints[idx].kind.label();
        let header = format!("[{}] {} — body {}", idx, kind_label, state.physics_constraints.constraints[idx].body_b);

        egui::CollapsingHeader::new(&header)
            .id_salt(egui::Id::new("constraint").with(cid))
            .show(ui, |ui| {
                let c = &mut state.physics_constraints.constraints[idx];

                egui::ComboBox::from_label("Kind")
                    .selected_text(c.kind.label())
                    .show_ui(ui, |ui| {
                        for k in ALL_KINDS {
                            ui.selectable_value(&mut c.kind, *k, k.label());
                        }
                    });

                ui.horizontal(|ui| {
                    ui.label("Body A:");
                    let mut body_a_str = c.body_a.map(|id| id.to_string()).unwrap_or_else(|| "World".into());
                    if ui.text_edit_singleline(&mut body_a_str).changed() {
                        c.body_a = body_a_str.parse::<u64>().ok();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Body B:");
                    ui.add(egui::DragValue::new(&mut c.body_b).speed(1));
                });

                ui.label("Pivot A");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut c.pivot_a.x).speed(0.01).prefix("X:"));
                    ui.add(egui::DragValue::new(&mut c.pivot_a.y).speed(0.01).prefix("Y:"));
                    ui.add(egui::DragValue::new(&mut c.pivot_a.z).speed(0.01).prefix("Z:"));
                });

                ui.checkbox(&mut c.disable_collision, "Disable collision between pair");
                ui.add(egui::Slider::new(&mut c.breaking_threshold, 0.0..=10000.0).text("Breaking threshold"));

                // Show limit controls for Hinge and ConeTwist.
                if matches!(c.kind, RbConstraintKind::Hinge | RbConstraintKind::ConeTwist | RbConstraintKind::Generic6Dof) {
                    ui.separator();
                    ui.label(egui::RichText::new("Angular Limits").weak());
                    draw_angular_limit(ui, "Z", &mut c.angular_limit_z);
                    if matches!(c.kind, RbConstraintKind::ConeTwist | RbConstraintKind::Generic6Dof) {
                        draw_angular_limit(ui, "X", &mut c.angular_limit_x);
                        draw_angular_limit(ui, "Y", &mut c.angular_limit_y);
                    }
                }

                ui.separator();
                if ui.button("Remove").clicked() {
                    to_remove = Some(cid);
                }
            });
    }

    if let Some(id) = to_remove {
        state.physics_constraints.remove(id);
    }
}

fn draw_angular_limit(ui: &mut Ui, axis: &str, limit: &mut Option<AngularLimit>) {
    let mut enabled = limit.is_some();
    if ui.checkbox(&mut enabled, format!("{axis} axis limit")).changed() {
        if enabled {
            *limit = Some(AngularLimit::default());
        } else {
            *limit = None;
        }
    }
    if let Some(lim) = limit {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut lim.min).speed(0.01).prefix("Min rad:"));
            ui.add(egui::DragValue::new(&mut lim.max).speed(0.01).prefix("Max rad:"));
        });
        ui.add(egui::Slider::new(&mut lim.restitution, 0.0..=1.0).text("Restitution"));
    }
}

const ALL_KINDS: &[RbConstraintKind] = &[
    RbConstraintKind::BallSocket,
    RbConstraintKind::Hinge,
    RbConstraintKind::Slider,
    RbConstraintKind::ConeTwist,
    RbConstraintKind::Fixed,
    RbConstraintKind::Generic6Dof,
];
