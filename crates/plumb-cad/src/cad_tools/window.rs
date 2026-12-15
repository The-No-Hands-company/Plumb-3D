//! Floating window layout and tab dispatch for Plumb CAD Solid Features & BOM.

use app::state::AppState;
use super::{advanced_drives_ui, aerospace_uav_ui, automation_robotics_ui, bearings_shafts_ui, calculators, drives_springs_ui, fluid_bodies_ui, gear_couplings_ui, linear_motion_ui, mechatronics_enclosures_ui, optics_vacuum_ui, parts_gen, pneumatics_fixtures_ui, precision_hardware_ui, sheet_metal_chassis_ui, solid_ops, springs_splines_ui, structural_joinery_ui, thermal_valves_ui, CadToolTab};
use super::categories::{category_for_tab, CadCategory};
use super::state::CAD_TOOLS;
use std::cell::RefCell;

thread_local! {
    static CAD_UI_FILTER: RefCell<(CadCategory, String)> =
        const { RefCell::new((CadCategory::SolidOps, String::new())) };
}

pub fn draw_cad_tools_window(state: &mut AppState) {
    let is_open = CAD_TOOLS.with(|cell| cell.borrow().open);
    if !is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let mut keep_open = true;

    egui::Window::new("CAD Solid Features & BOM")
        .open(&mut keep_open)
        .default_width(390.0)
        .resizable(true)
        .frame(tokens.floating_frame(&ctx, egui::Margin::same(8.0)))
        .show(&ctx, |ui| {
            CAD_TOOLS.with(|cell| {
                let mut tool = cell.borrow_mut();

                CAD_UI_FILTER.with(|fcell| {
                    let (ref mut active_cat, ref mut query) = *fcell.borrow_mut();
                    // Sync category to active tab when opened via dock shortcut
                    if *active_cat != CadCategory::All
                        && query.is_empty()
                        && category_for_tab(tool.tab) != *active_cat
                    {
                        *active_cat = category_for_tab(tool.tab);
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Search:").small().color(tokens.text_muted));
                        ui.add(
                            egui::TextEdit::singleline(query)
                                .desired_width(180.0)
                                .hint_text("Filter 135+ CAD tools..."),
                        );
                        if !query.is_empty() && ui.small_button("✕").clicked() {
                            query.clear();
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for cat in CadCategory::ALL {
                            ui.selectable_value(active_cat, cat, cat.label());
                        }
                    });
                    ui.separator();

                    let q_lower = query.trim().to_ascii_lowercase();
                    egui::ScrollArea::vertical()
                        .max_height(104.0)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for t in CadToolTab::ALL {
                                    let cat_ok = *active_cat == CadCategory::All
                                        || !q_lower.is_empty()
                                        || category_for_tab(t) == *active_cat;
                                    let q_ok = q_lower.is_empty()
                                        || t.label().to_ascii_lowercase().contains(&q_lower);
                                    if cat_ok && q_ok {
                                        ui.selectable_value(&mut tool.tab, t, t.label());
                                    }
                                }
                            });
                        });
                });
                ui.separator();

                match tool.tab {
                    CadToolTab::Boolean => solid_ops::draw_boolean_tab(ui, state, &mut tool),
                    CadToolTab::ChamferFillet => solid_ops::draw_chamfer_fillet_tab(ui, state, &mut tool),
                    CadToolTab::SplitBody => solid_ops::draw_split_body_tab(ui, state, &mut tool),
                    CadToolTab::DraftExtrude => solid_ops::draw_draft_extrude_tab(ui, state, &mut tool),
                    CadToolTab::Revolve => solid_ops::draw_revolve_tab(ui, state, &mut tool),
                    CadToolTab::SweepSketch => solid_ops::draw_sweep_sketch_tab(ui, state, &mut tool),
                    CadToolTab::Pattern => solid_ops::draw_pattern_tab(ui, state, &mut tool),
                    CadToolTab::Mirror => solid_ops::draw_mirror_tab(ui, state, &mut tool),
                    CadToolTab::Shell => solid_ops::draw_shell_tab(ui, state, &mut tool),
                    CadToolTab::HoleWizard => parts_gen::draw_hole_tab(ui, state, &mut tool),
                    CadToolTab::Fasteners => parts_gen::draw_fasteners_tab(ui, state, &mut tool),
                    CadToolTab::SpurGear => parts_gen::draw_spur_gear_tab(ui, state, &mut tool),
                    CadToolTab::Pulley => parts_gen::draw_pulley_tab(ui, state, &mut tool),
                    CadToolTab::Bearing => parts_gen::draw_bearing_tab(ui, state, &mut tool),
                    CadToolTab::ORing => parts_gen::draw_oring_tab(ui, state, &mut tool),
                    CadToolTab::SnapFit => parts_gen::draw_snap_fit_tab(ui, state, &mut tool),
                    CadToolTab::RibBoss => parts_gen::draw_rib_boss_tab(ui, state, &mut tool),
                    CadToolTab::HelixThread => parts_gen::draw_helix_tab(ui, state, &mut tool),
                    CadToolTab::Weldment => parts_gen::draw_weldment_tab(ui, state, &mut tool),
                    CadToolTab::PipeElbow => parts_gen::draw_pipe_elbow_tab(ui, state, &mut tool),
                    CadToolTab::BoltedFlange => parts_gen::draw_bolted_flange_tab(ui, state, &mut tool),
                    CadToolTab::KnurledKnob => parts_gen::draw_knurled_knob_tab(ui, state, &mut tool),
                    CadToolTab::SplitKeys => parts_gen::draw_split_keys_tab(ui, state, &mut tool),
                    CadToolTab::Enclosure => parts_gen::draw_enclosure_tab(ui, state, &mut tool),
                    CadToolTab::EnclosureLid => parts_gen::draw_enclosure_lid_tab(ui, state, &mut tool),
                    CadToolTab::KeyedShaft => parts_gen::draw_keyed_shaft_tab(ui, state, &mut tool),
                    CadToolTab::ShaftCoupler => parts_gen::draw_shaft_coupler_tab(ui, state, &mut tool),
                    CadToolTab::LBracket => parts_gen::draw_l_bracket_tab(ui, state, &mut tool),
                    CadToolTab::TSlotRail => parts_gen::draw_tslot_rail_tab(ui, state, &mut tool),
                    CadToolTab::NemaMount => parts_gen::draw_nema_mount_tab(ui, state, &mut tool),
                    CadToolTab::SaddleClamp => parts_gen::draw_saddle_clamp_tab(ui, state, &mut tool),
                    CadToolTab::HexSpacer => parts_gen::draw_hex_spacer_tab(ui, state, &mut tool),
                    CadToolTab::DinRail => parts_gen::draw_din_rail_tab(ui, state, &mut tool),
                    CadToolTab::FlangedBushing => parts_gen::draw_bushing_tab(ui, state, &mut tool),
                    CadToolTab::ParabolicDish => parts_gen::draw_dish_tab(ui, state, &mut tool),
                    CadToolTab::BellevilleSpring => parts_gen::draw_belleville_tab(ui, state, &mut tool),
                    CadToolTab::CamLobe => parts_gen::draw_cam_lobe_tab(ui, state, &mut tool),
                    CadToolTab::VentGrille => parts_gen::draw_vent_grille_tab(ui, state, &mut tool),
                    CadToolTab::ShaftCollar => parts_gen::draw_shaft_collar_tab(ui, state, &mut tool),
                    CadToolTab::GenevaWheel => parts_gen::draw_geneva_tab(ui, state, &mut tool),
                    CadToolTab::TaperedFunnel => parts_gen::draw_funnel_tab(ui, state, &mut tool),
                    CadToolTab::Heatsink => parts_gen::draw_heatsink_tab(ui, state, &mut tool),
                    CadToolTab::Rack => parts_gen::draw_rack_tab(ui, state, &mut tool),
                    CadToolTab::Worm => parts_gen::draw_worm_tab(ui, state, &mut tool),
                    CadToolTab::BevelBlank => parts_gen::draw_bevel_blank_tab(ui, state, &mut tool),
                    CadToolTab::CompressionSpring => springs_splines_ui::draw_compression_spring_tab(ui, state, &mut tool),
                    CadToolTab::RetainingRing => springs_splines_ui::draw_retaining_ring_tab(ui, state, &mut tool),
                    CadToolTab::SplineShaft => springs_splines_ui::draw_spline_shaft_tab(ui, state, &mut tool),
                    CadToolTab::SpringRate => springs_splines_ui::draw_spring_rate_tab(ui, &mut tool),
                    CadToolTab::TimingPulley => drives_springs_ui::draw_timing_pulley_tab(ui, state, &mut tool),
                    CadToolTab::ChainSprocket => drives_springs_ui::draw_chain_sprocket_tab(ui, state, &mut tool),
                    CadToolTab::TorsionSpring => drives_springs_ui::draw_torsion_spring_tab(ui, state, &mut tool),
                    CadToolTab::WormGear => drives_springs_ui::draw_worm_gear_tab(ui, state, &mut tool),
                    CadToolTab::BearingLife => drives_springs_ui::draw_bearing_life_tab(ui, &mut tool),
                    CadToolTab::InternalRingGear => gear_couplings_ui::draw_internal_ring_gear_tab(ui, state, &mut tool),
                    CadToolTab::RatchetWheel => gear_couplings_ui::draw_ratchet_wheel_tab(ui, state, &mut tool),
                    CadToolTab::JawCoupling => gear_couplings_ui::draw_jaw_coupling_tab(ui, state, &mut tool),
                    CadToolTab::StepPulley => gear_couplings_ui::draw_step_pulley_tab(ui, state, &mut tool),
                    CadToolTab::GearMesh => gear_couplings_ui::draw_gear_mesh_tab(ui, &mut tool),
                    CadToolTab::HelicalGear => advanced_drives_ui::draw_helical_gear_tab(ui, state, &mut tool),
                    CadToolTab::BevelGear => advanced_drives_ui::draw_bevel_gear_tab(ui, state, &mut tool),
                    CadToolTab::WaveSpring => advanced_drives_ui::draw_wave_spring_tab(ui, state, &mut tool),
                    CadToolTab::OldhamDisc => advanced_drives_ui::draw_oldham_disc_tab(ui, state, &mut tool),
                    CadToolTab::ShaftCriticalSpeed => advanced_drives_ui::draw_shaft_nc_tab(ui, &mut tool),
                    CadToolTab::PlanetaryCarrier => precision_hardware_ui::draw_planetary_carrier_tab(ui, state, &mut tool),
                    CadToolTab::FlexsplineCup => precision_hardware_ui::draw_flexspline_cup_tab(ui, state, &mut tool),
                    CadToolTab::TaperLockBush => precision_hardware_ui::draw_taper_lock_bush_tab(ui, state, &mut tool),
                    CadToolTab::CrossRollerRing => precision_hardware_ui::draw_cross_roller_ring_tab(ui, state, &mut tool),
                    CadToolTab::PressFit => precision_hardware_ui::draw_press_fit_tab(ui, &mut tool),
                    CadToolTab::DishedEndCap => fluid_bodies_ui::draw_dished_end_cap_tab(ui, state, &mut tool),
                    CadToolTab::PipeReducer => fluid_bodies_ui::draw_pipe_reducer_tab(ui, state, &mut tool),
                    CadToolTab::OrificePlate => fluid_bodies_ui::draw_orifice_plate_tab(ui, state, &mut tool),
                    CadToolTab::HydraulicManifold => fluid_bodies_ui::draw_hydraulic_manifold_tab(ui, state, &mut tool),
                    CadToolTab::ThinWallVessel => fluid_bodies_ui::draw_thin_wall_vessel_tab(ui, &mut tool),
                    CadToolTab::ButterflyValve => thermal_valves_ui::draw_butterfly_valve_tab(ui, state, &mut tool),
                    CadToolTab::FinStack => thermal_valves_ui::draw_fin_stack_tab(ui, state, &mut tool),
                    CadToolTab::CentrifugalImpeller => thermal_valves_ui::draw_centrifugal_impeller_tab(ui, state, &mut tool),
                    CadToolTab::DovetailSlide => thermal_valves_ui::draw_dovetail_slide_tab(ui, state, &mut tool),
                    CadToolTab::PipeFlowLoss => thermal_valves_ui::draw_pipe_flow_tab(ui, &mut tool),
                    CadToolTab::BallScrew => linear_motion_ui::draw_ball_screw_tab(ui, state, &mut tool),
                    CadToolTab::LinearCarriage => linear_motion_ui::draw_linear_carriage_tab(ui, state, &mut tool),
                    CadToolTab::IdlerBracket => linear_motion_ui::draw_idler_bracket_tab(ui, state, &mut tool),
                    CadToolTab::CycloidalPinWheel => linear_motion_ui::draw_cycloidal_pinwheel_tab(ui, state, &mut tool),
                    CadToolTab::LeadScrewCalc => linear_motion_ui::draw_lead_screw_calc_tab(ui, &mut tool),
                    CadToolTab::AngleGusset => structural_joinery_ui::draw_angle_gusset_tab(ui, state, &mut tool),
                    CadToolTab::RackEar => structural_joinery_ui::draw_rack_ear_tab(ui, state, &mut tool),
                    CadToolTab::TSlotNut => structural_joinery_ui::draw_tslot_nut_tab(ui, state, &mut tool),
                    CadToolTab::SplitTubeClamp => structural_joinery_ui::draw_split_tube_clamp_tab(ui, state, &mut tool),
                    CadToolTab::SheetBendingCalc => structural_joinery_ui::draw_sheet_bending_calc_tab(ui, &mut tool),
                    CadToolTab::VacuumFlange => optics_vacuum_ui::draw_vacuum_flange_tab(ui, state, &mut tool),
                    CadToolTab::OpticalPlate => optics_vacuum_ui::draw_optical_plate_tab(ui, state, &mut tool),
                    CadToolTab::LinearStage => optics_vacuum_ui::draw_linear_stage_tab(ui, state, &mut tool),
                    CadToolTab::OpticsMount => optics_vacuum_ui::draw_optics_mount_tab(ui, state, &mut tool),
                    CadToolTab::VacuumCalc => optics_vacuum_ui::draw_vacuum_calc_tab(ui, &mut tool),
                    CadToolTab::PneumaticCylinder => pneumatics_fixtures_ui::draw_pneumatic_cylinder_tab(ui, state, &mut tool),
                    CadToolTab::HoseBarb => pneumatics_fixtures_ui::draw_hose_barb_tab(ui, state, &mut tool),
                    CadToolTab::VBlock => pneumatics_fixtures_ui::draw_v_block_tab(ui, state, &mut tool),
                    CadToolTab::ThumbScrew => pneumatics_fixtures_ui::draw_thumb_screw_tab(ui, state, &mut tool),
                    CadToolTab::PneumaticCalc => pneumatics_fixtures_ui::draw_pneumatic_calc_tab(ui, &mut tool),
                    CadToolTab::DeepGrooveBearing => bearings_shafts_ui::draw_ball_bearing_tab(ui, state, &mut tool),
                    CadToolTab::PillowBlock => bearings_shafts_ui::draw_pillow_block_tab(ui, state, &mut tool),
                    CadToolTab::SteppedShaft => bearings_shafts_ui::draw_stepped_shaft_tab(ui, state, &mut tool),
                    CadToolTab::ClampingCollar => bearings_shafts_ui::draw_clamping_collar_tab(ui, state, &mut tool),
                    CadToolTab::ShaftTorsionCalc => bearings_shafts_ui::draw_shaft_torsion_calc_tab(ui, &mut tool),
                    CadToolTab::FlangedBracket => sheet_metal_chassis_ui::draw_flanged_bracket_tab(ui, state, &mut tool),
                    CadToolTab::DinRailClip => sheet_metal_chassis_ui::draw_din_rail_clip_tab(ui, state, &mut tool),
                    CadToolTab::SlottedChannel => sheet_metal_chassis_ui::draw_slotted_channel_tab(ui, state, &mut tool),
                    CadToolTab::GussetPlate => sheet_metal_chassis_ui::draw_gusset_plate_tab(ui, state, &mut tool),
                    CadToolTab::PressBrakeTonnage => sheet_metal_chassis_ui::draw_press_brake_tonnage_tab(ui, &mut tool),
                    CadToolTab::StepperMotor => mechatronics_enclosures_ui::draw_stepper_motor_tab(ui, state, &mut tool),
                    CadToolTab::AluminumExtrusion => mechatronics_enclosures_ui::draw_aluminum_extrusion_tab(ui, state, &mut tool),
                    CadToolTab::DinRailEnclosure => mechatronics_enclosures_ui::draw_din_rail_enclosure_tab(ui, state, &mut tool),
                    CadToolTab::HeatSinkExtrusion => mechatronics_enclosures_ui::draw_heat_sink_extrusion_tab(ui, state, &mut tool),
                    CadToolTab::HeatsinkThermalCalc => mechatronics_enclosures_ui::draw_heatsink_thermal_tab(ui, &mut tool),
                    CadToolTab::ConveyorRoller => automation_robotics_ui::draw_conveyor_roller_tab(ui, state, &mut tool),
                    CadToolTab::GripperFinger => automation_robotics_ui::draw_gripper_finger_tab(ui, state, &mut tool),
                    CadToolTab::SensorBracket => automation_robotics_ui::draw_sensor_bracket_tab(ui, state, &mut tool),
                    CadToolTab::CableChainLink => automation_robotics_ui::draw_cable_chain_link_tab(ui, state, &mut tool),
                    CadToolTab::ServoTorqueCalc => automation_robotics_ui::draw_servo_torque_calc_tab(ui, &mut tool),
                    CadToolTab::NacaWing => aerospace_uav_ui::draw_naca_wing_tab(ui, state, &mut tool),
                    CadToolTab::DroneMotorMount => aerospace_uav_ui::draw_drone_motor_mount_tab(ui, state, &mut tool),
                    CadToolTab::PropellerSpinner => aerospace_uav_ui::draw_propeller_spinner_tab(ui, state, &mut tool),
                    CadToolTab::BulkheadFrame => aerospace_uav_ui::draw_bulkhead_frame_tab(ui, state, &mut tool),
                    CadToolTab::WingLiftDragCalc => aerospace_uav_ui::draw_wing_lift_drag_tab(ui, &mut tool),
                    CadToolTab::GearTrain => calculators::draw_gear_train_tab(ui, &mut tool),
                    CadToolTab::BeltDrive => calculators::draw_belt_drive_tab(ui, &mut tool),
                    CadToolTab::SheetBend => calculators::draw_sheet_bend_tab(ui, &mut tool),
                    CadToolTab::IsoFits => calculators::draw_iso_fits_tab(ui, &mut tool),
                    CadToolTab::TapDrill => calculators::draw_tap_drill_tab(ui),
                    CadToolTab::BoltCircle => calculators::draw_bolt_circle_tab(ui, &mut tool),
                    CadToolTab::BoltTorque => calculators::draw_bolt_torque_tab(ui, &mut tool),
                    CadToolTab::BeamDeflection => calculators::draw_beam_deflection_tab(ui, &mut tool),
                    CadToolTab::FeedsSpeeds => calculators::draw_feeds_speeds_tab(ui, &mut tool),
                    CadToolTab::MassInertia => calculators::draw_mass_inertia_tab(ui, state, &mut tool),
                    CadToolTab::OverhangCheck => calculators::draw_overhang_tab(ui, state, &mut tool),
                    CadToolTab::PrintCost => calculators::draw_print_cost_tab(ui, state, &mut tool),
                    CadToolTab::SectionDxf => calculators::draw_section_dxf_tab(ui, state, &mut tool),
                    CadToolTab::Bom => calculators::draw_bom_tab(ui, state, &mut tool),
                }
            });
        });

    if !keep_open {
        CAD_TOOLS.with(|cell| cell.borrow_mut().open = false);
    }
}
