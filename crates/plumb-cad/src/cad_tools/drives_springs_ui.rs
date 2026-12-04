//! GT2 Timing Pulley, Chain Sprocket, Torsion Spring, Worm Gear & Bearing Life UI tabs (v1.14.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_bearing_life, generate_chain_sprocket, generate_timing_pulley,
    generate_torsion_spring, generate_worm_gear,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_timing_pulley_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a GT2/GT3/GT5 timing belt pulley with toothed profile and hub.");
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.tooth_count, 8..=80).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.pitch_mm, 2.0..=5.0).text("Pitch (mm)  2=GT2 3=GT3 5=GT5"));
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.belt_width_m, 0.003..=0.030).text("Belt Width (m)"));
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.bore_diameter_m, 0.002..=0.050).text("Bore Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.hub_diameter_m, 0.006..=0.100).text("Hub Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.timing_pulley_params.hub_extension_m, 0.0..=0.020).text("Hub Extension (m)"));
    if ui.button("Generate Timing Pulley").clicked() {
        let mesh = generate_timing_pulley(&tool.timing_pulley_params);
        spawn_cad_mesh(state, "Timing_Pulley", mesh, "Generated GT Timing Belt Pulley");
    }
}

pub(super) fn draw_chain_sprocket_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an ANSI roller chain sprocket (#25/#35/#40/#50).");
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.tooth_count, 6..=80).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.pitch_mm, 6.35..=25.4).text("Chain Pitch (mm)  6.35=#25 12.7=#40"));
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.plate_thickness_m, 0.004..=0.030).text("Plate Thickness (m)"));
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.bore_diameter_m, 0.004..=0.080).text("Bore Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.hub_diameter_m, 0.010..=0.120).text("Hub Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.chain_sprocket_params.hub_height_m, 0.0..=0.030).text("Hub Height (m)"));
    if ui.button("Generate Chain Sprocket").clicked() {
        let mesh = generate_chain_sprocket(&tool.chain_sprocket_params);
        spawn_cad_mesh(state, "Chain_Sprocket", mesh, "Generated ANSI Roller Chain Sprocket");
    }
}

pub(super) fn draw_torsion_spring_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a coil torsion spring with two radial straight legs.");
    ui.add(egui::Slider::new(&mut tool.torsion_spring_params.mean_coil_diameter_m, 0.04..=1.5).text("Mean Coil Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.torsion_spring_params.wire_diameter_m, 0.004..=0.20).text("Wire Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.torsion_spring_params.active_coils, 1.0..=20.0).text("Active Coils"));
    ui.add(egui::Slider::new(&mut tool.torsion_spring_params.leg_length_m, 0.02..=2.0).text("Leg Length (m)"));
    ui.add(egui::Slider::new(&mut tool.torsion_spring_params.leg_angle_between_deg, 0.0..=360.0).text("Leg Angle (°)"));
    if ui.button("Generate Torsion Spring").clicked() {
        let mesh = generate_torsion_spring(&tool.torsion_spring_params);
        spawn_cad_mesh(state, "Torsion_Spring", mesh, "Generated Coil Torsion Spring");
    }
}

pub(super) fn draw_worm_gear_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a worm wheel that pairs with the Worm generator. Match module_size to the worm.");
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.module_size, 0.005..=0.15).text("Module (m)  match Worm module"));
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.tooth_count, 20..=120).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.face_width_m, 0.01..=0.60).text("Face Width (m)"));
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.bore_diameter_m, 0.005..=0.30).text("Bore Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.hub_diameter_m, 0.010..=0.60).text("Hub Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.worm_gear_params.hub_height_m, 0.0..=0.10).text("Hub Height (m)"));
    if ui.button("Generate Worm Gear").clicked() {
        let mesh = generate_worm_gear(&tool.worm_gear_params);
        spawn_cad_mesh(state, "Worm_Gear", mesh, "Generated Worm Gear (Worm Wheel)");
    }
}

pub(super) fn draw_bearing_life_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("ISO 281 L10 Bearing Life Calculator:");
    ui.add(egui::Slider::new(&mut tool.bearing_life_params.dynamic_rating_kn, 1.0..=500.0).text("Dynamic Rating C (kN)"));
    ui.add(egui::Slider::new(&mut tool.bearing_life_params.applied_load_kn, 0.1..=250.0).text("Applied Load P (kN)"));
    ui.add(egui::Slider::new(&mut tool.bearing_life_params.speed_rpm, 10.0..=30_000.0).text("Speed (RPM)"));
    ui.checkbox(&mut tool.bearing_life_params.is_roller, "Roller bearing (p = 10/3; unchecked = ball p = 3)");
    ui.add(egui::Slider::new(&mut tool.bearing_life_params.desired_life_hours, 100.0..=100_000.0).text("Target Life (hours)"));
    ui.separator();
    let res = compute_bearing_life(&tool.bearing_life_params);
    ui.label(format!("C/P Ratio: {:.2}", res.c_p_ratio));
    ui.label(format!("L10 Life: {:.2} × 10⁶ rev", res.l10_millions_rev));
    ui.label(format!("L10 Life: {:.0} hours", res.l10_hours));
    ui.label(format!("Required C for target: {:.1} kN", res.required_c_for_target_kn));
    ui.label(format!("Exponent p: {:.3}", res.exponent_p));
}
