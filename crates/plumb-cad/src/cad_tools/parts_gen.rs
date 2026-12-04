//! Standard CAD Part & Mechanical Hardware Generators UI.

use app::state::AppState;
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_features::{
    generate_alignment_key_solid, generate_bearing_solid, generate_belleville_washer,
    generate_bolted_flange_solid, generate_cam_lobe, generate_din_rail, generate_enclosure_box,
    generate_enclosure_lid, generate_fastener_solid, generate_flanged_bushing, generate_gusset_rib,
    generate_heatsink_solid, generate_helix_solid, generate_hex_spacer, generate_hole_cutter,
    generate_keyed_shaft, generate_knurled_knob_solid, generate_l_bracket,
    generate_mounting_boss, generate_nema_mount_plate, generate_oring_solid,
    generate_parabolic_dish, generate_pipe_elbow, generate_pipe_saddle_clamp,
    generate_pulley_solid, generate_shaft_collar, generate_shaft_coupler,
    generate_snap_fit_hook, generate_spur_gear_solid, generate_structural_beam,
    generate_tapered_funnel, generate_tslot_rail, generate_bevel_gear_blank, generate_geneva_wheel,
    generate_rack, generate_vent_grille_plate, generate_worm, AlignmentKeyKind, FastenerKind,
    HelixProfile, HoleType, HoleWizardParams, IsoMetricHolePreset, NemaFrameSize,
    StructuralProfile,
};

use super::{selected_mesh_clone, spawn_cad_mesh, CadToolsState};

pub(super) fn draw_hole_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("ISO Fastener Size")
        .selected_text(tool.hole_preset.label())
        .show_ui(ui, |ui| {
            for p in [
                IsoMetricHolePreset::M3, IsoMetricHolePreset::M4, IsoMetricHolePreset::M5,
                IsoMetricHolePreset::M6, IsoMetricHolePreset::M8, IsoMetricHolePreset::M10,
                IsoMetricHolePreset::M12,
            ] {
                ui.selectable_value(&mut tool.hole_preset, p, p.label());
            }
        });

    ui.horizontal(|ui| {
        ui.label("Style:");
        ui.selectable_value(&mut tool.hole_type, HoleType::Simple, "Simple");
        ui.selectable_value(&mut tool.hole_type, HoleType::Counterbore, "Counterbore");
        ui.selectable_value(&mut tool.hole_type, HoleType::Countersink, "Countersink");
    });
    ui.add(egui::Slider::new(&mut tool.hole_unit_scale, 1.0..=200.0).text("Scale Factor"));

    let params = HoleWizardParams::from_iso_preset(tool.hole_preset, tool.hole_type, tool.hole_unit_scale);
    ui.horizontal(|ui| {
        if ui.button("Spawn Hole Cutter").clicked() {
            let cutter = generate_hole_cutter(&params);
            spawn_cad_mesh(state, format!("HoleCutter_{:?}", tool.hole_preset), cutter, "Spawned ISO Hole Wizard cutter solid");
        }
        if ui.button("Cut From Selected Solid").clicked() {
            if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                let cutter = generate_hole_cutter(&params);
                match mesh.boolean(&cutter, BooleanOp::Difference) {
                    Ok(res) => spawn_cad_mesh(state, format!("{}_Hole", name), res, "Cut ISO fastener hole from solid"),
                    Err(err) => state.set_status_message(format!("Hole cut failed: {:?}", err)),
                }
            } else {
                state.set_status_message("Select a target solid first");
            }
        }
    });
}

pub(super) fn draw_fasteners_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Hardware Type")
        .selected_text(tool.fastener_params.kind.label())
        .show_ui(ui, |ui| {
            for k in [FastenerKind::HexBolt, FastenerKind::SocketCapScrew, FastenerKind::HexNut, FastenerKind::FlatWasher] {
                ui.selectable_value(&mut tool.fastener_params.kind, k, k.label());
            }
        });
    egui::ComboBox::from_label("ISO Size")
        .selected_text(tool.fastener_params.size.label())
        .show_ui(ui, |ui| {
            for p in [
                IsoMetricHolePreset::M3, IsoMetricHolePreset::M4, IsoMetricHolePreset::M5,
                IsoMetricHolePreset::M6, IsoMetricHolePreset::M8, IsoMetricHolePreset::M10,
                IsoMetricHolePreset::M12,
            ] {
                ui.selectable_value(&mut tool.fastener_params.size, p, p.label());
            }
        });
    ui.add(egui::Slider::new(&mut tool.fastener_params.shank_length_mm, 5.0..=120.0).text("Length (mm)"));
    ui.add(egui::Slider::new(&mut tool.fastener_params.scale_factor, 1.0..=200.0).text("Display Scale"));

    if ui.button("Spawn ISO Fastener").clicked() {
        let hw = generate_fastener_solid(&tool.fastener_params);
        spawn_cad_mesh(state, format!("{:?}_{:?}", tool.fastener_params.size, tool.fastener_params.kind), hw, "Spawned ISO metric fastener");
    }
}

pub(super) fn draw_spur_gear_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.gear_params.num_teeth, 8..=64).text("Teeth (Z)"));
    ui.add(egui::Slider::new(&mut tool.gear_params.module_size, 0.01..=0.25).text("Module (m)"));
    ui.add(egui::Slider::new(&mut tool.gear_params.thickness, 0.02..=1.0).text("Face Width"));
    ui.add(egui::Slider::new(&mut tool.gear_params.bore_radius, 0.01..=1.0).text("Bore Radius"));
    if ui.button("Spawn Spur Gear").clicked() {
        let gear = generate_spur_gear_solid(&tool.gear_params);
        spawn_cad_mesh(state, format!("SpurGear_Z{}", tool.gear_params.num_teeth), gear, "Spawned parametric spur gear");
    }
}

pub(super) fn draw_pulley_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.pulley_params.pitch_radius, 0.1..=2.0).text("Pitch R"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.bore_radius, 0.02..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.belt_width, 0.05..=1.0).text("Belt Width"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.tooth_count, 8..=64).text("Teeth"));
    if ui.button("Spawn Timing Pulley").clicked() {
        spawn_cad_mesh(state, "Timing_Pulley", generate_pulley_solid(&tool.pulley_params), "Spawned flanged timing pulley");
    }
}

pub(super) fn draw_bearing_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.bearing_params.outer_radius, 0.15..=2.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.bore_radius, 0.04..=1.5).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.width, 0.05..=1.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.ball_count, 4..=20).text("Balls"));
    if ui.button("Spawn Ball Bearing").clicked() {
        spawn_cad_mesh(state, "Ball_Bearing", generate_bearing_solid(&tool.bearing_params), "Spawned deep-groove ball bearing");
    }
}

pub(super) fn draw_oring_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.oring_params.major_radius, 0.05..=2.5).text("Major R"));
    ui.add(egui::Slider::new(&mut tool.oring_params.cord_radius, 0.01..=0.4).text("Cord R"));
    if ui.button("Spawn O-Ring Seal").clicked() {
        spawn_cad_mesh(state, "ORing_Seal", generate_oring_solid(&tool.oring_params), "Spawned toroidal O-ring seal");
    }
}

pub(super) fn draw_snap_fit_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_length, 0.1..=2.5).text("Arm Length"));
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_thickness, 0.02..=0.4).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_width, 0.05..=1.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.snap_params.hook_overhang, 0.02..=0.4).text("Hook Overhang"));
    if ui.button("Spawn Snap-Fit Hook").clicked() {
        spawn_cad_mesh(state, "SnapFit_Clip", generate_snap_fit_hook(&tool.snap_params), "Spawned cantilever snap-fit hook");
    }
}

pub(super) fn draw_rib_boss_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.strong("Structural Gusset / Rib");
    ui.add(egui::Slider::new(&mut tool.rib_params.length, 0.05..=3.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.rib_params.height, 0.05..=3.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.rib_params.thickness, 0.01..=0.5).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.rib_params.tip_flat, 0.0..=0.3).text("Tip Flat"));
    if ui.button("Spawn Gusset Rib").clicked() {
        spawn_cad_mesh(state, "Gusset_Rib", generate_gusset_rib(&tool.rib_params), "Spawned structural gusset rib");
    }
    ui.separator();
    ui.strong("Screw Mounting Boss");
    ui.add(egui::Slider::new(&mut tool.boss_params.outer_radius, 0.05..=1.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.boss_params.inner_radius, 0.01..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.boss_params.height, 0.05..=2.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.boss_params.num_ribs, 0..=8).text("Radial Ribs"));
    if ui.button("Spawn Mounting Boss").clicked() {
        spawn_cad_mesh(state, "Mounting_Boss", generate_mounting_boss(&tool.boss_params), "Spawned mounting boss");
    }
}

pub(super) fn draw_helix_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Profile:");
        ui.selectable_value(&mut tool.helix_params.profile, HelixProfile::CircularCoil, "Coil Spring");
        ui.selectable_value(&mut tool.helix_params.profile, HelixProfile::MetricVThread, "ISO V-Thread");
        ui.selectable_value(&mut tool.helix_params.profile, HelixProfile::SquareThread, "Square Thread");
    });
    ui.add(egui::Slider::new(&mut tool.helix_params.major_radius, 0.05..=3.0).text("Major Radius"));
    ui.add(egui::Slider::new(&mut tool.helix_params.section_radius, 0.01..=0.5).text("Wire/Thread R"));
    ui.add(egui::Slider::new(&mut tool.helix_params.pitch, 0.05..=2.0).text("Pitch"));
    ui.add(egui::Slider::new(&mut tool.helix_params.turns, 0.5..=20.0).text("Turns"));
    ui.checkbox(&mut tool.helix_params.left_handed, "Left-Handed Helix");
    if ui.button("Generate Helix / Thread Solid").clicked() {
        let solid = generate_helix_solid(&tool.helix_params);
        spawn_cad_mesh(state, format!("Helix_{:?}", tool.helix_params.profile), solid, "Generated 3D helical coil / thread solid");
    }
}

pub(super) fn draw_weldment_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Structural Profile")
        .selected_text(format!("{:?}", tool.beam_params.profile))
        .show_ui(ui, |ui| {
            for p in [
                StructuralProfile::IBeam, StructuralProfile::CircularPipe, StructuralProfile::SquareTube,
                StructuralProfile::RectTube, StructuralProfile::LBeamAngle, StructuralProfile::CChannel,
            ] {
                ui.selectable_value(&mut tool.beam_params.profile, p, format!("{:?}", p));
            }
        });
    ui.add(egui::Slider::new(&mut tool.beam_params.width, 0.04..=2.0).text("Width / OD"));
    ui.add(egui::Slider::new(&mut tool.beam_params.height, 0.04..=2.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.beam_params.wall_thickness, 0.005..=0.25).text("Wall / Web"));
    ui.add(egui::Slider::new(&mut tool.beam_params.length, 0.1..=10.0).text("Length"));
    if ui.button("Generate Structural Beam / Pipe").clicked() {
        let beam = generate_structural_beam(&tool.beam_params);
        spawn_cad_mesh(state, format!("Beam_{:?}", tool.beam_params.profile), beam, "Generated structural weldment beam");
    }
}

pub(super) fn draw_pipe_elbow_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.elbow_params.outer_radius, 0.04..=1.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.wall_thickness, 0.005..=0.2).text("Wall"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.bend_radius, 0.1..=3.0).text("Bend R"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.bend_angle_deg, 15.0..=180.0).text("Bend°"));
    if ui.button("Generate Pipe Elbow").clicked() {
        spawn_cad_mesh(state, "Pipe_Elbow", generate_pipe_elbow(&tool.elbow_params), "Generated hollow pipe elbow");
    }
}

pub(super) fn draw_bolted_flange_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.flange_params.outer_radius, 0.2..=3.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bore_radius, 0.05..=2.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.thickness, 0.04..=0.8).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_circle_radius, 0.1..=2.8).text("Bolt Circle R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_hole_radius, 0.02..=0.4).text("Bolt Hole R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_count, 3..=16).text("Bolt Count"));
    if ui.button("Spawn Bolted Flange").clicked() {
        spawn_cad_mesh(state, "Bolted_Flange", generate_bolted_flange_solid(&tool.flange_params), "Spawned bolted pipe flange");
    }
}

pub(super) fn draw_knurled_knob_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.knob_params.outer_radius, 0.1..=2.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.knob_params.height, 0.08..=2.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.knob_params.knurl_count, 8..=48).text("Knurls"));
    ui.add(egui::Slider::new(&mut tool.knob_params.knurl_depth, 0.005..=0.15).text("Knurl Depth"));
    ui.add(egui::Slider::new(&mut tool.knob_params.bore_radius, 0.02..=1.0).text("Bore R"));
    if ui.button("Spawn Knurled Knob").clicked() {
        spawn_cad_mesh(state, "Knurled_Knob", generate_knurled_knob_solid(&tool.knob_params), "Spawned knurled control knob");
    }
}

pub(super) fn draw_split_keys_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Key Style:");
        ui.selectable_value(&mut tool.key_params.kind, AlignmentKeyKind::DovetailKey, "Dovetail Key");
        ui.selectable_value(&mut tool.key_params.kind, AlignmentKeyKind::TaperedPin, "Tapered Pin");
    });
    ui.add(egui::Slider::new(&mut tool.key_params.width, 0.05..=1.5).text("Width / Dia"));
    ui.add(egui::Slider::new(&mut tool.key_params.height, 0.04..=1.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.key_params.length, 0.05..=2.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.key_params.clearance, 0.0..=0.05).text("Print Clearance"));
    if ui.button("Spawn Alignment Key / Pin").clicked() {
        spawn_cad_mesh(state, "Split_Alignment_Key", generate_alignment_key_solid(&tool.key_params), "Spawned 3D-print alignment key");
    }
}

pub(super) fn draw_heatsink_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.heatsink_params.base_width, 0.3..=4.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.base_depth, 0.3..=4.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_count, 3..=24).text("Fins"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_height, 0.1..=2.0).text("Fin Height"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_thickness, 0.01..=0.2).text("Fin Thick"));
    if ui.button("Spawn Finned Heatsink").clicked() {
        spawn_cad_mesh(state, "Finned_Heatsink", generate_heatsink_solid(&tool.heatsink_params), "Spawned finned heatsink");
    }
}

pub(super) fn draw_enclosure_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.enclosure_params.width, 0.3..=6.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.enclosure_params.depth, 0.3..=6.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.enclosure_params.height, 0.2..=4.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.enclosure_params.wall_thickness, 0.02..=0.4).text("Wall"));
    ui.checkbox(&mut tool.enclosure_params.corner_standoffs, "Corner PCB Standoffs");
    if ui.button("Spawn Project Enclosure").clicked() {
        spawn_cad_mesh(state, "Project_Enclosure", generate_enclosure_box(&tool.enclosure_params), "Spawned project enclosure box");
    }
}

pub(super) fn draw_keyed_shaft_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.shaft_params.main_radius, 0.08..=1.5).text("Main R"));
    ui.add(egui::Slider::new(&mut tool.shaft_params.main_length, 0.2..=6.0).text("Main Length"));
    ui.add(egui::Slider::new(&mut tool.shaft_params.journal_radius, 0.04..=1.2).text("Journal R"));
    ui.add(egui::Slider::new(&mut tool.shaft_params.journal_length, 0.1..=3.0).text("Journal Length"));
    ui.add(egui::Slider::new(&mut tool.shaft_params.key_width, 0.02..=0.4).text("Key Width"));
    if ui.button("Spawn Keyed Drive Shaft").clicked() {
        spawn_cad_mesh(state, "Keyed_Drive_Shaft", generate_keyed_shaft(&tool.shaft_params), "Spawned stepped keyed drive shaft");
    }
}

pub(super) fn draw_l_bracket_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.bracket_params.leg_a, 0.3..=4.0).text("Leg A"));
    ui.add(egui::Slider::new(&mut tool.bracket_params.leg_b, 0.3..=4.0).text("Leg B"));
    ui.add(egui::Slider::new(&mut tool.bracket_params.width, 0.2..=3.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.bracket_params.thickness, 0.03..=0.5).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.bracket_params.hole_radius, 0.02..=0.4).text("Hole R"));
    if ui.button("Spawn L-Bracket").clicked() {
        spawn_cad_mesh(state, "Mounting_LBracket", generate_l_bracket(&tool.bracket_params), "Spawned L-shaped mounting bracket");
    }
}

pub(super) fn draw_enclosure_lid_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.lid_params.width, 0.3..=6.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.lid_params.depth, 0.3..=6.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.lid_params.lid_thickness, 0.02..=0.4).text("Lid Thick"));
    ui.add(egui::Slider::new(&mut tool.lid_params.lip_height, 0.02..=0.5).text("Lip Height"));
    ui.add(egui::Slider::new(&mut tool.lid_params.clearance, 0.0..=0.06).text("Fit Clearance"));
    if ui.button("Spawn Enclosure Lid").clicked() {
        spawn_cad_mesh(state, "Project_Enclosure_Lid", generate_enclosure_lid(&tool.lid_params), "Spawned lipped enclosure lid");
    }
}

pub(super) fn draw_shaft_coupler_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.coupler_params.outer_radius, 0.1..=1.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.coupler_params.bore_a_radius, 0.02..=1.0).text("Bore A R"));
    ui.add(egui::Slider::new(&mut tool.coupler_params.bore_b_radius, 0.02..=1.0).text("Bore B R"));
    ui.add(egui::Slider::new(&mut tool.coupler_params.length, 0.1..=3.0).text("Length"));
    if ui.button("Spawn Shaft Coupler").clicked() {
        spawn_cad_mesh(state, "Shaft_Coupler", generate_shaft_coupler(&tool.coupler_params), "Spawned rigid stepped shaft coupler");
    }
}

pub(super) fn draw_tslot_rail_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.tslot_params.profile_size, 0.2..=2.0).text("Profile Size"));
    ui.add(egui::Slider::new(&mut tool.tslot_params.length, 0.2..=10.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.tslot_params.slot_width, 0.04..=0.5).text("Slot Width"));
    ui.add(egui::Slider::new(&mut tool.tslot_params.slot_depth, 0.04..=0.5).text("Slot Depth"));
    if ui.button("Spawn T-Slot Rail").clicked() {
        spawn_cad_mesh(state, "TSlot_Extrusion", generate_tslot_rail(&tool.tslot_params), "Spawned Aluminum T-Slot rail");
    }
}

pub(super) fn draw_nema_mount_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("NEMA Frame")
        .selected_text(tool.nema_params.frame.label())
        .show_ui(ui, |ui| {
            for f in [NemaFrameSize::Nema17, NemaFrameSize::Nema23, NemaFrameSize::Nema34] {
                ui.selectable_value(&mut tool.nema_params.frame, f, f.label());
            }
        });
    ui.add(egui::Slider::new(&mut tool.nema_params.thickness_mm, 2.0..=15.0).text("Thickness (mm)"));
    ui.add(egui::Slider::new(&mut tool.nema_params.scale_factor, 1.0..=120.0).text("Scale"));
    if ui.button("Spawn NEMA Motor Mount").clicked() {
        spawn_cad_mesh(state, format!("{:?}_Mount", tool.nema_params.frame), generate_nema_mount_plate(&tool.nema_params), "Spawned NEMA stepper motor mount");
    }
}

pub(super) fn draw_saddle_clamp_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.clamp_params.pipe_radius, 0.08..=1.5).text("Pipe R"));
    ui.add(egui::Slider::new(&mut tool.clamp_params.strap_thickness, 0.02..=0.3).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.clamp_params.strap_width, 0.08..=1.5).text("Width"));
    ui.add(egui::Slider::new(&mut tool.clamp_params.ear_length, 0.08..=1.0).text("Ear Length"));
    if ui.button("Spawn Pipe Saddle Clamp").clicked() {
        spawn_cad_mesh(state, "Pipe_Saddle_Clamp", generate_pipe_saddle_clamp(&tool.clamp_params), "Spawned pipe saddle clamp");
    }
}

pub(super) fn draw_hex_spacer_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.spacer_params.across_flats_radius, 0.06..=1.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.spacer_params.bore_radius, 0.02..=0.6).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.spacer_params.length, 0.05..=2.0).text("Length"));
    if ui.button("Spawn Hex Standoff Spacer").clicked() {
        spawn_cad_mesh(state, "Hex_Spacer", generate_hex_spacer(&tool.spacer_params), "Spawned hex standoff spacer");
    }
}

pub(super) fn draw_din_rail_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.din_rail_params.length, 0.4..=10.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.din_rail_params.rail_width, 0.3..=1.5).text("Width"));
    ui.add(egui::Slider::new(&mut tool.din_rail_params.rail_height, 0.08..=0.5).text("Height"));
    if ui.button("Spawn DIN-35 Rail").clicked() {
        spawn_cad_mesh(state, "DIN35_Rail", generate_din_rail(&tool.din_rail_params), "Spawned DIN-35 top-hat rail");
    }
}

pub(super) fn draw_bushing_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.bushing_params.outer_radius, 0.08..=1.2).text("Sleeve R"));
    ui.add(egui::Slider::new(&mut tool.bushing_params.bore_radius, 0.02..=0.9).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.bushing_params.flange_radius, 0.12..=1.6).text("Flange R"));
    ui.add(egui::Slider::new(&mut tool.bushing_params.total_length, 0.1..=2.0).text("Length"));
    if ui.button("Spawn Flanged Bushing").clicked() {
        spawn_cad_mesh(state, "Flanged_Bushing", generate_flanged_bushing(&tool.bushing_params), "Spawned flanged sleeve bushing");
    }
}

pub(super) fn draw_dish_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.dish_params.rim_radius, 0.2..=3.0).text("Rim R"));
    ui.add(egui::Slider::new(&mut tool.dish_params.focal_length, 0.1..=3.0).text("Focal Len"));
    ui.add(egui::Slider::new(&mut tool.dish_params.wall_thickness, 0.02..=0.3).text("Thickness"));
    if ui.button("Spawn Parabolic Dish").clicked() {
        spawn_cad_mesh(state, "Parabolic_Dish", generate_parabolic_dish(&tool.dish_params), "Spawned parabolic reflector dish");
    }
}

pub(super) fn draw_belleville_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.belleville_params.outer_radius, 0.1..=1.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.belleville_params.bore_radius, 0.03..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.belleville_params.cone_height, 0.0..=0.4).text("Cone Height"));
    ui.add(egui::Slider::new(&mut tool.belleville_params.thickness, 0.01..=0.2).text("Thickness"));
    if ui.button("Spawn Belleville Spring").clicked() {
        spawn_cad_mesh(state, "Belleville_Washer", generate_belleville_washer(&tool.belleville_params), "Spawned Belleville disc spring");
    }
}

pub(super) fn draw_cam_lobe_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.cam_params.base_radius, 0.1..=1.5).text("Base R"));
    ui.add(egui::Slider::new(&mut tool.cam_params.lift, 0.02..=1.0).text("Cam Lift"));
    ui.add(egui::Slider::new(&mut tool.cam_params.thickness, 0.04..=0.8).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.cam_params.bore_radius, 0.02..=0.8).text("Bore R"));
    if ui.button("Spawn Rotary Cam Lobe").clicked() {
        spawn_cad_mesh(state, "Cam_Lobe", generate_cam_lobe(&tool.cam_params), "Spawned rotary cam lobe");
    }
}

pub(super) fn draw_vent_grille_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.grille_params.width, 0.4..=5.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.grille_params.depth, 0.4..=5.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.grille_params.rows, 1..=6).text("Rows"));
    ui.add(egui::Slider::new(&mut tool.grille_params.cols, 1..=6).text("Cols"));
    ui.add(egui::Slider::new(&mut tool.grille_params.hole_radius, 0.02..=0.3).text("Hole R"));
    if ui.button("Spawn Vent Grille Plate").clicked() {
        spawn_cad_mesh(state, "Vent_Grille", generate_vent_grille_plate(&tool.grille_params), "Spawned perforated vent grille");
    }
}

pub(super) fn draw_shaft_collar_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.collar_params.outer_radius, 0.1..=1.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.collar_params.bore_radius, 0.03..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.collar_params.width, 0.06..=1.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.collar_params.set_screw_radius, 0.01..=0.2).text("Set Screw R"));
    if ui.button("Spawn Shaft Collar").clicked() {
        spawn_cad_mesh(state, "Shaft_Collar", generate_shaft_collar(&tool.collar_params), "Spawned shaft collar");
    }
}

pub(super) fn draw_geneva_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.geneva_params.outer_radius, 0.2..=2.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.geneva_params.bore_radius, 0.03..=0.8).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.geneva_params.thickness, 0.04..=0.8).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.geneva_params.slot_count, 3..=12).text("Slots"));
    if ui.button("Spawn Geneva Wheel").clicked() {
        spawn_cad_mesh(state, "Geneva_Wheel", generate_geneva_wheel(&tool.geneva_params), "Spawned Geneva indexing wheel");
    }
}

pub(super) fn draw_funnel_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.funnel_params.top_radius, 0.1..=3.0).text("Top R"));
    ui.add(egui::Slider::new(&mut tool.funnel_params.bottom_radius, 0.05..=2.0).text("Bottom R"));
    ui.add(egui::Slider::new(&mut tool.funnel_params.height, 0.1..=4.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.funnel_params.wall_thickness, 0.01..=0.3).text("Wall"));
    if ui.button("Spawn Tapered Funnel").clicked() {
        spawn_cad_mesh(state, "Tapered_Funnel", generate_tapered_funnel(&tool.funnel_params), "Spawned tapered funnel");
    }
}

pub(super) fn draw_rack_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.rack_params.length, 0.1..=5.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.rack_params.module_size, 0.01..=0.2).text("Module"));
    ui.add(egui::Slider::new(&mut tool.rack_params.tooth_count, 4..=64).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.rack_params.height, 0.02..=1.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.rack_params.thickness, 0.02..=0.5).text("Thickness"));
    if ui.button("Spawn Gear Rack").clicked() {
        spawn_cad_mesh(state, "Gear_Rack", generate_rack(&tool.rack_params), "Spawned linear gear rack");
    }
}

pub(super) fn draw_worm_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.worm_params.lead_radius, 0.05..=1.0).text("Lead R"));
    ui.add(egui::Slider::new(&mut tool.worm_params.bore_radius, 0.01..=0.4).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.worm_params.length, 0.05..=3.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.worm_params.module_size, 0.01..=0.2).text("Module"));
    ui.add(egui::Slider::new(&mut tool.worm_params.starts, 1..=4).text("Starts"));
    ui.add(egui::Slider::new(&mut tool.worm_params.ring_segments, 8..=48).text("Segments"));
    if ui.button("Spawn Worm Body").clicked() {
        spawn_cad_mesh(state, "Worm_Body", generate_worm(&tool.worm_params), "Spawned worm gear body");
    }
}

pub(super) fn draw_bevel_blank_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.bevel_blank_params.num_teeth, 8..=64).text("Teeth"));
    ui.add(egui::Slider::new(&mut tool.bevel_blank_params.module_size, 0.01..=0.2).text("Module"));
    ui.add(egui::Slider::new(&mut tool.bevel_blank_params.pitch_cone_angle_deg, 10.0..=80.0).text("Cone Angle °"));
    ui.add(egui::Slider::new(&mut tool.bevel_blank_params.face_width, 0.05..=1.0).text("Face Width"));
    ui.add(egui::Slider::new(&mut tool.bevel_blank_params.bore_radius, 0.01..=0.4).text("Bore R"));
    if ui.button("Spawn Bevel Blank").clicked() {
        spawn_cad_mesh(state, "Bevel_Blank", generate_bevel_gear_blank(&tool.bevel_blank_params), "Spawned bevel gear blank");
    }
}
