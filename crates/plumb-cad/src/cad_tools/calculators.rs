//! Engineering Calculators & Data Export UI: Sheet Bend, ISO Fits, Tap Drill, Feeds/RPM, Mass/Inertia, Section DXF & BOM.

use app::state::AppState;
use core_math::Vec3;
use geo_kernel::cad_audit::config::MaterialDensity;
use geo_kernel::cad_audit::mass_props::compute_mass_properties;
use geo_kernel::cad_features::{
    analyze_overhang_faces, compute_belt_drive, compute_bolt_circle_coords, compute_bolt_torque,
    compute_cantilever_beam_deflection, compute_filament_cost, compute_gear_train_ratio,
    compute_iso_fit, compute_milling_feeds_speeds, compute_sheet_metal_bend, export_section_dxf,
    extract_plane_section_segments, format_bom_csv, generate_bom_entries,
    iso_metric_tap_drill_table, BoltPropertyClass, FitCategory, IsoFitClass,
};
use geo_kernel::Mesh;
use graph_engine::NodeData;

use super::{selected_mesh_clone, AxisChoice, CadToolsState};

fn material_combo(ui: &mut egui::Ui, material: &mut MaterialDensity) {
    egui::ComboBox::from_label("Material")
        .selected_text(material.display_name())
        .show_ui(ui, |ui| {
            for m in [
                MaterialDensity::StructuralSteel,
                MaterialDensity::Aluminum6061,
                MaterialDensity::TitaniumGrade5,
                MaterialDensity::Brass,
                MaterialDensity::CastIron,
                MaterialDensity::AbsPlastic,
                MaterialDensity::PlaPlastic,
                MaterialDensity::CarbonFiber,
            ] {
                ui.selectable_value(material, m, m.display_name());
            }
        });
}

pub(super) fn draw_sheet_bend_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.thickness_mm, 0.3..=12.0).text("Thickness (mm)"));
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.inside_radius_mm, 0.2..=20.0).text("Inside R (mm)"));
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.bend_angle_deg, 5.0..=175.0).text("Bend Angle°"));
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.k_factor, 0.2..=0.55).text("K-Factor"));
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.flange_a_mm, 5.0..=300.0).text("Flange A (mm)"));
    ui.add(egui::Slider::new(&mut tool.sheet_bend_params.flange_b_mm, 5.0..=300.0).text("Flange B (mm)"));

    let res = compute_sheet_metal_bend(&tool.sheet_bend_params);
    ui.separator();
    ui.label(format!("Bend Allowance (BA): {:.3} mm", res.bend_allowance_mm));
    ui.label(format!("Outside Setback (OSSB): {:.3} mm", res.outside_setback_mm));
    ui.label(format!("Bend Deduction (BD): {:.3} mm", res.bend_deduction_mm));
    ui.strong(format!("Flat Pattern Length: {:.3} mm", res.flat_pattern_length_mm));
}

pub(super) fn draw_iso_fits_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.fit_nominal_mm, 1.0..=500.0).text("Nominal Ø (mm)"));
    egui::ComboBox::from_label("ISO 286 Fit")
        .selected_text(tool.fit_class.label())
        .show_ui(ui, |ui| {
            for f in IsoFitClass::ALL {
                ui.selectable_value(&mut tool.fit_class, f, f.label());
            }
        });

    let res = compute_iso_fit(tool.fit_nominal_mm, tool.fit_class);
    ui.separator();
    let cat_str = match res.category {
        FitCategory::Clearance => "Clearance Fit",
        FitCategory::Transition => "Transition Fit",
        FitCategory::Interference => "Interference / Press Fit",
    };
    ui.strong(format!("Classification: {}", cat_str));
    ui.label(format!(
        "Hole: +{:.1} / +{:.1} µm  ({:.4} .. {:.4} mm)",
        res.hole_upper_um,
        res.hole_lower_um,
        res.nominal_mm + res.hole_lower_um * 0.001,
        res.nominal_mm + res.hole_upper_um * 0.001,
    ));
    ui.label(format!(
        "Shaft: {:+.1} / {:+.1} µm  ({:.4} .. {:.4} mm)",
        res.shaft_upper_um,
        res.shaft_lower_um,
        res.nominal_mm + res.shaft_lower_um * 0.001,
        res.nominal_mm + res.shaft_upper_um * 0.001,
    ));
    ui.label(format!(
        "Clearance Range: {:+.1} µm  to  {:+.1} µm",
        res.min_clearance_um, res.max_clearance_um
    ));
}

pub(super) fn draw_tap_drill_tab(ui: &mut egui::Ui) {
    ui.strong("ISO Metric Coarse Tap Drill & Clearance Reference");
    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
        egui::Grid::new("cad_tap_drill_grid").striped(true).show(ui, |ui| {
            ui.strong("Thread");
            ui.strong("Pitch");
            ui.strong("Tap Drill");
            ui.strong("Close Clr");
            ui.strong("Normal Clr");
            ui.end_row();
            for row in iso_metric_tap_drill_table() {
                ui.label(row.designation);
                ui.label(format!("{:.2}", row.pitch_mm));
                ui.label(format!("Ø{:.2}", row.tap_drill_mm));
                ui.label(format!("Ø{:.1}", row.close_clearance_mm));
                ui.label(format!("Ø{:.1}", row.normal_clearance_mm));
                ui.end_row();
            }
        });
    });
}

pub(super) fn draw_feeds_speeds_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.milling_params.tool_diameter_mm, 0.5..=50.0).text("Endmill Ø (mm)"));
    ui.add(egui::Slider::new(&mut tool.milling_params.flutes, 1..=8).text("Flutes"));
    ui.add(egui::Slider::new(&mut tool.milling_params.surface_speed_m_min, 15.0..=600.0).text("Vc (m/min)"));
    ui.add(egui::Slider::new(&mut tool.milling_params.chip_load_mm_tooth, 0.005..=0.25).text("fz (mm/tooth)"));
    ui.add(egui::Slider::new(&mut tool.milling_params.axial_depth_mm, 0.1..=25.0).text("DOC (mm)"));
    ui.add(egui::Slider::new(&mut tool.milling_params.radial_width_mm, 0.1..=25.0).text("WOC (mm)"));

    let res = compute_milling_feeds_speeds(&tool.milling_params);
    ui.separator();
    ui.strong(format!("Spindle Speed: {:.0} RPM", res.spindle_rpm));
    ui.strong(format!("Feed Rate: {:.0} mm/min", res.feed_rate_mm_min));
    ui.label(format!("Material Removal Rate: {:.2} cm³/min", res.mrr_cm3_min));
}

pub(super) fn draw_bolt_circle_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.pcd_mm, 5.0..=1000.0).text("Pitch Circle Ø (mm)"));
    ui.add(egui::Slider::new(&mut tool.pcd_holes, 2..=36).text("Hole Count"));
    ui.add(egui::Slider::new(&mut tool.pcd_start_deg, 0.0..=360.0).text("Start Angle°"));

    let pts = compute_bolt_circle_coords(tool.pcd_mm, tool.pcd_holes, tool.pcd_start_deg, 0.0, 0.0);
    ui.separator();
    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
        egui::Grid::new("cad_bolt_circle_grid").striped(true).show(ui, |ui| {
            ui.strong("#");
            ui.strong("Angle°");
            ui.strong("X (mm)");
            ui.strong("Y (mm)");
            ui.end_row();
            for p in &pts {
                ui.label(format!("{}", p.index));
                ui.label(format!("{:.1}°", p.angle_deg));
                ui.label(format!("{:.3}", p.x_mm));
                ui.label(format!("{:.3}", p.y_mm));
                ui.end_row();
            }
        });
    });
}

pub(super) fn draw_overhang_tab(ui: &mut egui::Ui, state: &AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.overhang_thresh_deg, 15.0..=75.0).text("Overhang Limit°"));
    if let Some((_, name, mesh)) = selected_mesh_clone(state) {
        let rep = analyze_overhang_faces(&mesh, tool.overhang_thresh_deg);
        ui.separator();
        ui.strong(format!("Part: {}", name));
        ui.label(format!("Total Faces: {}", rep.total_faces));
        ui.label(format!("Overhang Faces: {} ({:.1}%)", rep.overhang_faces, rep.overhang_pct));
        ui.strong(format!("Max Overhang Angle: {:.1}°", rep.max_overhang_angle_deg));
    } else {
        ui.label("Select a solid mesh to run 3D-print overhang analysis.");
    }
}

pub(super) fn draw_print_cost_tab(ui: &mut egui::Ui, state: &AppState, tool: &mut CadToolsState) {
    if let Some((_, name, mesh)) = selected_mesh_clone(state) {
        let props = compute_mass_properties(&mesh, MaterialDensity::PlaPlastic);
        let vol_cm3 = props.volume_m3.abs() * 1_000_000.0;
        if vol_cm3 > 0.01 && ui.button(format!("Use Selected '{}' ({:.1} cm³)", name, vol_cm3)).clicked() {
            tool.filament_params.volume_cm3 = vol_cm3;
        }
    }
    ui.add(egui::Slider::new(&mut tool.filament_params.volume_cm3, 0.5..=2000.0).text("Part Vol (cm³)"));
    ui.add(egui::Slider::new(&mut tool.filament_params.infill_pct, 0.0..=100.0).text("Infill %"));
    ui.add(egui::Slider::new(&mut tool.filament_params.density_g_cm3, 0.9..=1.6).text("Density (g/cm³)"));
    ui.add(egui::Slider::new(&mut tool.filament_params.spool_price_per_kg, 5.0..=120.0).text("Spool ($/kg)"));
    ui.add(egui::Slider::new(&mut tool.filament_params.flow_rate_cm3_hr, 4.0..=60.0).text("Flow (cm³/hr)"));

    let res = compute_filament_cost(&tool.filament_params);
    ui.separator();
    ui.strong(format!("Estimated Mass: {:.1} g  ({:.2} m of 1.75mm)", res.mass_g, res.filament_length_m));
    ui.label(format!("Material Cost: ${:.2}  |  Print Time: {:.2} hrs", res.material_cost, res.print_hours));
}

pub(super) fn draw_bolt_torque_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.torque_dia_mm, 3.0..=36.0).text("Bolt Ø (mm)"));
    ui.add(egui::Slider::new(&mut tool.torque_pitch_mm, 0.5..=4.0).text("Pitch (mm)"));
    egui::ComboBox::from_label("Property Class")
        .selected_text(tool.torque_class.label())
        .show_ui(ui, |ui| {
            for c in [BoltPropertyClass::Class8_8, BoltPropertyClass::Class10_9, BoltPropertyClass::Class12_9] {
                ui.selectable_value(&mut tool.torque_class, c, c.label());
            }
        });
    ui.add(egui::Slider::new(&mut tool.torque_k, 0.10..=0.28).text("Nut Factor K"));

    let res = compute_bolt_torque(tool.torque_dia_mm, tool.torque_pitch_mm, tool.torque_class, tool.torque_k);
    ui.separator();
    ui.strong(format!("Tightening Torque: {:.2} N·m  ({:.2} ft·lbf)", res.torque_nm, res.torque_ft_lbf));
    ui.label(format!("Target Clamp Preload: {:.2} kN", res.preload_kn));
}

pub(super) fn draw_beam_deflection_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.beam_len_mm, 10.0..=2000.0).text("Length (mm)"));
    ui.add(egui::Slider::new(&mut tool.beam_load_n, 1.0..=10000.0).text("Tip Load (N)"));
    ui.add(egui::Slider::new(&mut tool.beam_e_gpa, 1.0..=400.0).text("Modulus E (GPa)"));
    ui.add(egui::Slider::new(&mut tool.beam_w_mm, 2.0..=200.0).text("Width b (mm)"));
    ui.add(egui::Slider::new(&mut tool.beam_h_mm, 2.0..=200.0).text("Height h (mm)"));

    let res = compute_cantilever_beam_deflection(
        tool.beam_len_mm, tool.beam_load_n, tool.beam_e_gpa, tool.beam_w_mm, tool.beam_h_mm,
    );
    ui.separator();
    ui.strong(format!("Max Tip Deflection: {:.3} mm", res.max_deflection_mm));
    ui.strong(format!("Max Bending Stress: {:.2} MPa", res.max_bending_stress_mpa));
    ui.label(format!("Moment of Inertia I: {:.1} mm⁴", res.moment_of_inertia_mm4));
}

pub(super) fn draw_mass_inertia_tab(ui: &mut egui::Ui, state: &AppState, tool: &mut CadToolsState) {
    material_combo(ui, &mut tool.bom_material);

    if let Some((_, name, mesh)) = selected_mesh_clone(state) {
        let p = compute_mass_properties(&mesh, tool.bom_material);
        let sz = (p.aabb_max - p.aabb_min).max(Vec3::ZERO) * 1000.0;
        ui.separator();
        ui.strong(format!("Part: {}", name));
        ui.label(format!("Volume: {:.3} cm³", p.volume_m3.abs() * 1_000_000.0));
        ui.label(format!("Surface Area: {:.2} cm²", p.surface_area_m2.abs() * 10_000.0));
        ui.strong(format!("Mass: {:.2} g ({:.4} kg)", p.mass_kg.abs() * 1000.0, p.mass_kg.abs()));
        ui.label(format!("BBox: {:.1} × {:.1} × {:.1} mm", sz.x, sz.y, sz.z));
        ui.label(format!(
            "Center of Mass: ({:.2}, {:.2}, {:.2}) mm",
            p.center_of_mass.x * 1000.0, p.center_of_mass.y * 1000.0, p.center_of_mass.z * 1000.0
        ));
        ui.label(format!(
            "Principal Inertia: ({:.3}, {:.3}, {:.3}) kg·m²",
            p.principal_moments.x, p.principal_moments.y, p.principal_moments.z
        ));
    } else {
        ui.label("Select a solid mesh to inspect Mass & Inertia properties.");
    }
}

pub(super) fn draw_section_dxf_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Slice Plane:");
        ui.selectable_value(&mut tool.dxf_axis, AxisChoice::X, "YZ (X)");
        ui.selectable_value(&mut tool.dxf_axis, AxisChoice::Y, "XZ (Y)");
        ui.selectable_value(&mut tool.dxf_axis, AxisChoice::Z, "XY (Z)");
    });
    ui.add(egui::Slider::new(&mut tool.dxf_offset, -10.0..=10.0).text("Plane Offset"));

    let segs = selected_mesh_clone(state).map(|(_, _, mesh)| {
        let n = tool.dxf_axis.vec();
        extract_plane_section_segments(&mesh, n * tool.dxf_offset, n)
    });

    if let Some(ref s) = segs {
        ui.label(format!("Intersection Segments: {}", s.len()));
        if ui.button("Export 2D Cross-Section DXF...").clicked() {
            let dxf = export_section_dxf(s, 1000.0);
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("AutoCAD DXF (*.dxf)", &["dxf"])
                .set_file_name("section_profile.dxf")
                .save_file()
            {
                match std::fs::write(&path, dxf) {
                    Ok(()) => state.set_status_message(format!("Exported DXF to: {}", path.display())),
                    Err(err) => state.set_status_message(format!("DXF export failed: {}", err)),
                }
            }
        }
    } else {
        ui.label("Select a solid mesh to extract a 2D DXF cross-section.");
    }
}

pub(super) fn draw_bom_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    material_combo(ui, &mut tool.bom_material);

    let parts: Vec<(&str, &Mesh)> = state
        .scene
        .nodes
        .values()
        .filter_map(|n| match &n.data {
            NodeData::Mesh { base_mesh, .. } => Some((n.name.as_str(), base_mesh)),
            _ => None,
        })
        .collect();
    let entries = generate_bom_entries(parts.into_iter(), tool.bom_material);

    ui.label(format!(
        "Unique Parts: {}  |  Total Mass: {:.1} g",
        entries.len(),
        entries.iter().map(|e| e.total_mass_g).sum::<f32>()
    ));

    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
        egui::Grid::new("cad_bom_grid").striped(true).show(ui, |ui| {
            ui.strong("Part");
            ui.strong("Qty");
            ui.strong("L×W×H (mm)");
            ui.strong("Mass (g)");
            ui.end_row();
            for e in &entries {
                ui.label(&e.part_name);
                ui.label(format!("{}", e.quantity));
                ui.label(format!("{:.0}×{:.0}×{:.0}", e.bbox_mm[0], e.bbox_mm[1], e.bbox_mm[2]));
                ui.label(format!("{:.1}", e.total_mass_g));
                ui.end_row();
            }
        });
    });

    if ui.button("Export BOM CSV...").clicked() {
        let csv = format_bom_csv(&entries);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV Spreadsheet (*.csv)", &["csv"])
            .set_file_name("bill_of_materials.csv")
            .save_file()
        {
            match std::fs::write(&path, csv) {
                Ok(()) => state.set_status_message(format!("Exported BOM CSV to: {}", path.display())),
                Err(err) => state.set_status_message(format!("BOM export failed: {}", err)),
            }
        }
    }
}

pub(super) fn draw_gear_train_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.label("Compound Gear Train Ratio Calculator");
    ui.separator();
    ui.add(egui::Slider::new(&mut tool.gear_train_input_rpm, 1.0..=10000.0).text("Input RPM"));
    ui.separator();
    ui.label("Stages (driver teeth : driven teeth):");
    let mut remove_idx: Option<usize> = None;
    for (i, stage) in tool.gear_train_stages.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("Stage {}", i + 1));
            ui.add(egui::DragValue::new(&mut stage.0).range(1..=200).prefix("Driver: "));
            ui.add(egui::DragValue::new(&mut stage.1).range(1..=200).prefix("Driven: "));
            if ui.small_button("✕").clicked() { remove_idx = Some(i); }
        });
    }
    if let Some(idx) = remove_idx { tool.gear_train_stages.remove(idx); }
    if ui.button("+ Add Stage").clicked() { tool.gear_train_stages.push((20, 40)); }
    ui.separator();
    if ui.button("Calculate").clicked() {
        tool.gear_train_result = Some(compute_gear_train_ratio(
            tool.gear_train_input_rpm,
            &tool.gear_train_stages,
        ));
    }
    if let Some(ref res) = tool.gear_train_result {
        ui.separator();
        for (i, s) in res.stages.iter().enumerate() {
            ui.label(format!("  Stage {}: {}:{} → {:.3}:1", i + 1, s.driver_teeth, s.driven_teeth, s.ratio));
        }
        ui.separator();
        ui.strong(format!("Overall ratio:  {:.4}:1", res.overall_ratio));
        ui.strong(format!("Output speed:   {:.1} RPM", res.output_rpm));
        ui.strong(format!("Torque factor:  {:.4}×", res.torque_factor));
    }
}

pub(super) fn draw_belt_drive_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.belt_d1_mm, 10.0..=500.0).text("Driver Ø (mm)"));
    ui.add(egui::Slider::new(&mut tool.belt_d2_mm, 10.0..=500.0).text("Driven Ø (mm)"));
    ui.add(egui::Slider::new(&mut tool.belt_cd_mm, 20.0..=1500.0).text("Center Dist (mm)"));
    ui.add(egui::Slider::new(&mut tool.belt_rpm, 10.0..=10000.0).text("Driver RPM"));

    let res = compute_belt_drive(tool.belt_d1_mm, tool.belt_d2_mm, tool.belt_cd_mm, tool.belt_rpm);
    ui.separator();
    ui.strong(format!("Open Belt Length: {:.2} mm", res.belt_length_mm));
    ui.label(format!("Ratio: {:.2}:1  |  Small Wrap: {:.1}°", res.ratio, res.small_wrap_deg));
    ui.strong(format!("Driven Speed: {:.1} RPM", res.driven_rpm));
}
