//! Conveyor Idler Roller, Robot Gripper Finger, Cylindrical Sensor Bracket,
//! Cable Drag-Chain Link & Robot Joint Torque Calculator UI tabs (v1.27.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_robot_arm_torque, generate_cable_chain_link, generate_conveyor_roller,
    generate_gripper_finger, generate_sensor_bracket,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_conveyor_roller_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a conveyor idler roller with O-ring grooves & stepped axle stubs.");
    ui.horizontal(|ui| {
        ui.label("Roller Dia:");
        ui.add(egui::DragValue::new(&mut tool.conveyor_roller_params.roller_diameter).speed(0.5).range(10.0..=400.0));
    });
    ui.horizontal(|ui| {
        ui.label("Roller Len:");
        ui.add(egui::DragValue::new(&mut tool.conveyor_roller_params.roller_length).speed(1.0).range(20.0..=1500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Axle Dia:");
        ui.add(egui::DragValue::new(&mut tool.conveyor_roller_params.axle_diameter).speed(0.25).range(4.0..=100.0));
    });
    if ui.button("Generate Conveyor Roller").clicked() {
        let mesh = generate_conveyor_roller(&tool.conveyor_roller_params);
        spawn_cad_mesh(state, "Conveyor_Roller", mesh, "Generated Conveyor Idler Roller");
    }
}

pub(super) fn draw_gripper_finger_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a parallel-jaw robot gripper finger with serrated jaw teeth.");
    ui.horizontal(|ui| {
        ui.label("Finger Len:");
        ui.add(egui::DragValue::new(&mut tool.gripper_finger_params.finger_length).speed(0.5).range(15.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.gripper_finger_params.finger_width).speed(0.25).range(6.0..=120.0));
    });
    ui.add(egui::Slider::new(&mut tool.gripper_finger_params.tooth_count, 1..=16).text("Jaw Teeth"));
    if ui.button("Generate Gripper Finger").clicked() {
        let mesh = generate_gripper_finger(&tool.gripper_finger_params);
        spawn_cad_mesh(state, "Gripper_Finger", mesh, "Generated Robot Gripper Finger");
    }
}

pub(super) fn draw_sensor_bracket_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an M12/M18 cylindrical proximity sensor L-bracket.");
    ui.horizontal(|ui| {
        ui.label("Sensor Dia:");
        ui.add(egui::DragValue::new(&mut tool.sensor_bracket_params.sensor_diameter).speed(0.25).range(6.0..=120.0));
    });
    ui.horizontal(|ui| {
        ui.label("Collar OD:");
        ui.add(egui::DragValue::new(&mut tool.sensor_bracket_params.collar_outer_diameter).speed(0.25).range(12.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Leg Height:");
        ui.add(egui::DragValue::new(&mut tool.sensor_bracket_params.leg_height).speed(0.5).range(10.0..=200.0));
    });
    if ui.button("Generate Sensor Bracket").clicked() {
        let mesh = generate_sensor_bracket(&tool.sensor_bracket_params);
        spawn_cad_mesh(state, "Sensor_Bracket", mesh, "Generated Proximity Sensor Bracket");
    }
}

pub(super) fn draw_cable_chain_link_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an articulated CNC/robotics cable drag-chain link.");
    ui.horizontal(|ui| {
        ui.label("Inner Width:");
        ui.add(egui::DragValue::new(&mut tool.cable_chain_link_params.inner_width).speed(0.5).range(10.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Inner Height:");
        ui.add(egui::DragValue::new(&mut tool.cable_chain_link_params.inner_height).speed(0.5).range(8.0..=150.0));
    });
    ui.horizontal(|ui| {
        ui.label("Pitch Len:");
        ui.add(egui::DragValue::new(&mut tool.cable_chain_link_params.pitch_length).speed(0.5).range(15.0..=200.0));
    });
    if ui.button("Generate Cable Chain Link").clicked() {
        let mesh = generate_cable_chain_link(&tool.cable_chain_link_params);
        spawn_cad_mesh(state, "Cable_Chain_Link", mesh, "Generated Cable Drag-Chain Link");
    }
}

pub(super) fn draw_servo_torque_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compute robot arm joint static gravity torque, dynamic accel torque & SF.");
    ui.horizontal(|ui| {
        ui.label("Arm Length (m):");
        ui.add(egui::DragValue::new(&mut tool.servo_torque_input.arm_length_m).speed(0.01).range(0.01..=5.0));
    });
    ui.horizontal(|ui| {
        ui.label("Arm Mass (kg):");
        ui.add(egui::DragValue::new(&mut tool.servo_torque_input.arm_mass_kg).speed(0.1).range(0.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Payload (kg):");
        ui.add(egui::DragValue::new(&mut tool.servo_torque_input.payload_mass_kg).speed(0.1).range(0.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Accel (rad/s²):");
        ui.add(egui::DragValue::new(&mut tool.servo_torque_input.angular_accel_rad_s2).speed(0.5).range(0.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Rated Torque (N·m):");
        ui.add(egui::DragValue::new(&mut tool.servo_torque_input.rated_motor_torque_nm).speed(0.5).range(0.1..=5000.0));
    });

    let res = compute_robot_arm_torque(&tool.servo_torque_input);
    ui.separator();
    ui.label(format!("Static Gravity Torque: {:.2} N·m", res.static_gravity_torque_nm));
    ui.label(format!("Dynamic Accel Torque: {:.2} N·m", res.dynamic_accel_torque_nm));
    ui.label(format!("Total Required Torque: {:.2} N·m", res.total_required_torque_nm));
    ui.label(format!("Motor Safety Factor: {:.2}×", res.safety_factor));
}
