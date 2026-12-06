//! Butterfly Valve, Plate-Fin Heat Exchanger, Centrifugal Impeller,
//! Dovetail Optical Slide, and Darcy-Weisbach Pipe Flow Calculator UI tabs (v1.19.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_pipe_flow_loss, generate_centrifugal_impeller, generate_dovetail_slide,
    generate_fin_stack, generate_valve_butterfly,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_butterfly_valve_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a wafer butterfly valve body, rotatable disc, and stem.");
    ui.add(
        egui::Slider::new(&mut tool.butterfly_valve_params.bore_diameter, 0.08..=1.5)
            .text("Bore Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.butterfly_valve_params.outer_diameter, 0.12..=2.0)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.butterfly_valve_params.body_length, 0.06..=0.8)
            .text("Body Length (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.butterfly_valve_params.disc_angle_deg, 0.0..=90.0)
            .text("Disc Angle (°)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.butterfly_valve_params.stem_diameter, 0.015..=0.2)
            .text("Stem Dia (m)"),
    );
    if ui.button("Generate Butterfly Valve").clicked() {
        let mesh = generate_valve_butterfly(&tool.butterfly_valve_params);
        spawn_cad_mesh(state, "Butterfly_Valve", mesh, "Generated Butterfly Valve");
    }
}

pub(super) fn draw_fin_stack_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a stacked plate-fin heat exchanger core with twin tie-tubes.");
    ui.add(egui::Slider::new(&mut tool.fin_stack_params.fin_count, 2..=36).text("Fin Count"));
    ui.add(
        egui::Slider::new(&mut tool.fin_stack_params.fin_width, 0.1..=2.0).text("Fin Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.fin_stack_params.fin_depth, 0.1..=2.0).text("Fin Depth (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.fin_stack_params.fin_thickness, 0.004..=0.06)
            .text("Fin Thick (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.fin_stack_params.fin_pitch, 0.015..=0.25).text("Fin Pitch (m)"),
    );
    if ui.button("Generate Fin-Stack Core").clicked() {
        let mesh = generate_fin_stack(&tool.fin_stack_params);
        spawn_cad_mesh(
            state,
            "Heat_Exchanger_Fins",
            mesh,
            "Generated Plate-Fin Heat Exchanger Core",
        );
    }
}

pub(super) fn draw_centrifugal_impeller_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a centrifugal impeller rotor wheel with swept radial vanes.");
    ui.add(
        egui::Slider::new(&mut tool.impeller_params.blade_count, 3..=18).text("Blades"),
    );
    ui.add(
        egui::Slider::new(&mut tool.impeller_params.outer_diameter, 0.2..=2.5)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.impeller_params.hub_diameter, 0.06..=0.9).text("Hub Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.impeller_params.blade_height, 0.04..=0.6)
            .text("Blade Height (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.impeller_params.twist_deg, -55.0..=55.0)
            .text("Sweep Twist (°)"),
    );
    if ui.button("Generate Centrifugal Impeller").clicked() {
        let mesh = generate_centrifugal_impeller(&tool.impeller_params);
        spawn_cad_mesh(
            state,
            "Centrifugal_Impeller",
            mesh,
            "Generated Centrifugal Impeller Rotor",
        );
    }
}

pub(super) fn draw_dovetail_slide_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a precision trapezoidal dovetail optical/linear stage slide.");
    ui.add(
        egui::Slider::new(&mut tool.dovetail_slide_params.length, 0.1..=3.0).text("Length (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.dovetail_slide_params.base_width, 0.1..=1.5)
            .text("Base Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.dovetail_slide_params.dovetail_top_width, 0.08..=1.2)
            .text("Top Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.dovetail_slide_params.height, 0.04..=0.6).text("Height (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.dovetail_slide_params.dovetail_angle_deg, 40.0..=70.0)
            .text("Dovetail Angle (°)"),
    );
    if ui.button("Generate Dovetail Slide").clicked() {
        let mesh = generate_dovetail_slide(&tool.dovetail_slide_params);
        spawn_cad_mesh(
            state,
            "Dovetail_Slide",
            mesh,
            "Generated Precision Dovetail Slide",
        );
    }
}

pub(super) fn draw_pipe_flow_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Darcy-Weisbach Pipe Pressure Drop & Reynolds Number Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.pipe_diameter_mm, 4.0..=500.0)
            .text("Inner Dia D (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.pipe_length_m, 0.5..=200.0)
            .text("Pipe Length L (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.roughness_mm, 0.001..=2.0)
            .text("Roughness ε (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.volumetric_flow_lpm, 0.5..=2000.0)
            .text("Flow Rate Q (L/min)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.density_kg_m3, 500.0..=1600.0)
            .text("Density ρ (kg/m³)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pipe_flow_input.viscosity_mpa_s, 0.2..=100.0)
            .text("Viscosity μ (mPa·s)"),
    );
    ui.separator();
    let res = compute_pipe_flow_loss(&tool.pipe_flow_input);
    ui.label(format!("Mean Velocity: {:.3} m/s", res.velocity_m_s));
    ui.label(format!("Reynolds Number: {:.0}", res.reynolds_number));
    ui.label(format!("Flow Regime: {}", res.regime.label()));
    ui.label(format!("Darcy Friction Factor f: {:.4}", res.friction_factor));
    ui.label(format!("Pressure Drop ΔP: {:.3} kPa", res.pressure_drop_kpa));
    ui.label(format!("Head Loss h_f: {:.3} m", res.head_loss_m));
}
