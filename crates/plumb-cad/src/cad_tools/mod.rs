//! Plumb CAD Solid Features, Part Generators & Engineering Calculators UI.

mod calculators;
mod parts_gen;
mod solid_ops;
mod tabs;

pub use tabs::CadToolTab;

use std::cell::RefCell;

use app::state::AppState;
use core_math::{Transform, Vec3};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::config::MaterialDensity;
use geo_kernel::cad_features::{
    AlignmentKeyParams, BearingParams, BellevilleWasherParams, BoltPropertyClass,
    BoltedFlangeParams, CamLobeParams, DinRailParams, EnclosureBoxParams, EnclosureLidParams,
    FastenerParams, FilamentCostParams, FlangedBushingParams, GenevaWheelParams, GussetRibParams,
    HeatsinkParams,
    HelixParams, HexSpacerParams, HoleType, IsoMetricHolePreset, KeyedShaftParams,
    KnurledKnobParams, LBracketParams, MillingCutParams, MountingBossParams, NemaMountParams,
    ORingParams, ParabolicDishParams, PipeElbowParams, PulleyParams, SaddleClampParams,
    ShaftCollarParams, ShaftCouplerParams, SheetMetalBendParams, SnapFitParams, SpurGearParams,
    StructuralBeamParams, BevelGearBlankParams, GearTrainResult, RackParams, TSlotRailParams,
    TaperedFunnelParams, VentGrilleParams, WormParams,
};
use geo_kernel::operators::shell::ShellDirection;
use geo_kernel::Mesh;
use graph_engine::{NodeData, NodeId, SceneNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PatternMode {
    Linear,
    Circular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AxisChoice {
    X,
    Y,
    Z,
}

impl AxisChoice {
    pub(super) fn vec(&self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

pub(super) struct CadToolsState {
    pub(super) open: bool,
    pub(super) tab: CadToolTab,
    pub(super) boolean_op: BooleanOp,
    pub(super) boolean_target: Option<NodeId>,
    pub(super) boolean_tool: Option<NodeId>,
    pub(super) pattern_mode: PatternMode,
    pub(super) lin_count_x: usize,
    pub(super) lin_spacing_x: f32,
    pub(super) lin_count_y: usize,
    pub(super) lin_spacing_y: f32,
    pub(super) circ_count: usize,
    pub(super) circ_angle_deg: f32,
    pub(super) circ_axis: AxisChoice,
    pub(super) circ_rotate_instances: bool,
    pub(super) mirror_axis: AxisChoice,
    pub(super) mirror_offset: f32,
    pub(super) mirror_keep_original: bool,
    pub(super) shell_thickness: f32,
    pub(super) shell_direction: ShellDirection,
    pub(super) shell_miter: bool,
    pub(super) hole_preset: IsoMetricHolePreset,
    pub(super) hole_type: HoleType,
    pub(super) hole_unit_scale: f32,
    pub(super) helix_params: HelixParams,
    pub(super) beam_params: StructuralBeamParams,
    pub(super) bevel_width: f32,
    pub(super) bevel_segments: usize,
    pub(super) bevel_min_angle: f32,
    pub(super) split_axis: AxisChoice,
    pub(super) split_offset: f32,
    pub(super) split_fill_cap: bool,
    pub(super) rib_params: GussetRibParams,
    pub(super) boss_params: MountingBossParams,
    pub(super) fit_nominal_mm: f32,
    pub(super) fit_class: geo_kernel::cad_features::IsoFitClass,
    pub(super) revolve_angle_deg: f32,
    pub(super) revolve_segments: usize,
    pub(super) revolve_axis_y: bool,
    pub(super) fastener_params: FastenerParams,
    pub(super) elbow_params: PipeElbowParams,
    pub(super) dxf_axis: AxisChoice,
    pub(super) dxf_offset: f32,
    pub(super) draft_depth: f32,
    pub(super) draft_angle_deg: f32,
    pub(super) sweep_curve_id: Option<NodeId>,
    pub(super) gear_params: SpurGearParams,
    pub(super) heatsink_params: HeatsinkParams,
    pub(super) sheet_bend_params: SheetMetalBendParams,
    pub(super) key_params: AlignmentKeyParams,
    pub(super) knob_params: KnurledKnobParams,
    pub(super) flange_params: BoltedFlangeParams,
    pub(super) milling_params: MillingCutParams,
    pub(super) pulley_params: PulleyParams,
    pub(super) bearing_params: BearingParams,
    pub(super) oring_params: ORingParams,
    pub(super) snap_params: SnapFitParams,
    pub(super) enclosure_params: EnclosureBoxParams,
    pub(super) lid_params: EnclosureLidParams,
    pub(super) shaft_params: KeyedShaftParams,
    pub(super) coupler_params: ShaftCouplerParams,
    pub(super) bracket_params: LBracketParams,
    pub(super) tslot_params: TSlotRailParams,
    pub(super) nema_params: NemaMountParams,
    pub(super) clamp_params: SaddleClampParams,
    pub(super) spacer_params: HexSpacerParams,
    pub(super) din_rail_params: DinRailParams,
    pub(super) bushing_params: FlangedBushingParams,
    pub(super) dish_params: ParabolicDishParams,
    pub(super) belleville_params: BellevilleWasherParams,
    pub(super) cam_params: CamLobeParams,
    pub(super) grille_params: VentGrilleParams,
    pub(super) collar_params: ShaftCollarParams,
    pub(super) geneva_params: GenevaWheelParams,
    pub(super) funnel_params: TaperedFunnelParams,
    pub(super) belt_d1_mm: f32,
    pub(super) belt_d2_mm: f32,
    pub(super) belt_cd_mm: f32,
    pub(super) belt_rpm: f32,
    pub(super) beam_len_mm: f32,
    pub(super) beam_load_n: f32,
    pub(super) beam_e_gpa: f32,
    pub(super) beam_w_mm: f32,
    pub(super) beam_h_mm: f32,
    pub(super) torque_dia_mm: f32,
    pub(super) torque_pitch_mm: f32,
    pub(super) torque_class: BoltPropertyClass,
    pub(super) torque_k: f32,
    pub(super) filament_params: FilamentCostParams,
    pub(super) overhang_thresh_deg: f32,
    pub(super) pcd_mm: f32,
    pub(super) pcd_holes: usize,
    pub(super) pcd_start_deg: f32,
    pub(super) bom_material: MaterialDensity,
    pub(super) rack_params: RackParams,
    pub(super) worm_params: WormParams,
    pub(super) bevel_blank_params: BevelGearBlankParams,
    pub(super) gear_train_input_rpm: f32,
    pub(super) gear_train_stages: Vec<(usize, usize)>,
    pub(super) gear_train_result: Option<GearTrainResult>,
}

impl Default for CadToolsState {
    fn default() -> Self {
        Self {
            open: false,
            tab: CadToolTab::Boolean,
            boolean_op: BooleanOp::Difference,
            boolean_target: None,
            boolean_tool: None,
            pattern_mode: PatternMode::Linear,
            lin_count_x: 3,
            lin_spacing_x: 1.5,
            lin_count_y: 1,
            lin_spacing_y: 1.5,
            circ_count: 6,
            circ_angle_deg: 360.0,
            circ_axis: AxisChoice::Y,
            circ_rotate_instances: true,
            mirror_axis: AxisChoice::X,
            mirror_offset: 0.0,
            mirror_keep_original: true,
            shell_thickness: 0.08,
            shell_direction: ShellDirection::Inward,
            shell_miter: true,
            hole_preset: IsoMetricHolePreset::M6,
            hole_type: HoleType::Counterbore,
            hole_unit_scale: 40.0,
            helix_params: HelixParams::default(),
            beam_params: StructuralBeamParams::default(),
            bevel_width: 0.08,
            bevel_segments: 1,
            bevel_min_angle: 35.0,
            split_axis: AxisChoice::Y,
            split_offset: 0.0,
            split_fill_cap: true,
            rib_params: GussetRibParams::default(),
            boss_params: MountingBossParams::default(),
            fit_nominal_mm: 20.0,
            fit_class: geo_kernel::cad_features::IsoFitClass::H7g6,
            revolve_angle_deg: 360.0,
            revolve_segments: 32,
            revolve_axis_y: true,
            fastener_params: FastenerParams::default(),
            elbow_params: PipeElbowParams::default(),
            dxf_axis: AxisChoice::Y,
            dxf_offset: 0.0,
            draft_depth: 1.0,
            draft_angle_deg: 7.0,
            sweep_curve_id: None,
            gear_params: SpurGearParams::default(),
            heatsink_params: HeatsinkParams::default(),
            sheet_bend_params: SheetMetalBendParams::default(),
            key_params: AlignmentKeyParams::default(),
            knob_params: KnurledKnobParams::default(),
            flange_params: BoltedFlangeParams::default(),
            milling_params: MillingCutParams::default(),
            pulley_params: PulleyParams::default(),
            bearing_params: BearingParams::default(),
            oring_params: ORingParams::default(),
            snap_params: SnapFitParams::default(),
            enclosure_params: EnclosureBoxParams::default(),
            lid_params: EnclosureLidParams::default(),
            shaft_params: KeyedShaftParams::default(),
            coupler_params: ShaftCouplerParams::default(),
            bracket_params: LBracketParams::default(),
            tslot_params: TSlotRailParams::default(),
            nema_params: NemaMountParams::default(),
            clamp_params: SaddleClampParams::default(),
            spacer_params: HexSpacerParams::default(),
            din_rail_params: DinRailParams::default(),
            bushing_params: FlangedBushingParams::default(),
            dish_params: ParabolicDishParams::default(),
            belleville_params: BellevilleWasherParams::default(),
            cam_params: CamLobeParams::default(),
            grille_params: VentGrilleParams::default(),
            collar_params: ShaftCollarParams::default(),
            geneva_params: GenevaWheelParams::default(),
            funnel_params: TaperedFunnelParams::default(),
            belt_d1_mm: 40.0,
            belt_d2_mm: 80.0,
            belt_cd_mm: 150.0,
            belt_rpm: 1200.0,
            beam_len_mm: 200.0,
            beam_load_n: 100.0,
            beam_e_gpa: 200.0,
            beam_w_mm: 20.0,
            beam_h_mm: 10.0,
            torque_dia_mm: 10.0,
            torque_pitch_mm: 1.5,
            torque_class: BoltPropertyClass::Class8_8,
            torque_k: 0.20,
            filament_params: FilamentCostParams::default(),
            overhang_thresh_deg: 45.0,
            pcd_mm: 100.0,
            pcd_holes: 6,
            pcd_start_deg: 0.0,
            bom_material: MaterialDensity::StructuralSteel,
            rack_params: RackParams::default(),
            worm_params: WormParams::default(),
            bevel_blank_params: BevelGearBlankParams::default(),
            gear_train_input_rpm: 1000.0,
            gear_train_stages: vec![(20, 40), (15, 60)],
            gear_train_result: None,
        }
    }
}

thread_local! {
    static CAD_TOOLS: RefCell<CadToolsState> = RefCell::new(CadToolsState::default());
}

pub fn open_cad_tool_tab(tab: CadToolTab) {
    CAD_TOOLS.with(|cell| {
        let mut s = cell.borrow_mut();
        s.open = true;
        s.tab = tab;
    });
}

pub fn is_cad_tools_open() -> bool {
    CAD_TOOLS.with(|cell| cell.borrow().open)
}

pub fn toggle_cad_tools_open() {
    CAD_TOOLS.with(|cell| {
        let mut s = cell.borrow_mut();
        s.open = !s.open;
    });
}

pub(super) fn spawn_cad_mesh(state: &mut AppState, name: impl Into<String>, mesh: Mesh, msg: &str) {
    let name_s = name.into();
    let id = state
        .scene
        .add_node(SceneNode::new_mesh(&name_s, Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message(msg);
}

pub(super) fn selected_mesh_clone(state: &AppState) -> Option<(NodeId, String, Mesh)> {
    let id = state.selected_node?;
    let node = state.scene.nodes.get(id)?;
    if let NodeData::Mesh { base_mesh, .. } = &node.data {
        Some((id, node.name.clone(), base_mesh.clone()))
    } else {
        None
    }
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
        .default_width(370.0)
        .resizable(true)
        .frame(tokens.floating_frame(&ctx, egui::Margin::same(8.0)))
        .show(&ctx, |ui| {
            CAD_TOOLS.with(|cell| {
                let mut tool = cell.borrow_mut();

                ui.horizontal_wrapped(|ui| {
                    for t in CadToolTab::ALL {
                        ui.selectable_value(&mut tool.tab, t, t.label());
                    }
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
