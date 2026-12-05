//! UI tabs for fluid/pressure body generators (v1.18.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    generate_dished_end_cap, generate_pipe_reducer, generate_orifice_plate,
    generate_hydraulic_manifold, compute_thin_wall_vessel,
};
use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_dished_end_cap_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.dished_end_cap_params;
    egui::Grid::new("dished_cap_grid").num_columns(2).show(ui, |ui| {
        ui.label("Shell radius (m)");
        ui.add(egui::DragValue::new(&mut p.shell_radius_m).speed(0.005).range(0.010..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Wall thickness (m)");
        ui.add(egui::DragValue::new(&mut p.wall_thickness_m).speed(0.001).range(0.001..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Flange height (m)");
        ui.add(egui::DragValue::new(&mut p.flange_height_m).speed(0.001).range(0.0..=1.0).suffix(" m"));
        ui.end_row();
        ui.label("Dome rings");
        ui.add(egui::DragValue::new(&mut p.dome_rings).speed(1).range(4..=64));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(12..=256));
        ui.end_row();
    });
    ui.separator();
    ui.small("2:1 semi-ellipsoidal head. Dome height = shell radius ÷ 2.");
    if ui.button("Generate Dished End Cap").clicked() {
        let mesh = generate_dished_end_cap(p);
        spawn_cad_mesh(state, "DishedEndCap", mesh, "2:1 ellipsoidal end cap generated");
    }
}

pub(super) fn draw_pipe_reducer_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.pipe_reducer_params;
    egui::Grid::new("reducer_grid").num_columns(2).show(ui, |ui| {
        ui.label("Large OD (m)");
        ui.add(egui::DragValue::new(&mut p.large_od_m).speed(0.001).range(0.005..=2.0).suffix(" m"));
        ui.end_row();
        ui.label("Large wall (m)");
        ui.add(egui::DragValue::new(&mut p.large_wall_m).speed(0.001).range(0.001..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Small OD (m)");
        ui.add(egui::DragValue::new(&mut p.small_od_m).speed(0.001).range(0.003..=2.0).suffix(" m"));
        ui.end_row();
        ui.label("Small wall (m)");
        ui.add(egui::DragValue::new(&mut p.small_wall_m).speed(0.001).range(0.001..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Length (m)");
        ui.add(egui::DragValue::new(&mut p.length_m).speed(0.005).range(0.005..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(8..=256));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Pipe Reducer").clicked() {
        let mesh = generate_pipe_reducer(p);
        spawn_cad_mesh(state, "PipeReducer", mesh, "Concentric pipe reducer generated");
    }
}

pub(super) fn draw_orifice_plate_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.orifice_plate_params;
    egui::Grid::new("orifice_grid").num_columns(2).show(ui, |ui| {
        ui.label("Outer diameter (m)");
        ui.add(egui::DragValue::new(&mut p.outer_diameter_m).speed(0.005).range(0.010..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Plate thickness (m)");
        ui.add(egui::DragValue::new(&mut p.thickness_m).speed(0.001).range(0.001..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Orifice diameter (m)");
        ui.add(egui::DragValue::new(&mut p.orifice_diameter_m).speed(0.001).range(0.001..=4.0).suffix(" m"));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(8..=256));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Orifice Plate").clicked() {
        let mesh = generate_orifice_plate(p);
        spawn_cad_mesh(state, "OrificePlate", mesh, "Orifice plate generated");
    }
}

pub(super) fn draw_hydraulic_manifold_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.hydraulic_manifold_params;
    egui::Grid::new("manifold_grid").num_columns(2).show(ui, |ui| {
        ui.label("Length X (m)");
        ui.add(egui::DragValue::new(&mut p.length_m).speed(0.005).range(0.010..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Height Y (m)");
        ui.add(egui::DragValue::new(&mut p.height_m).speed(0.005).range(0.010..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Depth Z (m)");
        ui.add(egui::DragValue::new(&mut p.depth_m).speed(0.005).range(0.010..=5.0).suffix(" m"));
        ui.end_row();
        ui.label("Top port count");
        ui.add(egui::DragValue::new(&mut p.top_port_count).speed(1).range(1..=16));
        ui.end_row();
        ui.label("Port diameter (m)");
        ui.add(egui::DragValue::new(&mut p.port_diameter_m).speed(0.001).range(0.001..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Port depth (m)");
        ui.add(egui::DragValue::new(&mut p.port_depth_m).speed(0.001).range(0.002..=1.0).suffix(" m"));
        ui.end_row();
    });
    ui.separator();
    ui.small("Port indicators shown as cylindrical bores. Use Boolean→Difference to cut full through-holes.");
    if ui.button("Generate Hydraulic Manifold").clicked() {
        let mesh = generate_hydraulic_manifold(p);
        spawn_cad_mesh(state, "HydraulicManifold", mesh, "Hydraulic manifold block generated");
    }
}

pub(super) fn draw_thin_wall_vessel_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    let p = &mut tool.thin_wall_vessel_params;
    egui::Grid::new("vessel_grid").num_columns(2).show(ui, |ui| {
        ui.label("Inner diameter (mm)");
        ui.add(egui::DragValue::new(&mut p.inner_diameter_mm).speed(5.0).range(10.0..=10000.0).suffix(" mm"));
        ui.end_row();
        ui.label("Wall thickness (mm)");
        ui.add(egui::DragValue::new(&mut p.wall_thickness_mm).speed(0.5).range(0.5..=200.0).suffix(" mm"));
        ui.end_row();
        ui.label("Design pressure (MPa)");
        ui.add(egui::DragValue::new(&mut p.design_pressure_mpa).speed(0.1).range(0.001..=500.0).suffix(" MPa"));
        ui.end_row();
        ui.label("Allowable stress (MPa)");
        ui.add(egui::DragValue::new(&mut p.allowable_stress_mpa).speed(1.0).range(1.0..=1000.0).suffix(" MPa"));
        ui.end_row();
        ui.label("Joint efficiency E");
        ui.add(egui::DragValue::new(&mut p.joint_efficiency).speed(0.05).range(0.1..=1.0));
        ui.end_row();
        ui.label("Corrosion allowance (mm)");
        ui.add(egui::DragValue::new(&mut p.corrosion_mm).speed(0.5).range(0.0..=50.0).suffix(" mm"));
        ui.end_row();
    });
    ui.separator();
    ui.small("ASME Sec VIII Div.1 UG-27 — cylindrical shell under internal pressure.");
    ui.separator();
    let res = compute_thin_wall_vessel(p);
    egui::Grid::new("vessel_results").num_columns(2).show(ui, |ui| {
        ui.label("Required thickness (incl. CA)");
        ui.label(format!("{:.2} mm", res.required_thickness_mm));
        ui.end_row();
        ui.label("Hoop stress @ design P");
        ui.label(format!("{:.2} MPa", res.hoop_stress_mpa));
        ui.end_row();
        ui.label("Longitudinal stress");
        ui.label(format!("{:.2} MPa", res.longitudinal_stress_mpa));
        ui.end_row();
        ui.label("MAWP");
        ui.label(format!("{:.3} MPa", res.mawp_mpa));
        ui.end_row();
        ui.label("Burst pressure (est.)");
        ui.label(format!("{:.2} MPa", res.burst_pressure_mpa));
        ui.end_row();
        let sf_color = if res.hoop_safety_factor >= 2.0 {
            egui::Color32::GREEN
        } else if res.hoop_safety_factor >= 1.0 {
            egui::Color32::YELLOW
        } else {
            egui::Color32::RED
        };
        ui.label("Hoop safety factor");
        ui.colored_label(sf_color, format!("{:.2}×", res.hoop_safety_factor));
        ui.end_row();
    });
}
