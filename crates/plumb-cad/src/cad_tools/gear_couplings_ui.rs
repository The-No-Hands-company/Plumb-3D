//! Internal Ring Gear, Ratchet Wheel, Jaw Coupling, Step Pulley & Gear Mesh UI tabs (v1.15.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_involute_gear_mesh, generate_internal_ring_gear, generate_jaw_coupling_half,
    generate_ratchet_wheel, generate_step_pulley,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_internal_ring_gear_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an internal (annular) ring gear for planetary gearsets.");
    ui.add(egui::Slider::new(&mut tool.internal_ring_gear_params.module_size, 0.005..=0.10).text("Module (m)  match planet/sun"));
    ui.add(egui::Slider::new(&mut tool.internal_ring_gear_params.tooth_count, 12..=200).text("Internal Teeth"));
    ui.add(egui::Slider::new(&mut tool.internal_ring_gear_params.face_width_m, 0.005..=0.30).text("Face Width (m)"));
    ui.add(egui::Slider::new(&mut tool.internal_ring_gear_params.wall_thickness_m, 0.003..=0.080).text("Wall Thickness (m)"));
    if ui.button("Generate Ring Gear").clicked() {
        let mesh = generate_internal_ring_gear(&tool.internal_ring_gear_params);
        spawn_cad_mesh(state, "Internal_Ring_Gear", mesh, "Generated Internal (Annular) Ring Gear");
    }
}

pub(super) fn draw_ratchet_wheel_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a ratchet wheel with steep advance faces and gradual release ramps.");
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.module_size, 0.005..=0.15).text("Module (m)"));
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.tooth_count, 8..=72).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.face_width_m, 0.005..=0.10).text("Face Width (m)"));
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.bore_diameter_m, 0.004..=0.080).text("Bore Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.hub_diameter_m, 0.008..=0.120).text("Hub Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.ratchet_wheel_params.hub_height_m, 0.0..=0.040).text("Hub Height (m)"));
    if ui.button("Generate Ratchet Wheel").clicked() {
        let mesh = generate_ratchet_wheel(&tool.ratchet_wheel_params);
        spawn_cad_mesh(state, "Ratchet_Wheel", mesh, "Generated Ratchet Wheel");
    }
}

pub(super) fn draw_jaw_coupling_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate one half of a jaw/spider coupling. Generate two halves and add a spider elastomer between them.");
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.jaw_count, 3..=6).text("Jaw Count (3 or 6)"));
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.jaw_radius_m, 0.010..=0.15).text("Jaw Outer Radius (m)"));
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.hub_radius_m, 0.005..=0.10).text("Hub Radius (m)"));
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.bore_diameter_m, 0.004..=0.080).text("Bore Dia (m)"));
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.jaw_height_m, 0.005..=0.080).text("Jaw Height (m)"));
    ui.add(egui::Slider::new(&mut tool.jaw_coupling_params.hub_height_m, 0.005..=0.120).text("Hub Height (m)"));
    if ui.button("Generate Jaw Coupling Half").clicked() {
        let mesh = generate_jaw_coupling_half(&tool.jaw_coupling_params);
        spawn_cad_mesh(state, "Jaw_Coupling_Half", mesh, "Generated Jaw Coupling Half");
    }
}

pub(super) fn draw_step_pulley_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 3-step flat belt pulley for variable speed selection (e.g., lathe, drill press).");
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step1_radius_m, 0.020..=0.30).text("Step 1 Radius (m)  largest"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step1_width_m, 0.010..=0.08).text("Step 1 Width (m)"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step2_radius_m, 0.015..=0.25).text("Step 2 Radius (m)"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step2_width_m, 0.010..=0.08).text("Step 2 Width (m)"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step3_radius_m, 0.010..=0.20).text("Step 3 Radius (m)  smallest"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.step3_width_m, 0.010..=0.08).text("Step 3 Width (m)"));
    ui.add(egui::Slider::new(&mut tool.step_pulley_params.bore_diameter_m, 0.004..=0.060).text("Bore Dia (m)"));
    if ui.button("Generate Step Pulley").clicked() {
        let mesh = generate_step_pulley(&tool.step_pulley_params);
        spawn_cad_mesh(state, "Step_Pulley", mesh, "Generated 3-Step Belt Pulley");
    }
}

pub(super) fn draw_gear_mesh_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("ISO 21771 Involute Spur Gear Mesh Calculator:");
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.module_mm, 0.5..=25.0).text("Module (mm)"));
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.pressure_angle_deg, 14.5..=25.0).text("Pressure Angle (°)"));
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.teeth_1, 5..=200).text("Teeth — Driver z1"));
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.teeth_2, 5..=200).text("Teeth — Driven z2"));
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.profile_shift_1, -0.5..=0.8).text("Profile Shift x1"));
    ui.add(egui::Slider::new(&mut tool.involute_mesh_params.profile_shift_2, -0.5..=0.8).text("Profile Shift x2"));
    ui.separator();
    let res = compute_involute_gear_mesh(&tool.involute_mesh_params);
    ui.label(format!("Gear Ratio: {:.3}:1", res.gear_ratio));
    ui.label(format!("Pitch Ø  z1: {:.2} mm   z2: {:.2} mm", res.pitch_diameter_1_mm, res.pitch_diameter_2_mm));
    ui.label(format!("Addendum  z1: {:.3} mm   z2: {:.3} mm", res.addendum_1_mm, res.addendum_2_mm));
    ui.label(format!("Centre Distance  std: {:.3} mm   working: {:.3} mm", res.standard_center_distance_mm, res.working_center_distance_mm));
    let cr_color = if res.contact_ratio >= 1.2 { egui::Color32::GREEN } else { egui::Color32::RED };
    ui.colored_label(cr_color, format!("Contact Ratio εα: {:.3}  (≥ 1.2 for smooth mesh)", res.contact_ratio));
    if res.undercut_risk_1 {
        ui.colored_label(egui::Color32::YELLOW, format!("⚠ Undercut risk: z1 ({}) < z_min ({:.1})", tool.involute_mesh_params.teeth_1, res.z_min_no_undercut));
    }
    if res.undercut_risk_2 {
        ui.colored_label(egui::Color32::YELLOW, format!("⚠ Undercut risk: z2 ({}) < z_min ({:.1})", tool.involute_mesh_params.teeth_2, res.z_min_no_undercut));
    }
    if !res.undercut_risk_1 && !res.undercut_risk_2 {
        ui.colored_label(egui::Color32::GREEN, "No undercutting risk.");
    }
}
