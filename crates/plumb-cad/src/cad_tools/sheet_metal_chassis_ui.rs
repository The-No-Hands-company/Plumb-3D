//! Sheet-Metal Flanged Bracket, DIN-35 Rail Clip, Slotted C-Channel Strut,
//! Structural Gusset Plate & Press-Brake Tonnage Calculator UI tabs (v1.25.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    compute_press_brake_tonnage, generate_din_rail_clip, generate_flanged_bracket,
    generate_gusset_plate, generate_slotted_channel,
};

use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_flanged_bracket_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a bent 90° sheet-metal bracket with stiffening side ribs.");
    ui.horizontal(|ui| {
        ui.label("Base Len:");
        ui.add(egui::DragValue::new(&mut tool.flanged_bracket_params.base_length).speed(0.5).range(10.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Vert Height:");
        ui.add(egui::DragValue::new(&mut tool.flanged_bracket_params.vertical_height).speed(0.5).range(10.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.flanged_bracket_params.width).speed(0.5).range(8.0..=400.0));
    });
    ui.horizontal(|ui| {
        ui.label("Thickness:");
        ui.add(egui::DragValue::new(&mut tool.flanged_bracket_params.thickness).speed(0.1).range(0.5..=25.0));
    });
    if ui.button("Generate Flanged Bracket").clicked() {
        let mesh = generate_flanged_bracket(&tool.flanged_bracket_params);
        spawn_cad_mesh(state, "Flanged_Bracket", mesh, "Generated Flanged Sheet-Metal Bracket");
    }
}

pub(super) fn draw_din_rail_clip_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a snap-on DIN-35 enclosure rail mounting clip.");
    ui.horizontal(|ui| {
        ui.label("Clip Width:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_clip_params.clip_width).speed(0.25).range(5.0..=120.0));
    });
    ui.horizontal(|ui| {
        ui.label("Body Len:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_clip_params.body_length).speed(0.5).range(25.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Rail Slot:");
        ui.add(egui::DragValue::new(&mut tool.din_rail_clip_params.rail_slot_width).speed(0.2).range(15.0..=100.0));
    });
    if ui.button("Generate DIN Rail Clip").clicked() {
        let mesh = generate_din_rail_clip(&tool.din_rail_clip_params);
        spawn_cad_mesh(state, "DIN_Rail_Clip", mesh, "Generated DIN-35 Rail Clip");
    }
}

pub(super) fn draw_slotted_channel_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a Unistrut-style slotted C-channel framing strut.");
    ui.horizontal(|ui| {
        ui.label("Width:");
        ui.add(egui::DragValue::new(&mut tool.slotted_channel_params.width).speed(0.5).range(10.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Height:");
        ui.add(egui::DragValue::new(&mut tool.slotted_channel_params.height).speed(0.5).range(10.0..=200.0));
    });
    ui.horizontal(|ui| {
        ui.label("Length:");
        ui.add(egui::DragValue::new(&mut tool.slotted_channel_params.length).speed(2.0).range(10.0..=2000.0));
    });
    ui.horizontal(|ui| {
        ui.label("Wall:");
        ui.add(egui::DragValue::new(&mut tool.slotted_channel_params.wall_thickness).speed(0.1).range(0.8..=20.0));
    });
    if ui.button("Generate Slotted Channel").clicked() {
        let mesh = generate_slotted_channel(&tool.slotted_channel_params);
        spawn_cad_mesh(state, "Slotted_Channel", mesh, "Generated Slotted C-Channel");
    }
}

pub(super) fn draw_gusset_plate_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    ui.label("Generate a chamfered L-corner structural gusset plate with bolt pads.");
    ui.horizontal(|ui| {
        ui.label("Leg Len:");
        ui.add(egui::DragValue::new(&mut tool.gusset_plate_params.leg_length).speed(0.5).range(15.0..=500.0));
    });
    ui.horizontal(|ui| {
        ui.label("Thickness:");
        ui.add(egui::DragValue::new(&mut tool.gusset_plate_params.thickness).speed(0.2).range(1.0..=40.0));
    });
    ui.horizontal(|ui| {
        ui.label("Tip Flat:");
        ui.add(egui::DragValue::new(&mut tool.gusset_plate_params.tip_flat).speed(0.25).range(4.0..=200.0));
    });
    if ui.button("Generate Gusset Plate").clicked() {
        let mesh = generate_gusset_plate(&tool.gusset_plate_params);
        spawn_cad_mesh(state, "Gusset_Plate", mesh, "Generated Structural Gusset Plate");
    }
}

pub(super) fn draw_press_brake_tonnage_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compute air-bending press-brake tonnage, inside radius & minimum flange.");
    ui.horizontal(|ui| {
        ui.label("Thickness (mm):");
        ui.add(egui::DragValue::new(&mut tool.press_brake_input.thickness_mm).speed(0.1).range(0.2..=30.0));
    });
    ui.horizontal(|ui| {
        ui.label("Bend Length (mm):");
        ui.add(egui::DragValue::new(&mut tool.press_brake_input.bend_length_mm).speed(5.0).range(1.0..=6000.0));
    });
    ui.horizontal(|ui| {
        ui.label("V-Die Opening (mm):");
        ui.add(egui::DragValue::new(&mut tool.press_brake_input.die_opening_mm).speed(0.5).range(2.0..=250.0));
    });
    ui.horizontal(|ui| {
        ui.label("Tensile UTS (MPa):");
        ui.add(egui::DragValue::new(&mut tool.press_brake_input.tensile_strength_mpa).speed(5.0).range(50.0..=1500.0));
    });

    let res = compute_press_brake_tonnage(&tool.press_brake_input);
    ui.separator();
    ui.label(format!("Bending Force: {:.1} kN ({:.2} US tons)", res.force_kn, res.force_us_tons));
    ui.label(format!("Inside Bend Radius: {:.2} mm", res.inside_radius_mm));
    ui.label(format!("Minimum Flange Length: {:.2} mm", res.min_flange_mm));
}
