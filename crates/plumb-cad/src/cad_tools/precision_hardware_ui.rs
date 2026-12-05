//! UI tabs for precision transmission hardware generators (v1.17.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    generate_planetary_carrier, generate_flexspline_cup, generate_taper_lock_bush,
    generate_cross_roller_ring, compute_press_fit,
};
use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_planetary_carrier_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.planetary_carrier_params;
    egui::Grid::new("planet_carrier_grid").num_columns(2).show(ui, |ui| {
        ui.label("Outer radius (m)");
        ui.add(egui::DragValue::new(&mut p.outer_radius_m).speed(0.001).range(0.010..=2.0).suffix(" m"));
        ui.end_row();
        ui.label("Bore diameter (m)");
        ui.add(egui::DragValue::new(&mut p.bore_diameter_m).speed(0.001).range(0.004..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Thickness (m)");
        ui.add(egui::DragValue::new(&mut p.thickness_m).speed(0.001).range(0.002..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Planet count");
        ui.add(egui::DragValue::new(&mut p.planet_count).speed(1).range(2..=8));
        ui.end_row();
        ui.label("Planet PCD radius (m)");
        ui.add(egui::DragValue::new(&mut p.pcd_radius_m).speed(0.001).range(0.005..=1.0).suffix(" m"));
        ui.end_row();
        ui.label("Pin hole diameter (m)");
        ui.add(egui::DragValue::new(&mut p.pin_diameter_m).speed(0.001).range(0.002..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(12..=128));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Planetary Carrier").clicked() {
        let mesh = generate_planetary_carrier(p);
        spawn_cad_mesh(state, "PlanetaryCarrier", mesh, "Planetary carrier generated");
    }
}

pub(super) fn draw_flexspline_cup_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.flexspline_cup_params;
    egui::Grid::new("flexspline_grid").num_columns(2).show(ui, |ui| {
        ui.label("Pitch radius (m)");
        ui.add(egui::DragValue::new(&mut p.pitch_radius_m).speed(0.001).range(0.005..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Module size (m)");
        ui.add(egui::DragValue::new(&mut p.module_size).speed(0.0001).range(0.0005..=0.01).suffix(" m"));
        ui.end_row();
        ui.label("Tooth count");
        ui.add(egui::DragValue::new(&mut p.tooth_count).speed(2).range(10..=500));
        ui.end_row();
        ui.label("Cup height (m)");
        ui.add(egui::DragValue::new(&mut p.cup_height_m).speed(0.001).range(0.005..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Wall thickness (m)");
        ui.add(egui::DragValue::new(&mut p.wall_thickness_m).speed(0.0001).range(0.0005..=0.02).suffix(" m"));
        ui.end_row();
        ui.label("Hub height (m)");
        ui.add(egui::DragValue::new(&mut p.hub_height_m).speed(0.001).range(0.0..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Bore diameter (m)");
        ui.add(egui::DragValue::new(&mut p.bore_diameter_m).speed(0.001).range(0.002..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Hub outer diameter (m)");
        ui.add(egui::DragValue::new(&mut p.hub_diameter_m).speed(0.001).range(0.004..=0.3).suffix(" m"));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Flex Spline Cup").clicked() {
        let mesh = generate_flexspline_cup(p);
        spawn_cad_mesh(state, "FlexsplineCup", mesh, "Harmonic flex spline cup generated");
    }
}

pub(super) fn draw_taper_lock_bush_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.taper_lock_bush_params;
    egui::Grid::new("taper_lock_grid").num_columns(2).show(ui, |ui| {
        ui.label("Outer radius (m)");
        ui.add(egui::DragValue::new(&mut p.outer_radius_m).speed(0.001).range(0.003..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("Bore small end (m)");
        ui.add(egui::DragValue::new(&mut p.bore_small_m).speed(0.001).range(0.001..=0.3).suffix(" m"));
        ui.end_row();
        ui.label("Bore large end (m)");
        ui.add(egui::DragValue::new(&mut p.bore_large_m).speed(0.001).range(0.001..=0.3).suffix(" m"));
        ui.end_row();
        ui.label("Height (m)");
        ui.add(egui::DragValue::new(&mut p.height_m).speed(0.001).range(0.002..=1.0).suffix(" m"));
        ui.end_row();
        ui.label("Flange radius (m)");
        ui.add(egui::DragValue::new(&mut p.flange_radius_m).speed(0.001).range(0.003..=1.0).suffix(" m"));
        ui.end_row();
        ui.label("Flange height (m)");
        ui.add(egui::DragValue::new(&mut p.flange_height_m).speed(0.001).range(0.0..=0.2).suffix(" m"));
        ui.end_row();
        ui.label("Axial rings");
        ui.add(egui::DragValue::new(&mut p.rings).speed(1).range(2..=32));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(8..=128));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Taper Lock Bush").clicked() {
        let mesh = generate_taper_lock_bush(p);
        spawn_cad_mesh(state, "TaperLockBush", mesh, "Taper lock bushing generated");
    }
}

pub(super) fn draw_cross_roller_ring_tab(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tool: &mut CadToolsState,
) {
    let p = &mut tool.cross_roller_ring_params;
    egui::Grid::new("cross_roller_grid").num_columns(2).show(ui, |ui| {
        ui.label("Outer radius (m)");
        ui.add(egui::DragValue::new(&mut p.outer_radius_m).speed(0.001).range(0.010..=2.0).suffix(" m"));
        ui.end_row();
        ui.label("Bore radius (m)");
        ui.add(egui::DragValue::new(&mut p.bore_radius_m).speed(0.001).range(0.005..=1.5).suffix(" m"));
        ui.end_row();
        ui.label("Half height (m)");
        ui.add(egui::DragValue::new(&mut p.half_height_m).speed(0.001).range(0.001..=0.5).suffix(" m"));
        ui.end_row();
        ui.label("V-groove depth (m)");
        ui.add(egui::DragValue::new(&mut p.groove_depth_m).speed(0.001).range(0.001..=0.1).suffix(" m"));
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).speed(1).range(16..=256));
        ui.end_row();
    });
    ui.separator();
    if ui.button("Generate Cross Roller Ring").clicked() {
        let mesh = generate_cross_roller_ring(p);
        spawn_cad_mesh(state, "CrossRollerRing", mesh, "Cross roller ring generated");
    }
}

pub(super) fn draw_press_fit_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    let p = &mut tool.press_fit_params;
    egui::Grid::new("press_fit_grid").num_columns(2).show(ui, |ui| {
        ui.label("Shaft diameter (mm)");
        ui.add(egui::DragValue::new(&mut p.shaft_diameter_mm).speed(0.5).range(1.0..=1000.0).suffix(" mm"));
        ui.end_row();
        ui.label("Hub outer diameter (mm)");
        ui.add(egui::DragValue::new(&mut p.hub_outer_mm).speed(0.5).range(2.0..=2000.0).suffix(" mm"));
        ui.end_row();
        ui.label("Diametral interference (µm)");
        ui.add(egui::DragValue::new(&mut p.interference_um).speed(1.0).range(0.0..=1000.0).suffix(" µm"));
        ui.end_row();
        ui.label("Engagement length (mm)");
        ui.add(egui::DragValue::new(&mut p.engagement_mm).speed(1.0).range(1.0..=500.0).suffix(" mm"));
        ui.end_row();
        ui.label("Friction coefficient");
        ui.add(egui::DragValue::new(&mut p.friction_coeff).speed(0.01).range(0.0..=1.0));
        ui.end_row();
        ui.label("Hub E (GPa)");
        ui.add(egui::DragValue::new(&mut p.hub_e_gpa).speed(1.0).range(1.0..=1000.0).suffix(" GPa"));
        ui.end_row();
        ui.label("Hub Poisson ν");
        ui.add(egui::DragValue::new(&mut p.hub_nu).speed(0.01).range(0.0..=0.5));
        ui.end_row();
        ui.label("Shaft E (GPa)");
        ui.add(egui::DragValue::new(&mut p.shaft_e_gpa).speed(1.0).range(1.0..=1000.0).suffix(" GPa"));
        ui.end_row();
        ui.label("Shaft Poisson ν");
        ui.add(egui::DragValue::new(&mut p.shaft_nu).speed(0.01).range(0.0..=0.5));
        ui.end_row();
        ui.label("Hub yield strength (MPa)");
        ui.add(egui::DragValue::new(&mut p.hub_yield_mpa).speed(1.0).range(1.0..=3000.0).suffix(" MPa"));
        ui.end_row();
    });
    ui.separator();
    let res = compute_press_fit(p);
    egui::Grid::new("press_fit_results").num_columns(2).show(ui, |ui| {
        ui.label("Contact pressure");
        ui.label(format!("{:.2} MPa", res.contact_pressure_mpa));
        ui.end_row();
        ui.label("Hub bore hoop stress");
        ui.label(format!("{:.2} MPa", res.hoop_stress_bore_mpa));
        ui.end_row();
        let sf_color = if res.yield_safety_factor >= 1.5 {
            egui::Color32::GREEN
        } else {
            egui::Color32::RED
        };
        ui.label("Yield safety factor");
        ui.colored_label(sf_color, format!("{:.2}×", res.yield_safety_factor));
        ui.end_row();
        ui.label("Assembly force");
        ui.label(format!("{:.2} kN", res.assembly_force_kn));
        ui.end_row();
        ui.label("Max transmissible torque");
        ui.label(format!("{:.1} N·m", res.max_torque_nm));
        ui.end_row();
    });
}
