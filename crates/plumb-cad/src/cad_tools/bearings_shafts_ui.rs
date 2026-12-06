//! Deep-Groove Ball Bearing, Pillow Block Housing, Stepped Drive Shaft,
//! Shaft Collar & Shaft Torsion Calculator UI tabs (v1.24.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_shaft_torsion, generate_ball_bearing, generate_clamping_collar, generate_pillow_block,
    generate_stepped_shaft,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_ball_bearing_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a deep-groove radial ball bearing with inner/outer races and balls.");
    ui.horizontal(|ui| {
        ui.label("Bore Dia:");
        ui.add(egui::DragValue::new(&mut tool.ball_bearing_params.bore_diameter).speed(0.25).range(2.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Outer Dia:");
        ui.add(egui::DragValue::new(&mut tool.ball_bearing_params.outer_diameter).speed(0.25).range(6.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.ball_bearing_params.width).speed(0.2).range(2.0..=150.0));
    });
    ui.add(egui::Slider::new(&mut tool.ball_bearing_params.ball_count, 4..=24).text("Ball Count"));
    if ui.button("Generate Ball Bearing").clicked() {
        let mesh = generate_ball_bearing(&tool.ball_bearing_params);
        spawn_cad_mesh(state, "Ball_Bearing", mesh, "Generated Deep-Groove Ball Bearing");
    }
}

pub(super) fn draw_pillow_block_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a UCP-style pillow block bearing housing.");
    ui.horizontal(|ui| {
        ui.label("Shaft Dia:");
        ui.add(egui::DragValue::new(&mut tool.pillow_block_params.shaft_diameter).speed(0.25).range(4.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Center Height:");
        ui.add(egui::DragValue::new(&mut tool.pillow_block_params.center_height).speed(0.5).range(10.0..=250.0));
    });
    ui.horizontal(|ui| {
        ui.label("Base Length:");
        ui.add(egui::DragValue::new(&mut tool.pillow_block_params.base_length).speed(1.0).range(30.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Base Width:");
        ui.add(egui::DragValue::new(&mut tool.pillow_block_params.base_width).speed(0.5).range(10.0..=200.0));
    });
    if ui.button("Generate Pillow Block").clicked() {
        let mesh = generate_pillow_block(&tool.pillow_block_params);
        spawn_cad_mesh(state, "Pillow_Block", mesh, "Generated Pillow Block Housing");
    }
}

pub(super) fn draw_stepped_shaft_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a stepped precision drive shaft with circlip grooves.");
    ui.horizontal(|ui| {
        ui.label("Main Dia:");
        ui.add(egui::DragValue::new(&mut tool.stepped_shaft_params.main_diameter).speed(0.25).range(4.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Main Len:");
        ui.add(egui::DragValue::new(&mut tool.stepped_shaft_params.main_length).speed(1.0).range(5.0..=600.0));
    });
    ui.horizontal(|ui| {
        ui.label("Step Dia:");
        ui.add(egui::DragValue::new(&mut tool.stepped_shaft_params.step_diameter).speed(0.25).range(3.0..=280.0));
    });
    ui.horizontal(|ui| {
        ui.label("Step Len:");
        ui.add(egui::DragValue::new(&mut tool.stepped_shaft_params.step_length).speed(0.5).range(4.0..=300.0));
    });
    if ui.button("Generate Stepped Shaft").clicked() {
        let mesh = generate_stepped_shaft(&tool.stepped_shaft_params);
        spawn_cad_mesh(state, "Stepped_Shaft", mesh, "Generated Stepped Drive Shaft");
    }
}

pub(super) fn draw_clamping_collar_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a shaft clamping collar with set-screw boss.");
    ui.horizontal(|ui| {
        ui.label("Bore Dia:");
        ui.add(egui::DragValue::new(&mut tool.clamping_collar_params.bore_diameter).speed(0.25).range(3.0..=250.0));
    });
    ui.horizontal(|ui| {
        ui.label("Outer Dia:");
        ui.add(egui::DragValue::new(&mut tool.clamping_collar_params.outer_diameter).speed(0.25).range(6.0..=400.0));
    });
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.clamping_collar_params.width).speed(0.2).range(3.0..=120.0));
    });
    if ui.button("Generate Clamping Collar").clicked() {
        let mesh = generate_clamping_collar(&tool.clamping_collar_params);
        spawn_cad_mesh(state, "Clamping_Collar", mesh, "Generated Clamping Collar");
    }
}

pub(super) fn draw_shaft_torsion_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compute shaft polar moment J, max shear stress, twist angle & safety factor.");
    ui.horizontal(|ui| {
        ui.label("Torque (N·m):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.torque_nm).speed(1.0).range(0.0..=50000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Outer Dia (mm):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.outer_diameter_mm).speed(0.5).range(1.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Inner Dia (mm):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.inner_diameter_mm).speed(0.5).range(0.0..=490.0));
    });
    ui.horizontal(|ui| {
        ui.label("Length (mm):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.length_mm).speed(5.0).range(1.0..=5000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Shear Mod G (GPa):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.shear_modulus_gpa).speed(0.5).range(1.0..=300.0));
    });
    ui.horizontal(|ui| {
        ui.label("Allowable Shear (MPa):");
        ui.add(egui::DragValue::new(&mut tool.shaft_torsion_input.allowable_shear_mpa).speed(1.0).range(1.0..=1500.0));
    });

    let res = compute_shaft_torsion(&tool.shaft_torsion_input);
    ui.separator();
    ui.label(format!("Polar Moment J: {:.1} mm⁴", res.polar_moment_mm4));
    ui.label(format!("Max Shear Stress τ: {:.2} MPa", res.max_shear_stress_mpa));
    ui.label(format!("Twist Angle θ: {:.3}°", res.twist_angle_deg));
    ui.label(format!("Safety Factor: {:.2}×", res.safety_factor));
}
