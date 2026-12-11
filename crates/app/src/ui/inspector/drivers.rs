use crate::state::AppState;
use egui::Ui;
use graph_engine::drivers::{DriverChannel, DriverExpr, PropertyDriver};
use graph_engine::NodeId;

pub fn draw_drivers_panel(ui: &mut Ui, state: &mut AppState, sel_id: NodeId) {
    ui.collapsing("Property Drivers", |ui| {
        ui.label(
            egui::RichText::new("Procedural drivers animate transform channels over time.")
                .small()
                .weak(),
        );
        ui.separator();

        let mut remove_idx = None;
        for (i, drv) in state.driver_registry.drivers.iter_mut().enumerate() {
            if drv.target_node != sel_id {
                continue;
            }
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut drv.enabled, channel_label(drv.target_channel));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("X").clicked() {
                            remove_idx = Some(i);
                        }
                    });
                });

                egui::ComboBox::from_id_salt(format!("drv_chan_{i}"))
                    .selected_text(channel_label(drv.target_channel))
                    .show_ui(ui, |ui| {
                        for ch in ALL_CHANNELS {
                            ui.selectable_value(&mut drv.target_channel, ch, channel_label(ch));
                        }
                    });

                draw_expr_editor(ui, &mut drv.expr, i);
            });
        }

        if let Some(idx) = remove_idx {
            state.driver_registry.drivers.remove(idx);
        }

        ui.separator();
        ui.collapsing("Add Driver", |ui| {
            let new_drv = &mut state.new_driver_draft;
            egui::ComboBox::from_label("Channel")
                .selected_text(channel_label(new_drv.target_channel))
                .show_ui(ui, |ui| {
                    for ch in ALL_CHANNELS {
                        ui.selectable_value(&mut new_drv.target_channel, ch, channel_label(ch));
                    }
                });

            let expr_name = expr_type_name(&new_drv.expr);
            egui::ComboBox::from_label("Type")
                .selected_text(expr_name)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(matches!(new_drv.expr, DriverExpr::Constant { .. }), "Constant").clicked() {
                        new_drv.expr = DriverExpr::Constant { value: 0.0 };
                    }
                    if ui.selectable_label(matches!(new_drv.expr, DriverExpr::SinTime { .. }), "Sine Wave").clicked() {
                        new_drv.expr = DriverExpr::SinTime { frequency: 1.0, amplitude: 1.0, phase: 0.0, offset: 0.0 };
                    }
                    if ui.selectable_label(matches!(new_drv.expr, DriverExpr::LinearRamp { .. }), "Linear Ramp").clicked() {
                        new_drv.expr = DriverExpr::LinearRamp { rate: 1.0, offset: 0.0 };
                    }
                    if ui.selectable_label(matches!(new_drv.expr, DriverExpr::PingPong { .. }), "Ping-Pong").clicked() {
                        new_drv.expr = DriverExpr::PingPong { period: 2.0, amplitude: 1.0, offset: 0.0 };
                    }
                });

            draw_expr_editor(ui, &mut new_drv.expr, 9999);

            if ui.button("Add Driver").clicked() {
                state.driver_registry.drivers.push(PropertyDriver {
                    target_node: sel_id,
                    target_channel: new_drv.target_channel,
                    expr: new_drv.expr,
                    enabled: true,
                });
            }
        });
    });
}

fn draw_expr_editor(ui: &mut Ui, expr: &mut DriverExpr, salt: usize) {
    match expr {
        DriverExpr::Constant { value } => {
            ui.add(egui::DragValue::new(value).speed(0.01).prefix("Value: "));
        }
        DriverExpr::SinTime { frequency, amplitude, phase, offset } => {
            ui.add(egui::DragValue::new(frequency).speed(0.01).prefix("Freq: "));
            ui.add(egui::DragValue::new(amplitude).speed(0.01).prefix("Amp: "));
            ui.add(egui::DragValue::new(phase).speed(0.01).prefix("Phase: "));
            ui.add(egui::DragValue::new(offset).speed(0.01).prefix("Offset: "));
        }
        DriverExpr::LinearRamp { rate, offset } => {
            ui.add(egui::DragValue::new(rate).speed(0.01).prefix("Rate: "));
            ui.add(egui::DragValue::new(offset).speed(0.01).prefix("Offset: "));
        }
        DriverExpr::PingPong { period, amplitude, offset } => {
            ui.add(egui::DragValue::new(period).speed(0.01).prefix("Period: ").range(0.01..=100.0_f32));
            ui.add(egui::DragValue::new(amplitude).speed(0.01).prefix("Amp: "));
            ui.add(egui::DragValue::new(offset).speed(0.01).prefix("Offset: "));
        }
        DriverExpr::CopySource { scale, offset, .. } => {
            let _ = salt;
            ui.add(egui::DragValue::new(scale).speed(0.01).prefix("Scale: "));
            ui.add(egui::DragValue::new(offset).speed(0.01).prefix("Offset: "));
        }
    }
}

fn channel_label(ch: DriverChannel) -> &'static str {
    match ch {
        DriverChannel::PosX => "Pos X",
        DriverChannel::PosY => "Pos Y",
        DriverChannel::PosZ => "Pos Z",
        DriverChannel::RotX => "Rot X",
        DriverChannel::RotY => "Rot Y",
        DriverChannel::RotZ => "Rot Z",
        DriverChannel::ScaleUniform => "Scale",
    }
}

fn expr_type_name(expr: &DriverExpr) -> &'static str {
    match expr {
        DriverExpr::Constant { .. } => "Constant",
        DriverExpr::SinTime { .. } => "Sine Wave",
        DriverExpr::LinearRamp { .. } => "Linear Ramp",
        DriverExpr::PingPong { .. } => "Ping-Pong",
        DriverExpr::CopySource { .. } => "Copy Source",
    }
}

const ALL_CHANNELS: [DriverChannel; 7] = [
    DriverChannel::PosX,
    DriverChannel::PosY,
    DriverChannel::PosZ,
    DriverChannel::RotX,
    DriverChannel::RotY,
    DriverChannel::RotZ,
    DriverChannel::ScaleUniform,
];
