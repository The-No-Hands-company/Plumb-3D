//! UI tabs for helical gear, bevel gear, wave spring, Oldham disc,
//! and shaft critical speed calculator (v1.16.0).

use app::state::AppState;
use geo_kernel::cad_features::{
    generate_helical_gear, generate_bevel_gear, generate_wave_spring,
    generate_oldham_coupling_disc, compute_shaft_critical_speed, ShaftEndCondition,
};
use super::state::{spawn_cad_mesh, CadToolsState};

pub(super) fn draw_helical_gear_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let p = &mut tool.helical_gear_params;
    egui::Grid::new("hg").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Module (mm)");
        let mut mm = p.module_size * 1000.0;
        if ui.add(egui::DragValue::new(&mut mm).range(0.5..=20.0).speed(0.1).suffix(" mm")).changed() {
            p.module_size = mm / 1000.0;
        }
        ui.end_row();
        ui.label("Teeth (z)");
        ui.add(egui::DragValue::new(&mut p.tooth_count).range(6..=400).speed(1.0));
        ui.end_row();
        ui.label("Helix angle");
        ui.add(egui::DragValue::new(&mut p.helix_angle_deg).range(5.0..=45.0).speed(0.5).suffix("°"));
        ui.end_row();
        ui.label("Face width");
        let mut fw = p.face_width_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut fw).range(2.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.face_width_m = fw / 1000.0;
        }
        ui.end_row();
        ui.label("Bore dia.");
        let mut bd = p.bore_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut bd).range(1.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.bore_diameter_m = bd / 1000.0;
        }
        ui.end_row();
        ui.label("Hub dia.");
        let mut hd = p.hub_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut hd).range(1.0..=300.0).speed(0.5).suffix(" mm")).changed() {
            p.hub_diameter_m = hd / 1000.0;
        }
        ui.end_row();
        ui.label("Hub height");
        let mut hh = p.hub_height_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut hh).range(0.0..=100.0).speed(0.5).suffix(" mm")).changed() {
            p.hub_height_m = hh / 1000.0;
        }
        ui.end_row();
        ui.label("Face rings");
        ui.add(egui::DragValue::new(&mut p.face_rings).range(4..=64).speed(1.0));
        ui.end_row();
    });

    let m_mm = p.module_size * 1000.0;
    let r_pitch = p.module_size * 0.5 * p.tooth_count as f32 * 1000.0;
    ui.separator();
    ui.label(format!("Pitch radius: {:.2} mm   OD: {:.2} mm", r_pitch, r_pitch + m_mm));

    if ui.button("⚙ Spawn Helical Gear").clicked() {
        let mesh = generate_helical_gear(p);
        spawn_cad_mesh(state, "HelicalGear", mesh, "Helical gear spawned.");
    }
}

pub(super) fn draw_bevel_gear_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let p = &mut tool.bevel_gear_params;
    egui::Grid::new("bg").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Module (mm)");
        let mut mm = p.module_size * 1000.0;
        if ui.add(egui::DragValue::new(&mut mm).range(0.5..=20.0).speed(0.1).suffix(" mm")).changed() {
            p.module_size = mm / 1000.0;
        }
        ui.end_row();
        ui.label("Teeth (z)");
        ui.add(egui::DragValue::new(&mut p.tooth_count).range(6..=200).speed(1.0));
        ui.end_row();
        ui.label("Pitch cone angle");
        ui.add(egui::DragValue::new(&mut p.pitch_cone_angle_deg).range(5.0..=85.0).speed(0.5).suffix("°"));
        ui.end_row();
        ui.label("Face width");
        let mut fw = p.face_width_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut fw).range(2.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.face_width_m = fw / 1000.0;
        }
        ui.end_row();
        ui.label("Bore dia.");
        let mut bd = p.bore_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut bd).range(1.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.bore_diameter_m = bd / 1000.0;
        }
        ui.end_row();
        ui.label("Hub dia.");
        let mut hd = p.hub_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut hd).range(1.0..=300.0).speed(0.5).suffix(" mm")).changed() {
            p.hub_diameter_m = hd / 1000.0;
        }
        ui.end_row();
        ui.label("Hub height");
        let mut hh = p.hub_height_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut hh).range(0.0..=100.0).speed(0.5).suffix(" mm")).changed() {
            p.hub_height_m = hh / 1000.0;
        }
        ui.end_row();
        ui.label("Face rings");
        ui.add(egui::DragValue::new(&mut p.face_rings).range(3..=64).speed(1.0));
        ui.end_row();
    });

    let r_pitch = p.module_size * 0.5 * p.tooth_count as f32 * 1000.0;
    let cone_dist = r_pitch / p.pitch_cone_angle_deg.to_radians().sin();
    ui.separator();
    ui.label(format!("Pitch radius: {:.2} mm   Cone dist: {:.2} mm", r_pitch, cone_dist));
    ui.label(format!("Pairs with z₂ = {} at {:.1}° shaft angle",
        (p.tooth_count as f32 / p.pitch_cone_angle_deg.to_radians().tan()) as usize,
        90.0_f32));

    if ui.button("⚙ Spawn Bevel Gear").clicked() {
        let mesh = generate_bevel_gear(p);
        spawn_cad_mesh(state, "BevelGear", mesh, "Bevel gear spawned.");
    }
}

pub(super) fn draw_wave_spring_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let p = &mut tool.wave_spring_params;
    egui::Grid::new("ws").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Mean dia.");
        let mut md = p.mean_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut md).range(5.0..=500.0).speed(0.5).suffix(" mm")).changed() {
            p.mean_diameter_m = md / 1000.0;
        }
        ui.end_row();
        ui.label("Wire dia.");
        let mut wd = p.wire_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut wd).range(0.3..=20.0).speed(0.1).suffix(" mm")).changed() {
            p.wire_diameter_m = wd / 1000.0;
        }
        ui.end_row();
        ui.label("Active turns");
        ui.add(egui::DragValue::new(&mut p.active_turns).range(0.5..=20.0).speed(0.25));
        ui.end_row();
        ui.label("Waves / turn");
        ui.add(egui::DragValue::new(&mut p.waves_per_turn).range(2.0..=12.0).speed(0.5));
        ui.end_row();
        ui.label("Wave height");
        let mut wh = p.wave_height_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut wh).range(0.1..=20.0).speed(0.1).suffix(" mm")).changed() {
            p.wave_height_m = wh / 1000.0;
        }
        ui.end_row();
        ui.label("Free length");
        let mut fl = p.free_length_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut fl).range(1.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.free_length_m = fl / 1000.0;
        }
        ui.end_row();
        ui.label("Coil segs/turn");
        ui.add(egui::DragValue::new(&mut p.coil_segments).range(16..=256).speed(2.0));
        ui.end_row();
        ui.label("Wire segs");
        ui.add(egui::DragValue::new(&mut p.wire_segments).range(4..=24).speed(1.0));
        ui.end_row();
    });

    if ui.button("⚙ Spawn Wave Spring").clicked() {
        let mesh = generate_wave_spring(p);
        spawn_cad_mesh(state, "WaveSpring", mesh, "Wave spring spawned.");
    }
}

pub(super) fn draw_oldham_disc_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let p = &mut tool.oldham_disc_params;
    egui::Grid::new("od").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Disc radius");
        let mut dr = p.disc_radius_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut dr).range(5.0..=300.0).speed(0.5).suffix(" mm")).changed() {
            p.disc_radius_m = dr / 1000.0;
        }
        ui.end_row();
        ui.label("Disc height");
        let mut dh = p.disc_height_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut dh).range(2.0..=100.0).speed(0.25).suffix(" mm")).changed() {
            p.disc_height_m = dh / 1000.0;
        }
        ui.end_row();
        ui.label("Tongue width");
        let mut tw = p.tongue_width_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut tw).range(2.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.tongue_width_m = tw / 1000.0;
        }
        ui.end_row();
        ui.label("Tongue thickness");
        let mut tt = p.tongue_thickness_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut tt).range(1.0..=50.0).speed(0.25).suffix(" mm")).changed() {
            p.tongue_thickness_m = tt / 1000.0;
        }
        ui.end_row();
        ui.label("Tongue height");
        let mut th = p.tongue_height_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut th).range(1.0..=50.0).speed(0.25).suffix(" mm")).changed() {
            p.tongue_height_m = th / 1000.0;
        }
        ui.end_row();
        ui.label("Bore dia.");
        let mut bd = p.bore_diameter_m * 1000.0;
        if ui.add(egui::DragValue::new(&mut bd).range(0.0..=200.0).speed(0.5).suffix(" mm")).changed() {
            p.bore_diameter_m = bd / 1000.0;
        }
        ui.end_row();
        ui.label("Segments");
        ui.add(egui::DragValue::new(&mut p.segments).range(8..=128).speed(1.0));
        ui.end_row();
    });
    ui.small("Front tongue runs along X; back tongue runs along Z (90° offset).");

    if ui.button("⚙ Spawn Oldham Disc").clicked() {
        let mesh = generate_oldham_coupling_disc(p);
        spawn_cad_mesh(state, "OldhamDisc", mesh, "Oldham coupling disc spawned.");
    }
}

pub(super) fn draw_shaft_nc_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    let p = &mut tool.shaft_nc_params;
    egui::Grid::new("snc").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Shaft dia.");
        ui.add(egui::DragValue::new(&mut p.shaft_diameter_mm).range(1.0..=500.0).speed(0.5).suffix(" mm"));
        ui.end_row();
        ui.label("Bearing span");
        ui.add(egui::DragValue::new(&mut p.shaft_length_mm).range(10.0..=10_000.0).speed(1.0).suffix(" mm"));
        ui.end_row();
        ui.label("Density");
        ui.add(egui::DragValue::new(&mut p.material_density).range(100.0..=25_000.0).speed(10.0).suffix(" kg/m³"));
        ui.end_row();
        ui.label("E-modulus");
        ui.add(egui::DragValue::new(&mut p.elastic_modulus_gpa).range(1.0..=1000.0).speed(1.0).suffix(" GPa"));
        ui.end_row();
        ui.label("End condition");
        egui::ComboBox::from_id_salt("enc")
            .selected_text(match p.end_condition {
                ShaftEndCondition::SimplySupported => "Simply Supported",
                ShaftEndCondition::Cantilever      => "Cantilever",
                ShaftEndCondition::FixedFixed       => "Fixed-Fixed",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut p.end_condition, ShaftEndCondition::SimplySupported, "Simply Supported");
                ui.selectable_value(&mut p.end_condition, ShaftEndCondition::Cantilever,      "Cantilever");
                ui.selectable_value(&mut p.end_condition, ShaftEndCondition::FixedFixed,       "Fixed-Fixed");
            });
        ui.end_row();
        ui.label("Disk mass");
        ui.add(egui::DragValue::new(&mut p.disk_mass_kg).range(0.0..=10_000.0).speed(0.1).suffix(" kg"));
        ui.end_row();
        ui.label("Operating speed");
        ui.add(egui::DragValue::new(&mut p.operating_rpm).range(1.0..=1_000_000.0).speed(10.0).suffix(" rpm"));
        ui.end_row();
    });

    ui.separator();
    let r = compute_shaft_critical_speed(p);
    egui::Grid::new("snc_r").num_columns(2).spacing([8.0, 3.0]).show(ui, |ui| {
        ui.label("Second moment of area (I)");
        ui.label(format!("{:.4e} m⁴", r.moment_of_inertia_m4));
        ui.end_row();
        ui.label("Shaft mass");
        ui.label(format!("{:.3} kg", r.shaft_mass_kg));
        ui.end_row();
        ui.label("Static deflection");
        ui.label(format!("{:.4} mm", r.static_deflection_mm));
        ui.end_row();
        ui.label("1st critical speed (Nc)");
        let nc_color = if r.safety_ratio >= 1.5 {
            egui::Color32::from_rgb(80, 220, 120)
        } else {
            egui::Color32::from_rgb(255, 90, 90)
        };
        ui.colored_label(nc_color, format!("{:.0} rpm", r.critical_speed_rpm));
        ui.end_row();
        ui.label("Safety ratio Nc / N");
        let ratio_color = if r.safety_ratio >= 1.5 {
            egui::Color32::from_rgb(80, 220, 120)
        } else {
            egui::Color32::from_rgb(255, 90, 90)
        };
        ui.colored_label(ratio_color, format!("{:.2}×  ({})",
            r.safety_ratio,
            if r.is_subcritical { "subcritical ✓" } else { "⚠ supercritical" }
        ));
        ui.end_row();
        ui.label("Recommended max speed");
        ui.label(format!("{:.0} rpm  (80 % of Nc)", r.recommended_max_rpm));
        ui.end_row();
    });
    if r.safety_ratio < 1.5 {
        ui.colored_label(egui::Color32::from_rgb(255, 200, 60),
            "⚠  Operating speed is within 1.5× of Nc — increase shaft diameter or reduce span.");
    }
}
