//! NACA 4-Digit Airfoil Wing Segment, UAV Tube Motor Mount, Aerodynamic Nose Spinner,
//! Fuselage Bulkhead Frame & Wing Lift/Drag/Stall Speed Calculator UI tabs (v1.28.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_wing_lift_drag, generate_bulkhead_frame, generate_drone_motor_mount,
    generate_naca_wing_segment, generate_propeller_spinner,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_naca_wing_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a lofted NACA 4-digit airfoil tapered wing segment.");
    ui.horizontal(|ui| {
        ui.label("Root Chord:");
        ui.add(egui::DragValue::new(&mut tool.naca_wing_params.root_chord).speed(1.0).range(20.0..=1000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Tip Chord:");
        ui.add(egui::DragValue::new(&mut tool.naca_wing_params.tip_chord).speed(1.0).range(10.0..=1000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Span:");
        ui.add(egui::DragValue::new(&mut tool.naca_wing_params.span).speed(2.0).range(10.0..=2000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Thickness:");
        ui.add(egui::DragValue::new(&mut tool.naca_wing_params.thickness_ratio).speed(0.005).range(0.04..=0.30));
    });
    if ui.button("Generate NACA Wing").clicked() {
        let mesh = generate_naca_wing_segment(&tool.naca_wing_params);
        spawn_cad_mesh(state, "NACA_Wing_Segment", mesh, "Generated NACA Airfoil Wing Segment");
    }
}

pub(super) fn draw_drone_motor_mount_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a UAV carbon-boom motor mount with stator deck & clamp collar.");
    ui.horizontal(|ui| {
        ui.label("Boom OD:");
        ui.add(egui::DragValue::new(&mut tool.drone_motor_mount_params.boom_tube_diameter).speed(0.5).range(8.0..=100.0));
    });
    ui.horizontal(|ui| {
        ui.label("Plate OD:");
        ui.add(egui::DragValue::new(&mut tool.drone_motor_mount_params.motor_plate_diameter).speed(0.5).range(16.0..=240.0));
    });
    ui.horizontal(|ui| {
        ui.label("Clamp Len:");
        ui.add(egui::DragValue::new(&mut tool.drone_motor_mount_params.clamp_length).speed(0.5).range(12.0..=150.0));
    });
    if ui.button("Generate UAV Motor Mount").clicked() {
        let mesh = generate_drone_motor_mount(&tool.drone_motor_mount_params);
        spawn_cad_mesh(state, "UAV_Motor_Mount", mesh, "Generated UAV Tube Motor Mount");
    }
}

pub(super) fn draw_propeller_spinner_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a parabolic aerodynamic propeller nose cone spinner.");
    ui.horizontal(|ui| {
        ui.label("Base Dia:");
        ui.add(egui::DragValue::new(&mut tool.propeller_spinner_params.base_diameter).speed(0.5).range(10.0..=400.0));
    });
    ui.horizontal(|ui| {
        ui.label("Cone Len:");
        ui.add(egui::DragValue::new(&mut tool.propeller_spinner_params.cone_length).speed(0.5).range(10.0..=300.0));
    });
    if ui.button("Generate Prop Spinner").clicked() {
        let mesh = generate_propeller_spinner(&tool.propeller_spinner_params);
        spawn_cad_mesh(state, "Propeller_Spinner", mesh, "Generated Aerodynamic Prop Spinner");
    }
}

pub(super) fn draw_bulkhead_frame_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a circular fuselage bulkhead stiffening ring frame.");
    ui.horizontal(|ui| {
        ui.label("Outer Dia:");
        ui.add(egui::DragValue::new(&mut tool.bulkhead_frame_params.outer_diameter).speed(1.0).range(30.0..=1000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Inner Dia:");
        ui.add(egui::DragValue::new(&mut tool.bulkhead_frame_params.inner_diameter).speed(1.0).range(10.0..=950.0));
    });
    ui.horizontal(|ui| {
        ui.label("Flange Height:");
        ui.add(egui::DragValue::new(&mut tool.bulkhead_frame_params.flange_height).speed(0.25).range(3.0..=60.0));
    });
    if ui.button("Generate Bulkhead Frame").clicked() {
        let mesh = generate_bulkhead_frame(&tool.bulkhead_frame_params);
        spawn_cad_mesh(state, "Bulkhead_Frame", mesh, "Generated Fuselage Bulkhead Frame");
    }
}

pub(super) fn draw_wing_lift_drag_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compute aerodynamic wing lift, total drag, L/D ratio & stall speed.");
    ui.horizontal(|ui| {
        ui.label("Wing Area (m²):");
        ui.add(egui::DragValue::new(&mut tool.wing_lift_drag_input.wing_area_m2).speed(0.01).range(0.01..=100.0));
    });
    ui.horizontal(|ui| {
        ui.label("Aspect Ratio:");
        ui.add(egui::DragValue::new(&mut tool.wing_lift_drag_input.aspect_ratio).speed(0.2).range(1.0..=40.0));
    });
    ui.horizontal(|ui| {
        ui.label("Airspeed (m/s):");
        ui.add(egui::DragValue::new(&mut tool.wing_lift_drag_input.airspeed_mps).speed(0.5).range(1.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Cruise Cl:");
        ui.add(egui::DragValue::new(&mut tool.wing_lift_drag_input.cl).speed(0.02).range(0.05..=2.5));
    });
    ui.horizontal(|ui| {
        ui.label("Aircraft Mass (kg):");
        ui.add(egui::DragValue::new(&mut tool.wing_lift_drag_input.mass_kg).speed(0.1).range(0.05..=5000.0));
    });

    let res = compute_wing_lift_drag(&tool.wing_lift_drag_input);
    ui.separator();
    ui.label(format!("Lift Force: {:.2} N", res.lift_n));
    ui.label(format!("Total Drag: {:.2} N", res.drag_n));
    ui.label(format!("L/D Ratio: {:.1}", res.lift_to_drag));
    ui.label(format!("Stall Speed Vs: {:.2} m/s", res.stall_speed_mps));
}
