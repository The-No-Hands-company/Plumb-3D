//! NEMA Stepper Motor, T-Slot Aluminum Extrusion, DIN-Rail Electronics Enclosure,
//! Extruded Finned Heatsink & Heatsink Thermal Resistance Calculator UI tabs (v1.26.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_heatsink_thermal, generate_aluminum_extrusion, generate_din_rail_enclosure,
    generate_heat_sink_extrusion, generate_stepper_motor,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_stepper_motor_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a NEMA-style stepper motor with stator stack, pilot boss & shaft.");
    ui.horizontal(|ui| {
        ui.label("Frame Width:");
        ui.add(egui::DragValue::new(&mut tool.stepper_motor_params.frame_width).speed(0.5).range(15.0..=150.0));
    });
    ui.horizontal(|ui| {
        ui.label("Body Length:");
        ui.add(egui::DragValue::new(&mut tool.stepper_motor_params.body_length).speed(0.5).range(15.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Shaft Dia:");
        ui.add(egui::DragValue::new(&mut tool.stepper_motor_params.shaft_diameter).speed(0.2).range(2.0..=40.0));
    });
    ui.horizontal(|ui| {
        ui.label("Shaft Len:");
        ui.add(egui::DragValue::new(&mut tool.stepper_motor_params.shaft_length).speed(0.5).range(4.0..=100.0));
    });
    if ui.button("Generate Stepper Motor").clicked() {
        let mesh = generate_stepper_motor(&tool.stepper_motor_params);
        spawn_cad_mesh(state, "Stepper_Motor", mesh, "Generated NEMA Stepper Motor");
    }
}

pub(super) fn draw_aluminum_extrusion_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 4-sided T-slot structural aluminum extrusion beam.");
    ui.horizontal(|ui| {
        ui.label("Profile Size:");
        ui.add(egui::DragValue::new(&mut tool.aluminum_extrusion_params.profile_size).speed(0.5).range(10.0..=120.0));
    });
    ui.horizontal(|ui| {
        ui.label("Length:");
        ui.add(egui::DragValue::new(&mut tool.aluminum_extrusion_params.length).speed(2.0).range(10.0..=3000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Slot Width:");
        ui.add(egui::DragValue::new(&mut tool.aluminum_extrusion_params.slot_width).speed(0.2).range(2.0..=40.0));
    });
    if ui.button("Generate T-Slot Extrusion").clicked() {
        let mesh = generate_aluminum_extrusion(&tool.aluminum_extrusion_params);
        spawn_cad_mesh(state, "Aluminum_Extrusion", mesh, "Generated T-Slot Aluminum Extrusion");
    }
}

pub(super) fn draw_din_rail_enclosure_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a multi-tier DIN-rail industrial controller enclosure.");
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_enclosure_params.width).speed(0.5).range(17.5..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Depth:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_enclosure_params.depth).speed(0.5).range(40.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Base Height:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_enclosure_params.base_height).speed(0.5).range(8.0..=80.0));
    });
    ui.horizontal(|ui| {
        ui.label("Upper Height:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_enclosure_params.upper_height).speed(0.5).range(8.0..=120.0));
    });
    if ui.button("Generate DIN Enclosure").clicked() {
        let mesh = generate_din_rail_enclosure(&tool.din_rail_enclosure_params);
        spawn_cad_mesh(state, "DIN_Enclosure", mesh, "Generated DIN-Rail Enclosure");
    }
}

pub(super) fn draw_heat_sink_extrusion_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an extruded finned aluminum heatsink.");
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.heat_sink_extrusion_params.width).speed(0.5).range(10.0..=400.0));
    });
    ui.horizontal(|ui| {
        ui.label("Length:");
        ui.add(egui::DragValue::new(&mut tool.heat_sink_extrusion_params.length).speed(0.5).range(10.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Fin Height:");
        ui.add(egui::DragValue::new(&mut tool.heat_sink_extrusion_params.fin_height).speed(0.5).range(3.0..=150.0));
    });
    ui.add(egui::Slider::new(&mut tool.heat_sink_extrusion_params.fin_count, 2..=48).text("Fin Count"));
    if ui.button("Generate Heatsink").clicked() {
        let mesh = generate_heat_sink_extrusion(&tool.heat_sink_extrusion_params);
        spawn_cad_mesh(state, "Extruded_Heatsink", mesh, "Generated Extruded Heatsink");
    }
}

pub(super) fn draw_heatsink_thermal_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compute required heatsink thermal resistance R_sa and thermal budget.");
    ui.horizontal(|ui| {
        ui.label("Power (W):");
        ui.add(egui::DragValue::new(&mut tool.thermal_resistance_input.power_watts).speed(0.5).range(0.1..=2000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Ambient (°C):");
        ui.add(egui::DragValue::new(&mut tool.thermal_resistance_input.ambient_temp_c).speed(0.5).range(-40.0..=120.0));
    });
    ui.horizontal(|ui| {
        ui.label("Max Junction (°C):");
        ui.add(egui::DragValue::new(&mut tool.thermal_resistance_input.max_junction_temp_c).speed(0.5).range(40.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("R_jc (°C/W):");
        ui.add(egui::DragValue::new(&mut tool.thermal_resistance_input.r_jc_c_per_w).speed(0.05).range(0.0..=50.0));
    });
    ui.horizontal(|ui| {
        ui.label("R_cs TIM (°C/W):");
        ui.add(egui::DragValue::new(&mut tool.thermal_resistance_input.r_cs_c_per_w).speed(0.05).range(0.0..=50.0));
    });

    let res = compute_heatsink_thermal(&tool.thermal_resistance_input);
    ui.separator();
    ui.label(format!("Thermal Budget ΔT: {:.1} °C", res.thermal_budget_c));
    ui.label(format!("Max Total R_ja: {:.2} °C/W", res.max_total_r_ja_c_per_w));
    ui.label(format!("Max Heatsink R_sa: {:.2} °C/W", res.max_heatsink_r_sa_c_per_w));
    ui.label(format!("Case Temp at Limit: {:.1} °C", res.case_temp_at_limit_c));
}
