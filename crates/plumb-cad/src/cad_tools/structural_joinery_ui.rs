//! Slotted Angle Gusset, 2U Rack-Mount Ear, T-Slot Hammer Nut, Split Tube Clamp
//! & Press-Brake Sheet-Metal Bending Calculator UI tabs (v1.21.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_sheet_bending, generate_angle_gusset, generate_rack_ear, generate_split_tube_clamp,
    generate_tslot_nut,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_angle_gusset_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 90° structural corner gusset with twin stiffening ribs.");
    ui.add(
        egui::Slider::new(&mut tool.angle_gusset_params.leg_length, 0.1..=2.0)
            .text("Leg Length (m)"),
    );
    ui.add(egui::Slider::new(&mut tool.angle_gusset_params.width, 0.08..=1.5).text("Width (m)"));
    ui.add(
        egui::Slider::new(&mut tool.angle_gusset_params.plate_thickness, 0.01..=0.2)
            .text("Plate Thick (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.angle_gusset_params.rib_thickness, 0.008..=0.15)
            .text("Rib Thick (m)"),
    );
    if ui.button("Generate Angle Gusset").clicked() {
        let mesh = generate_angle_gusset(&tool.angle_gusset_params);
        spawn_cad_mesh(state, "Angle_Gusset", mesh, "Generated Structural Angle Gusset");
    }
}

pub(super) fn draw_rack_ear_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a folded 90° sheet-metal rack-mount ear bracket.");
    ui.add(egui::Slider::new(&mut tool.rack_ear_params.height, 0.15..=2.0).text("Height (m)"));
    ui.add(
        egui::Slider::new(&mut tool.rack_ear_params.front_flange_width, 0.08..=0.8)
            .text("Flange Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.rack_ear_params.side_depth, 0.08..=1.2).text("Side Depth (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.rack_ear_params.thickness, 0.006..=0.08).text("Thickness (m)"),
    );
    if ui.button("Generate Rack Ear").clicked() {
        let mesh = generate_rack_ear(&tool.rack_ear_params);
        spawn_cad_mesh(state, "Rack_Mount_Ear", mesh, "Generated 2U Rack-Mount Ear");
    }
}

pub(super) fn draw_tslot_nut_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a drop-in T-slot hammer-head anchor nut.");
    ui.add(
        egui::Slider::new(&mut tool.tslot_nut_params.base_width, 0.06..=0.8).text("Base Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.tslot_nut_params.base_length, 0.08..=1.2)
            .text("Base Length (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.tslot_nut_params.base_height, 0.02..=0.3)
            .text("Base Height (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.tslot_nut_params.neck_width, 0.02..=0.4).text("Neck Width (m)"),
    );
    if ui.button("Generate T-Slot Nut").clicked() {
        let mesh = generate_tslot_nut(&tool.tslot_nut_params);
        spawn_cad_mesh(state, "TSlot_Hammer_Nut", mesh, "Generated T-Slot Hammer Nut");
    }
}

pub(super) fn draw_split_tube_clamp_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a 2-piece split clamping tube collar with bolt ears.");
    ui.add(
        egui::Slider::new(&mut tool.split_tube_clamp_params.bore_diameter, 0.08..=1.5)
            .text("Bore Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.split_tube_clamp_params.outer_diameter, 0.12..=2.0)
            .text("Outer Dia (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.split_tube_clamp_params.width, 0.04..=0.8).text("Width (m)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.split_tube_clamp_params.split_gap, 0.005..=0.1)
            .text("Split Gap (m)"),
    );
    if ui.button("Generate Split Tube Clamp").clicked() {
        let mesh = generate_split_tube_clamp(&tool.split_tube_clamp_params);
        spawn_cad_mesh(
            state,
            "Split_Tube_Clamp",
            mesh,
            "Generated 2-Piece Split Tube Clamp",
        );
    }
}

pub(super) fn draw_sheet_bending_calc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Press-Brake Sheet-Metal Bend Allowance & Air-Bending Tonnage Calculator:");
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.thickness_mm, 0.4..=20.0)
            .text("Thickness t (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.inside_radius_mm, 0.2..=30.0)
            .text("Inside Radius R (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.bend_angle_deg, 15.0..=165.0)
            .text("Bend Angle (°)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.k_factor, 0.20..=0.50).text("K-Factor"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.leg_a_mm, 5.0..=500.0)
            .text("Leg A (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.leg_b_mm, 5.0..=500.0)
            .text("Leg B (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.bend_length_mm, 20.0..=3000.0)
            .text("Bend Length (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.v_die_opening_mm, 4.0..=160.0)
            .text("V-Die Opening (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.sheet_bending_calc_input.uts_mpa, 150.0..=1200.0)
            .text("Material UTS (MPa)"),
    );
    ui.separator();
    let res = compute_sheet_bending(&tool.sheet_bending_calc_input);
    ui.label(format!("Bend Allowance (BA): {:.2} mm", res.bend_allowance_mm));
    ui.label(format!("Bend Deduction (BD): {:.2} mm", res.bend_deduction_mm));
    ui.label(format!("Flat Blank Length: {:.2} mm", res.flat_blank_length_mm));
    ui.label(format!("Force per Meter: {:.1} kN/m", res.tonnage_per_meter_kn));
    ui.label(format!("Total Press Force: {:.1} kN ({:.1} tf)", res.total_tonnage_kn, res.total_tonnage_kn / 9.80665));
}
