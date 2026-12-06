//! Ball Screw, Linear Guide Carriage, Idler Tensioner Bracket, Cycloidal Pin-Wheel
//! & Lead/Ball Screw Mechanics Calculator UI tabs (v1.20.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_lead_screw_mechanics, generate_ball_screw, generate_cycloidal_pinwheel,
    generate_idler_bracket, generate_linear_carriage,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_ball_screw_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a grooved ball screw shaft and flanged nut assembly.");
    ui.add(
        egui::Slider::new(&mut tool.ball_screw_params.screw_diameter, 0.04..=0.8)
            .text("Screw Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.ball_screw_params.screw_length, 0.2..=4.0)
            .text("Screw Length (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.ball_screw_params.lead_pitch, 0.015..=0.2)
            .text("Lead Pitch (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.ball_screw_params.nut_outer_diameter, 0.08..=1.2)
            .text("Nut Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.ball_screw_params.flange_diameter, 0.12..=1.6)
            .text("Flange Dia (m)"),
    );
    if ui.button("Generate Ball Screw").clicked() {
        let mesh = generate_ball_screw(&tool.ball_screw_params);
        spawn_cad_mesh(state, "Ball_Screw_Assembly", mesh, "Generated Ball Screw & Nut");
    }
}

pub(super) fn draw_linear_carriage_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an MGN/HGH-style linear guide carriage block.");
    ui.add(
        egui::Slider::new(&mut tool.linear_carriage_params.length, 0.15..=2.0).text("Length (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_carriage_params.width, 0.12..=1.6).text("Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_carriage_params.height, 0.08..=1.0).text("Height (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_carriage_params.rail_slot_width, 0.04..=0.8)
            .text("Rail Slot W (m)"),
    );
    if ui.button("Generate Linear Carriage").clicked() {
        let mesh = generate_linear_carriage(&tool.linear_carriage_params);
        spawn_cad_mesh(state, "Linear_Carriage", mesh, "Generated Linear Guide Carriage");
    }
}

pub(super) fn draw_idler_bracket_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a U-bracket timing belt tensioner with flanged idler pulley.");
    ui.add(
        egui::Slider::new(&mut tool.idler_bracket_params.pulley_diameter, 0.08..=1.2)
            .text("Pulley Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.idler_bracket_params.pulley_width, 0.04..=0.6)
            .text("Pulley Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.idler_bracket_params.bracket_length, 0.15..=2.0)
            .text("Bracket Len (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.idler_bracket_params.wall_thickness, 0.01..=0.15)
            .text("Wall Thick (m)"),
    );
    if ui.button("Generate Idler Bracket").clicked() {
        let mesh = generate_idler_bracket(&tool.idler_bracket_params);
        spawn_cad_mesh(state, "Idler_Bracket", mesh, "Generated Idler Tensioner Bracket");
    }
}

pub(super) fn draw_cycloidal_pinwheel_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a cycloidal reducer outer pin-wheel housing ring.");
    ui.add(
        egui::Slider::new(&mut tool.cycloidal_pinwheel_params.pin_count, 6..=36).text("Pin Count"),
    );
    ui.add(
        egui::Slider::new(&mut tool.cycloidal_pinwheel_params.pitch_circle_diameter, 0.15..=2.0)
            .text("Pin PCD (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.cycloidal_pinwheel_params.outer_diameter, 0.2..=2.5)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.cycloidal_pinwheel_params.pin_diameter, 0.01..=0.2)
            .text("Pin Dia (m)"),
    );
    if ui.button("Generate Cycloidal Pin-Wheel").clicked() {
        let mesh = generate_cycloidal_pinwheel(&tool.cycloidal_pinwheel_params);
        spawn_cad_mesh(
            state,
            "Cycloidal_PinWheel",
            mesh,
            "Generated Cycloidal Pin-Wheel Housing",
        );
    }
}

pub(super) fn draw_lead_screw_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Lead / Ball Screw Torque, Buckling & Critical Speed Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.root_diameter_mm, 4.0..=80.0)
            .text("Root Dia d (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.lead_mm, 1.0..=50.0)
            .text("Lead p (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.unsupported_length_mm, 50.0..=3000.0)
            .text("Unsupported L (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.axial_load_n, 50.0..=50_000.0)
            .text("Axial Load F (N)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.efficiency, 0.25..=0.98)
            .text("Efficiency η"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.rpm, 10.0..=4000.0).text("Speed (RPM)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.lead_screw_calc_input.end_fixity_factor, 0.25..=4.0)
            .text("End Fixity C"),
    );
    ui.separator();
    let res = compute_lead_screw_mechanics(&tool.lead_screw_calc_input);
    ui.label(format!("Driving Torque: {:.3} N·m", res.driving_torque_nm));
    ui.label(format!("Mechanical Power: {:.1} W", res.mechanical_power_w));
    ui.label(format!("Linear Feed Speed: {:.1} mm/s", res.linear_speed_mm_s));
    ui.label(format!("Euler Buckling Limit: {:.2} kN", res.critical_buckling_kn));
    ui.label(format!("Critical Speed Nc: {:.0} RPM", res.critical_speed_rpm));
}
