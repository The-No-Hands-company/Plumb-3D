//! Pneumatic Cylinder, Hose Barb Fitting, Machinist V-Block, Thumb-Screw
//! & Pneumatic Cylinder Calculator UI tabs (v1.23.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_pneumatic_cylinder, generate_hose_barb, generate_pneumatic_cylinder,
    generate_thumb_screw, generate_v_block,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_pneumatic_cylinder_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate an ISO 15552 tie-rod pneumatic cylinder assembly.");
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_cyl_params.bore_diameter, 0.1..=1.2)
            .text("Bore Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_cyl_params.stroke_length, 0.15..=3.0)
            .text("Stroke Len (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_cyl_params.rod_diameter, 0.03..=0.4)
            .text("Rod Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_cyl_params.rod_extension, 0.02..=2.0)
            .text("Rod Ext (m)"),
    );
    if ui.button("Generate Pneumatic Cylinder").clicked() {
        let mesh = generate_pneumatic_cylinder(&tool.pneumatic_cyl_params);
        spawn_cad_mesh(
            state,
            "Pneumatic_Cylinder",
            mesh,
            "Generated ISO 15552 Pneumatic Cylinder",
        );
    }
}

pub(super) fn draw_hose_barb_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a hex-wrench barbed pneumatic hose fitting.");
    ui.add(
        egui::Slider::new(&mut tool.hose_barb_params.barb_outer_diameter, 0.04..=0.6)
            .text("Barb Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.hose_barb_params.hex_width, 0.08..=0.9).text("Hex Width (m)"),
    );
    ui.add(egui::Slider::new(&mut tool.hose_barb_params.barb_count, 1..=6).text("Barb Ridges"));
    ui.add(
        egui::Slider::new(&mut tool.hose_barb_params.barb_length, 0.1..=1.2).text("Barb Len (m)"),
    );
    if ui.button("Generate Hose Barb").clicked() {
        let mesh = generate_hose_barb(&tool.hose_barb_params);
        spawn_cad_mesh(state, "Hose_Barb_Fitting", mesh, "Generated Hose Barb Fitting");
    }
}

pub(super) fn draw_v_block_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 90° V-groove precision machinist clamping block.");
    ui.add(egui::Slider::new(&mut tool.v_block_params.width, 0.15..=1.5).text("Width (m)"));
    ui.add(egui::Slider::new(&mut tool.v_block_params.height, 0.12..=1.2).text("Height (m)"));
    ui.add(egui::Slider::new(&mut tool.v_block_params.length, 0.15..=2.0).text("Length (m)"));
    ui.add(egui::Slider::new(&mut tool.v_block_params.v_depth, 0.04..=0.6).text("V-Depth (m)"));
    if ui.button("Generate V-Block").clicked() {
        let mesh = generate_v_block(&tool.v_block_params);
        spawn_cad_mesh(state, "Machinist_V_Block", mesh, "Generated Machinist V-Block");
    }
}

pub(super) fn draw_thumb_screw_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a fluted/knurled grip thumb-screw.");
    ui.add(
        egui::Slider::new(&mut tool.thumb_screw_params.head_diameter, 0.1..=1.0)
            .text("Head Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.thumb_screw_params.head_height, 0.04..=0.5)
            .text("Head Height (m)"),
    );
    ui.add(egui::Slider::new(&mut tool.thumb_screw_params.flute_count, 6..=28).text("Flutes"));
    ui.add(
        egui::Slider::new(&mut tool.thumb_screw_params.shaft_length, 0.1..=1.5)
            .text("Shaft Len (m)"),
    );
    if ui.button("Generate Thumb-Screw").clicked() {
        let mesh = generate_thumb_screw(&tool.thumb_screw_params);
        spawn_cad_mesh(state, "Knurled_Thumb_Screw", mesh, "Generated Knurled Thumb-Screw");
    }
}

pub(super) fn draw_pneumatic_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Pneumatic Cylinder Force & Air Consumption Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_calc_input.bore_diameter_mm, 8.0..=320.0)
            .text("Bore Dia (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_calc_input.rod_diameter_mm, 4.0..=120.0)
            .text("Rod Dia (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_calc_input.stroke_mm, 10.0..=2000.0)
            .text("Stroke (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_calc_input.pressure_bar, 1.0..=12.0)
            .text("Pressure (bar)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.pneumatic_calc_input.cycles_per_min, 1.0..=120.0)
            .text("Cycles / min"),
    );
    ui.separator();
    let res = compute_pneumatic_cylinder(&tool.pneumatic_calc_input);
    ui.label(format!("Push Force: {:.1} N", res.push_force_n));
    ui.label(format!("Pull (Retract) Force: {:.1} N", res.pull_force_n));
    ui.label(format!("Air Consumption: {:.1} NL/min", res.air_consumption_nl_min));
}
