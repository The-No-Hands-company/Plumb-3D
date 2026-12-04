//! Helical Compression Spring, Snap Retaining Ring, Splined Shaft & Spring Rate UI tabs (v1.13.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_spring_rate, generate_compression_spring, generate_retaining_ring,
    generate_spline_shaft,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_compression_spring_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 3D helical compression spring with flattened end coils.");
    ui.add(
        egui::Slider::new(&mut tool.compression_spring_params.mean_diameter, 0.05..=2.0)
            .text("Mean Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.compression_spring_params.wire_diameter, 0.005..=0.25)
            .text("Wire Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.compression_spring_params.active_coils, 2.0..=24.0)
            .text("Active Coils"),
    );
    ui.add(
        egui::Slider::new(&mut tool.compression_spring_params.free_height, 0.1..=4.0)
            .text("Free Height (m)"),
    );
    if ui.button("Generate Compression Spring").clicked() {
        let mesh = generate_compression_spring(&tool.compression_spring_params);
        spawn_cad_mesh(state, "Compression_Spring", mesh, "Generated Compression Spring");
    }
}

pub(super) fn draw_retaining_ring_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a DIN-style C-shaped snap retaining ring (circlip).");
    ui.add(
        egui::Slider::new(&mut tool.retaining_ring_params.inner_diameter, 0.04..=2.0)
            .text("Inner Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.retaining_ring_params.outer_diameter, 0.06..=2.5)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.retaining_ring_params.thickness, 0.004..=0.2)
            .text("Thickness (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.retaining_ring_params.gap_angle_deg, 10.0..=75.0)
            .text("Gap Angle (°)"),
    );
    if ui.button("Generate Retaining Ring").clicked() {
        let mesh = generate_retaining_ring(&tool.retaining_ring_params);
        spawn_cad_mesh(state, "Retaining_Ring", mesh, "Generated Retaining Ring (Circlip)");
    }
}

pub(super) fn draw_spline_shaft_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a multi-tooth splined drive shaft.");
    ui.add(
        egui::Slider::new(&mut tool.spline_shaft_params.num_splines, 4..=24).text("Splines"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spline_shaft_params.major_diameter, 0.05..=1.5)
            .text("Major Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spline_shaft_params.minor_diameter, 0.03..=1.4)
            .text("Minor Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spline_shaft_params.length, 0.1..=4.0).text("Length (m)"),
    );
    if ui.button("Generate Splined Shaft").clicked() {
        let mesh = generate_spline_shaft(&tool.spline_shaft_params);
        spawn_cad_mesh(state, "Splined_Shaft", mesh, "Generated Splined Drive Shaft");
    }
}

pub(super) fn draw_spring_rate_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Helical Compression Spring Rate & Wahl Shear Stress Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.spring_rate_input.mean_diameter_mm, 4.0..=200.0)
            .text("Mean Dia D (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spring_rate_input.wire_diameter_mm, 0.5..=25.0)
            .text("Wire Dia d (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spring_rate_input.active_coils, 2.0..=30.0)
            .text("Active Coils n_a"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spring_rate_input.shear_modulus_mpa, 20_000.0..=100_000.0)
            .text("Shear Modulus G (MPa)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.spring_rate_input.working_load_n, 5.0..=5000.0)
            .text("Working Load F (N)"),
    );
    ui.separator();
    let res = compute_spring_rate(&tool.spring_rate_input);
    ui.label(format!("Spring Index (C = D/d): {:.2}", res.spring_index));
    ui.label(format!("Wahl Factor (K_w): {:.3}", res.wahl_factor));
    ui.label(format!("Spring Rate (k): {:.2} N/mm", res.spring_rate_n_per_mm));
    ui.label(format!("Deflection at Load: {:.2} mm", res.deflection_mm));
    ui.label(format!("Max Shear Stress: {:.1} MPa", res.max_shear_stress_mpa));
    ui.label(format!("Solid Height: {:.2} mm", res.solid_height_mm));
}
