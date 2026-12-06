//! State and mesh helpers for Plumb CAD Solid Features & BOM window.

use super::{CadToolTab};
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
    CompressionSpringParams, RetainingRingParams, SplineShaftParams, SpringRateInput,
    TimingPulleyParams, ChainSprocketParams, TorsionSpringParams, WormGearParams,
    BearingLifeParams,
    InternalRingGearParams, RatchetWheelParams, JawCouplingParams, StepPulleyParams,
    InvoluteGearMeshParams,
    HelicalGearParams, BevelGearParams, WaveSpringParams, OldhamCouplingDiscParams,
    ShaftCriticalSpeedParams,
    PlanetaryCarrierParams, FlexsplineCupParams, TaperLockBushParams,
    CrossRollerRingParams, PressFitParams,
    DishedEndCapParams, PipeReducerParams, OrificePlateParams,
    HydraulicManifoldParams, ThinWallVesselParams,
    ButterflyValveParams, FinStackParams, CentrifugalImpellerParams,
    DovetailSlideParams, PipeFlowInput,
    BallScrewParams, LinearCarriageParams, IdlerBracketParams,
    CycloidalPinWheelParams, LeadScrewCalcInput,
    AngleGussetParams, RackEarParams, TSlotNutParams,
    SplitTubeClampParams, SheetBendingCalcInput,
    VacuumFlangeParams, OpticalPlateParams, LinearStageParams,
    OpticsMountParams, VacuumCalcInput,
};
use geo_kernel::operators::shell::ShellDirection;
use geo_kernel::Mesh;
use graph_engine::{NodeData, NodeId, SceneNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PatternMode {
    Linear,
    Circular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AxisChoice {
    X,
    Y,
    Z,
}

impl AxisChoice {
    pub(crate) fn vec(&self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

pub(crate) struct CadToolsState {
    pub(crate) open: bool,
    pub(crate) tab: CadToolTab,
    pub(crate) boolean_op: BooleanOp,
    pub(crate) boolean_target: Option<NodeId>,
    pub(crate) boolean_tool: Option<NodeId>,
    pub(crate) pattern_mode: PatternMode,
    pub(crate) lin_count_x: usize,
    pub(crate) lin_spacing_x: f32,
    pub(crate) lin_count_y: usize,
    pub(crate) lin_spacing_y: f32,
    pub(crate) circ_count: usize,
    pub(crate) circ_angle_deg: f32,
    pub(crate) circ_axis: AxisChoice,
    pub(crate) circ_rotate_instances: bool,
    pub(crate) mirror_axis: AxisChoice,
    pub(crate) mirror_offset: f32,
    pub(crate) mirror_keep_original: bool,
    pub(crate) shell_thickness: f32,
    pub(crate) shell_direction: ShellDirection,
    pub(crate) shell_miter: bool,
    pub(crate) hole_preset: IsoMetricHolePreset,
    pub(crate) hole_type: HoleType,
    pub(crate) hole_unit_scale: f32,
    pub(crate) helix_params: HelixParams,
    pub(crate) beam_params: StructuralBeamParams,
    pub(crate) bevel_width: f32,
    pub(crate) bevel_segments: usize,
    pub(crate) bevel_min_angle: f32,
    pub(crate) split_axis: AxisChoice,
    pub(crate) split_offset: f32,
    pub(crate) split_fill_cap: bool,
    pub(crate) rib_params: GussetRibParams,
    pub(crate) boss_params: MountingBossParams,
    pub(crate) fit_nominal_mm: f32,
    pub(crate) fit_class: geo_kernel::cad_features::IsoFitClass,
    pub(crate) revolve_angle_deg: f32,
    pub(crate) revolve_segments: usize,
    pub(crate) revolve_axis_y: bool,
    pub(crate) fastener_params: FastenerParams,
    pub(crate) elbow_params: PipeElbowParams,
    pub(crate) dxf_axis: AxisChoice,
    pub(crate) dxf_offset: f32,
    pub(crate) draft_depth: f32,
    pub(crate) draft_angle_deg: f32,
    pub(crate) sweep_curve_id: Option<NodeId>,
    pub(crate) gear_params: SpurGearParams,
    pub(crate) heatsink_params: HeatsinkParams,
    pub(crate) sheet_bend_params: SheetMetalBendParams,
    pub(crate) key_params: AlignmentKeyParams,
    pub(crate) knob_params: KnurledKnobParams,
    pub(crate) flange_params: BoltedFlangeParams,
    pub(crate) milling_params: MillingCutParams,
    pub(crate) pulley_params: PulleyParams,
    pub(crate) bearing_params: BearingParams,
    pub(crate) oring_params: ORingParams,
    pub(crate) snap_params: SnapFitParams,
    pub(crate) enclosure_params: EnclosureBoxParams,
    pub(crate) lid_params: EnclosureLidParams,
    pub(crate) shaft_params: KeyedShaftParams,
    pub(crate) coupler_params: ShaftCouplerParams,
    pub(crate) bracket_params: LBracketParams,
    pub(crate) tslot_params: TSlotRailParams,
    pub(crate) nema_params: NemaMountParams,
    pub(crate) clamp_params: SaddleClampParams,
    pub(crate) spacer_params: HexSpacerParams,
    pub(crate) din_rail_params: DinRailParams,
    pub(crate) bushing_params: FlangedBushingParams,
    pub(crate) dish_params: ParabolicDishParams,
    pub(crate) belleville_params: BellevilleWasherParams,
    pub(crate) cam_params: CamLobeParams,
    pub(crate) grille_params: VentGrilleParams,
    pub(crate) collar_params: ShaftCollarParams,
    pub(crate) geneva_params: GenevaWheelParams,
    pub(crate) funnel_params: TaperedFunnelParams,
    pub(crate) belt_d1_mm: f32,
    pub(crate) belt_d2_mm: f32,
    pub(crate) belt_cd_mm: f32,
    pub(crate) belt_rpm: f32,
    pub(crate) beam_len_mm: f32,
    pub(crate) beam_load_n: f32,
    pub(crate) beam_e_gpa: f32,
    pub(crate) beam_w_mm: f32,
    pub(crate) beam_h_mm: f32,
    pub(crate) torque_dia_mm: f32,
    pub(crate) torque_pitch_mm: f32,
    pub(crate) torque_class: BoltPropertyClass,
    pub(crate) torque_k: f32,
    pub(crate) filament_params: FilamentCostParams,
    pub(crate) overhang_thresh_deg: f32,
    pub(crate) pcd_mm: f32,
    pub(crate) pcd_holes: usize,
    pub(crate) pcd_start_deg: f32,
    pub(crate) bom_material: MaterialDensity,
    pub(crate) rack_params: RackParams,
    pub(crate) worm_params: WormParams,
    pub(crate) bevel_blank_params: BevelGearBlankParams,
    pub(crate) gear_train_input_rpm: f32,
    pub(crate) gear_train_stages: Vec<(usize, usize)>,
    pub(crate) gear_train_result: Option<GearTrainResult>,
    pub(crate) compression_spring_params: CompressionSpringParams,
    pub(crate) retaining_ring_params: RetainingRingParams,
    pub(crate) spline_shaft_params: SplineShaftParams,
    pub(crate) spring_rate_input: SpringRateInput,
    pub(crate) timing_pulley_params: TimingPulleyParams,
    pub(crate) chain_sprocket_params: ChainSprocketParams,
    pub(crate) torsion_spring_params: TorsionSpringParams,
    pub(crate) worm_gear_params: WormGearParams,
    pub(crate) bearing_life_params: BearingLifeParams,
    pub(crate) internal_ring_gear_params: InternalRingGearParams,
    pub(crate) ratchet_wheel_params: RatchetWheelParams,
    pub(crate) jaw_coupling_params: JawCouplingParams,
    pub(crate) step_pulley_params: StepPulleyParams,
    pub(crate) involute_mesh_params: InvoluteGearMeshParams,
    pub(crate) helical_gear_params: HelicalGearParams,
    pub(crate) bevel_gear_params: BevelGearParams,
    pub(crate) wave_spring_params: WaveSpringParams,
    pub(crate) oldham_disc_params: OldhamCouplingDiscParams,
    pub(crate) shaft_nc_params: ShaftCriticalSpeedParams,
    pub(crate) planetary_carrier_params: PlanetaryCarrierParams,
    pub(crate) flexspline_cup_params: FlexsplineCupParams,
    pub(crate) taper_lock_bush_params: TaperLockBushParams,
    pub(crate) cross_roller_ring_params: CrossRollerRingParams,
    pub(crate) press_fit_params: PressFitParams,
    pub(crate) dished_end_cap_params: DishedEndCapParams,
    pub(crate) pipe_reducer_params: PipeReducerParams,
    pub(crate) orifice_plate_params: OrificePlateParams,
    pub(crate) hydraulic_manifold_params: HydraulicManifoldParams,
    pub(crate) thin_wall_vessel_params: ThinWallVesselParams,
    pub(crate) butterfly_valve_params: ButterflyValveParams,
    pub(crate) fin_stack_params: FinStackParams,
    pub(crate) impeller_params: CentrifugalImpellerParams,
    pub(crate) dovetail_slide_params: DovetailSlideParams,
    pub(crate) pipe_flow_input: PipeFlowInput,
    pub(crate) ball_screw_params: BallScrewParams,
    pub(crate) linear_carriage_params: LinearCarriageParams,
    pub(crate) idler_bracket_params: IdlerBracketParams,
    pub(crate) cycloidal_pinwheel_params: CycloidalPinWheelParams,
    pub(crate) lead_screw_calc_input: LeadScrewCalcInput,
    pub(crate) angle_gusset_params: AngleGussetParams,
    pub(crate) rack_ear_params: RackEarParams,
    pub(crate) tslot_nut_params: TSlotNutParams,
    pub(crate) split_tube_clamp_params: SplitTubeClampParams,
    pub(crate) sheet_bending_calc_input: SheetBendingCalcInput,
    pub(crate) vacuum_flange_params: VacuumFlangeParams,
    pub(crate) optical_plate_params: OpticalPlateParams,
    pub(crate) linear_stage_params: LinearStageParams,
    pub(crate) optics_mount_params: OpticsMountParams,
    pub(crate) vacuum_calc_input: VacuumCalcInput,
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
            compression_spring_params: CompressionSpringParams::default(),
            retaining_ring_params: RetainingRingParams::default(),
            spline_shaft_params: SplineShaftParams::default(),
            spring_rate_input: SpringRateInput::default(),
            timing_pulley_params: TimingPulleyParams::default(),
            chain_sprocket_params: ChainSprocketParams::default(),
            torsion_spring_params: TorsionSpringParams::default(),
            worm_gear_params: WormGearParams::default(),
            bearing_life_params: BearingLifeParams::default(),
            internal_ring_gear_params: InternalRingGearParams::default(),
            ratchet_wheel_params: RatchetWheelParams::default(),
            jaw_coupling_params: JawCouplingParams::default(),
            step_pulley_params: StepPulleyParams::default(),
            involute_mesh_params: InvoluteGearMeshParams::default(),
            helical_gear_params: HelicalGearParams::default(),
            bevel_gear_params: BevelGearParams::default(),
            wave_spring_params: WaveSpringParams::default(),
            oldham_disc_params: OldhamCouplingDiscParams::default(),
            shaft_nc_params: ShaftCriticalSpeedParams::default(),
            planetary_carrier_params: PlanetaryCarrierParams::default(),
            flexspline_cup_params: FlexsplineCupParams::default(),
            taper_lock_bush_params: TaperLockBushParams::default(),
            cross_roller_ring_params: CrossRollerRingParams::default(),
            press_fit_params: PressFitParams::default(),
            dished_end_cap_params: DishedEndCapParams::default(),
            pipe_reducer_params: PipeReducerParams::default(),
            orifice_plate_params: OrificePlateParams::default(),
            hydraulic_manifold_params: HydraulicManifoldParams::default(),
            thin_wall_vessel_params: ThinWallVesselParams::default(),
            butterfly_valve_params: ButterflyValveParams::default(),
            fin_stack_params: FinStackParams::default(),
            impeller_params: CentrifugalImpellerParams::default(),
            dovetail_slide_params: DovetailSlideParams::default(),
            pipe_flow_input: PipeFlowInput::default(),
            ball_screw_params: BallScrewParams::default(),
            linear_carriage_params: LinearCarriageParams::default(),
            idler_bracket_params: IdlerBracketParams::default(),
            cycloidal_pinwheel_params: CycloidalPinWheelParams::default(),
            lead_screw_calc_input: LeadScrewCalcInput::default(),
            angle_gusset_params: AngleGussetParams::default(),
            rack_ear_params: RackEarParams::default(),
            tslot_nut_params: TSlotNutParams::default(),
            split_tube_clamp_params: SplitTubeClampParams::default(),
            sheet_bending_calc_input: SheetBendingCalcInput::default(),
            vacuum_flange_params: VacuumFlangeParams::default(),
            optical_plate_params: OpticalPlateParams::default(),
            linear_stage_params: LinearStageParams::default(),
            optics_mount_params: OpticsMountParams::default(),
            vacuum_calc_input: VacuumCalcInput::default(),
        }
    }
}

thread_local! {
    pub(super) static CAD_TOOLS: RefCell<CadToolsState> = RefCell::new(CadToolsState::default());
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

pub(crate) fn spawn_cad_mesh(state: &mut AppState, name: impl Into<String>, mesh: Mesh, msg: &str) {
    let name_s = name.into();
    let id = state
        .scene
        .add_node(SceneNode::new_mesh(&name_s, Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message(msg);
}

pub(crate) fn selected_mesh_clone(state: &AppState) -> Option<(NodeId, String, Mesh)> {
    let id = state.selected_node?;
    let node = state.scene.nodes.get(id)?;
    if let NodeData::Mesh { base_mesh, .. } = &node.data {
        Some((id, node.name.clone(), base_mesh.clone()))
    } else {
        None
    }
}

