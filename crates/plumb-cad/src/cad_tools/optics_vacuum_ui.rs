//! Vacuum Flange, Optical Breadboard Plate, Micrometer Linear Stage, Optics Mount
//! & Vacuum Conductance Calculator UI tabs (v1.22.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_vacuum_conductance, generate_linear_stage, generate_optical_plate,
    generate_optics_mount, generate_vacuum_flange,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_vacuum_flange_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an ISO-KF / ConFlat vacuum flange with sealing lip.");
    ui.add(
        egui::Slider::new(&mut tool.vacuum_flange_params.bore_diameter, 0.05..=1.2)
            .text("Bore Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_flange_params.outer_diameter, 0.12..=1.8)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_flange_params.flange_thickness, 0.02..=0.25)
            .text("Flange Thick (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_flange_params.bolt_count, 4..=20).text("Bolt Count"),
    );
    if ui.button("Generate Vacuum Flange").clicked() {
        let mesh = generate_vacuum_flange(&tool.vacuum_flange_params);
        spawn_cad_mesh(state, "Vacuum_Flange", mesh, "Generated Vacuum Flange");
    }
}

pub(super) fn draw_optical_plate_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an optical breadboard mounting plate with tapped boss grid.");
    ui.add(egui::Slider::new(&mut tool.optical_plate_params.width, 0.2..=2.5).text("Width (m)"));
    ui.add(egui::Slider::new(&mut tool.optical_plate_params.depth, 0.2..=2.5).text("Depth (m)"));
    ui.add(
        egui::Slider::new(&mut tool.optical_plate_params.thickness, 0.02..=0.3)
            .text("Thickness (m)"),
    );
    ui.add(egui::Slider::new(&mut tool.optical_plate_params.grid_cols, 2..=12).text("Cols"));
    ui.add(egui::Slider::new(&mut tool.optical_plate_params.grid_rows, 2..=12).text("Rows"));
    if ui.button("Generate Optical Plate").clicked() {
        let mesh = generate_optical_plate(&tool.optical_plate_params);
        spawn_cad_mesh(state, "Optical_Breadboard", mesh, "Generated Optical Breadboard Plate");
    }
}

pub(super) fn draw_linear_stage_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a micrometer-driven linear optical translation stage.");
    ui.add(
        egui::Slider::new(&mut tool.linear_stage_params.platform_size, 0.2..=1.5)
            .text("Platform Size (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_stage_params.base_height, 0.06..=0.5)
            .text("Stage Height (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_stage_params.carriage_offset, -0.25..=0.25)
            .text("Travel Offset (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.linear_stage_params.micrometer_length, 0.1..=0.9)
            .text("Micrometer Len (m)"),
    );
    if ui.button("Generate Linear Stage").clicked() {
        let mesh = generate_linear_stage(&tool.linear_stage_params);
        spawn_cad_mesh(state, "Linear_Stage", mesh, "Generated Micrometer Linear Stage");
    }
}

pub(super) fn draw_optics_mount_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a ring lens/mirror optics mount with vertical post.");
    ui.add(
        egui::Slider::new(&mut tool.optics_mount_params.clear_aperture_diameter, 0.06..=1.0)
            .text("Aperture Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.optics_mount_params.outer_diameter, 0.10..=1.4)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.optics_mount_params.thickness, 0.03..=0.3)
            .text("Ring Thick (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.optics_mount_params.post_height, 0.08..=1.0)
            .text("Post Height (m)"),
    );
    if ui.button("Generate Optics Mount").clicked() {
        let mesh = generate_optics_mount(&tool.optics_mount_params);
        spawn_cad_mesh(state, "Optics_Mount", mesh, "Generated Optical Ring Mount");
    }
}

pub(super) fn draw_vacuum_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Molecular Vacuum Tube Conductance & Effective Pumping Speed Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.vacuum_calc_input.tube_diameter_mm, 5.0..=300.0)
            .text("Tube ID (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_calc_input.tube_length_mm, 20.0..=3000.0)
            .text("Tube Length (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_calc_input.pump_speed_l_s, 1.0..=2000.0)
            .text("Pump Speed S (L/s)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.vacuum_calc_input.gas_temperature_k, 150.0..=500.0)
            .text("Gas Temp T (K)"),
    );
    ui.separator();
    let res = compute_vacuum_conductance(&tool.vacuum_calc_input);
    ui.label(format!("Aperture Conductance: {:.2} L/s", res.aperture_conductance_l_s));
    ui.label(format!("Total Tube Conductance: {:.2} L/s", res.tube_conductance_l_s));
    ui.label(format!("Effective Pump Speed: {:.2} L/s", res.effective_pump_speed_l_s));
    ui.label(format!("Pumping Efficiency: {:.1}%", res.pumping_efficiency_pct));
}
