//! Plumb CAD Solid Features, Patterns, Mirror, Shell, Hole Wizard, Threads, Weldments & BOM UI.

use std::cell::RefCell;

use app::state::AppState;
use core_math::{Transform, Vec2, Vec3};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::config::MaterialDensity;
use geo_kernel::cad_audit::mass_props::compute_mass_properties;
use geo_kernel::cad_features::{
    chamfer_or_fillet_sharp_edges, circular_pattern_mesh, compute_iso_fit,
    compute_milling_feeds_speeds, compute_sheet_metal_bend, export_section_dxf,
    extrude_sketch_with_draft, extract_plane_section_segments, format_bom_csv,
    generate_alignment_key_solid, generate_bearing_solid, generate_bolted_flange_solid,
    generate_bom_entries, generate_fastener_solid, generate_gusset_rib, generate_heatsink_solid,
    generate_helix_solid, generate_hole_cutter, generate_knurled_knob_solid,
    generate_mounting_boss, generate_oring_solid, generate_pipe_elbow, generate_pulley_solid,
    generate_snap_fit_hook, generate_spur_gear_solid, generate_structural_beam,
    iso_metric_tap_drill_table, linear_pattern_mesh, mirror_mesh_plane, AlignmentKeyKind,
    AlignmentKeyParams, BearingParams, BoltedFlangeParams, FastenerKind, FastenerParams,
    FitCategory, GussetRibParams, HeatsinkParams, HelixParams, HelixProfile, HoleType,
    HoleWizardParams, IsoFitClass, IsoMetricHolePreset, KnurledKnobParams, MillingCutParams,
    MountingBossParams, ORingParams, PipeElbowParams, PulleyParams, SheetMetalBendParams,
    SnapFitParams, SpurGearParams, StructuralBeamParams, StructuralProfile,
};
use geo_kernel::operators::shell::{ShellDirection, ShellSettings};
use geo_kernel::{revolve_sketch, sweep_sketch_along_points, Mesh};
use graph_engine::{NodeData, NodeId, SceneNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CadToolTab {
    Boolean,
    ChamferFillet,
    SplitBody,
    DraftExtrude,
    Revolve,
    SweepSketch,
    Pattern,
    Mirror,
    Shell,
    HoleWizard,
    Fasteners,
    SpurGear,
    Pulley,
    Bearing,
    ORing,
    SnapFit,
    RibBoss,
    HelixThread,
    Weldment,
    PipeElbow,
    BoltedFlange,
    KnurledKnob,
    SplitKeys,
    Heatsink,
    SheetBend,
    IsoFits,
    TapDrill,
    FeedsSpeeds,
    MassInertia,
    SectionDxf,
    Bom,
}

impl CadToolTab {
    const ALL: [Self; 31] = [
        Self::Boolean,
        Self::ChamferFillet,
        Self::SplitBody,
        Self::DraftExtrude,
        Self::Revolve,
        Self::SweepSketch,
        Self::Pattern,
        Self::Mirror,
        Self::Shell,
        Self::HoleWizard,
        Self::Fasteners,
        Self::SpurGear,
        Self::Pulley,
        Self::Bearing,
        Self::ORing,
        Self::SnapFit,
        Self::RibBoss,
        Self::HelixThread,
        Self::Weldment,
        Self::PipeElbow,
        Self::BoltedFlange,
        Self::KnurledKnob,
        Self::SplitKeys,
        Self::Heatsink,
        Self::SheetBend,
        Self::IsoFits,
        Self::TapDrill,
        Self::FeedsSpeeds,
        Self::MassInertia,
        Self::SectionDxf,
        Self::Bom,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::Boolean => "Boolean",
            Self::ChamferFillet => "Chamfer/Fillet",
            Self::SplitBody => "Split Body",
            Self::DraftExtrude => "Draft Extrude",
            Self::Revolve => "Revolve",
            Self::SweepSketch => "Sweep",
            Self::Pattern => "Pattern",
            Self::Mirror => "Mirror",
            Self::Shell => "Shell",
            Self::HoleWizard => "Hole Wizard",
            Self::Fasteners => "Fasteners",
            Self::SpurGear => "Spur Gear",
            Self::Pulley => "Pulley",
            Self::Bearing => "Bearing",
            Self::ORing => "O-Ring",
            Self::SnapFit => "Snap-Fit",
            Self::RibBoss => "Rib & Boss",
            Self::HelixThread => "Helix/Thread",
            Self::Weldment => "Weldment",
            Self::PipeElbow => "Pipe Elbow",
            Self::BoltedFlange => "Flange",
            Self::KnurledKnob => "Knob",
            Self::SplitKeys => "Split Keys",
            Self::Heatsink => "Heatsink",
            Self::SheetBend => "Sheet Bend",
            Self::IsoFits => "ISO Fits",
            Self::TapDrill => "Tap Drill",
            Self::FeedsSpeeds => "Feeds/RPM",
            Self::MassInertia => "Mass/Inertia",
            Self::SectionDxf => "Section DXF",
            Self::Bom => "BOM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PatternMode {
    Linear,
    Circular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AxisChoice {
    X,
    Y,
    Z,
}

impl AxisChoice {
    fn vec(&self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

struct CadToolsState {
    open: bool,
    tab: CadToolTab,
    // Boolean
    boolean_op: BooleanOp,
    boolean_target: Option<NodeId>,
    boolean_tool: Option<NodeId>,
    // Pattern
    pattern_mode: PatternMode,
    lin_count_x: usize,
    lin_spacing_x: f32,
    lin_count_y: usize,
    lin_spacing_y: f32,
    circ_count: usize,
    circ_angle_deg: f32,
    circ_axis: AxisChoice,
    circ_rotate_instances: bool,
    // Mirror
    mirror_axis: AxisChoice,
    mirror_offset: f32,
    mirror_keep_original: bool,
    // Shell
    shell_thickness: f32,
    shell_direction: ShellDirection,
    shell_miter: bool,
    // Hole Wizard
    hole_preset: IsoMetricHolePreset,
    hole_type: HoleType,
    hole_unit_scale: f32,
    // Helix / Thread
    helix_params: HelixParams,
    // Weldment
    beam_params: StructuralBeamParams,
    // Chamfer / Fillet
    bevel_width: f32,
    bevel_segments: usize,
    bevel_min_angle: f32,
    // Split Body
    split_axis: AxisChoice,
    split_offset: f32,
    split_fill_cap: bool,
    // Rib & Boss
    rib_params: GussetRibParams,
    boss_params: MountingBossParams,
    // ISO Fits
    fit_nominal_mm: f32,
    fit_class: IsoFitClass,
    // Revolve Sketch
    revolve_angle_deg: f32,
    revolve_segments: usize,
    revolve_axis_y: bool,
    // Fasteners
    fastener_params: FastenerParams,
    // Pipe Elbow
    elbow_params: PipeElbowParams,
    // Section DXF
    dxf_axis: AxisChoice,
    dxf_offset: f32,
    // Draft Extrude & Sweep
    draft_depth: f32,
    draft_angle_deg: f32,
    sweep_curve_id: Option<NodeId>,
    // Spur Gear
    gear_params: SpurGearParams,
    // Heatsink
    heatsink_params: HeatsinkParams,
    // Sheet Metal Bend
    sheet_bend_params: SheetMetalBendParams,
    // v1.5.0 CAD Features
    key_params: AlignmentKeyParams,
    knob_params: KnurledKnobParams,
    flange_params: BoltedFlangeParams,
    milling_params: MillingCutParams,
    // v1.6.0 CAD Features
    pulley_params: PulleyParams,
    bearing_params: BearingParams,
    oring_params: ORingParams,
    snap_params: SnapFitParams,
    // BOM
    bom_material: MaterialDensity,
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
            fit_class: IsoFitClass::H7g6,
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
            bom_material: MaterialDensity::StructuralSteel,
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

fn spawn_cad_mesh(state: &mut AppState, name: impl Into<String>, mesh: Mesh, msg: &str) {
    let name_s = name.into();
    let id = state
        .scene
        .add_node(SceneNode::new_mesh(&name_s, Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message(msg);
}

fn selected_mesh_clone(state: &AppState) -> Option<(NodeId, String, Mesh)> {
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
                    CadToolTab::Boolean => draw_boolean_tab(ui, state, &mut tool),
                    CadToolTab::ChamferFillet => draw_chamfer_fillet_tab(ui, state, &mut tool),
                    CadToolTab::SplitBody => draw_split_body_tab(ui, state, &mut tool),
                    CadToolTab::DraftExtrude => draw_draft_extrude_tab(ui, state, &mut tool),
                    CadToolTab::Revolve => draw_revolve_tab(ui, state, &mut tool),
                    CadToolTab::SweepSketch => draw_sweep_sketch_tab(ui, state, &mut tool),
                    CadToolTab::Pattern => draw_pattern_tab(ui, state, &mut tool),
                    CadToolTab::Mirror => draw_mirror_tab(ui, state, &mut tool),
                    CadToolTab::Shell => draw_shell_tab(ui, state, &mut tool),
                    CadToolTab::HoleWizard => draw_hole_tab(ui, state, &mut tool),
                    CadToolTab::Fasteners => draw_fasteners_tab(ui, state, &mut tool),
                    CadToolTab::SpurGear => draw_spur_gear_tab(ui, state, &mut tool),
                    CadToolTab::Pulley => draw_pulley_tab(ui, state, &mut tool),
                    CadToolTab::Bearing => draw_bearing_tab(ui, state, &mut tool),
                    CadToolTab::ORing => draw_oring_tab(ui, state, &mut tool),
                    CadToolTab::SnapFit => draw_snap_fit_tab(ui, state, &mut tool),
                    CadToolTab::RibBoss => draw_rib_boss_tab(ui, state, &mut tool),
                    CadToolTab::HelixThread => draw_helix_tab(ui, state, &mut tool),
                    CadToolTab::Weldment => draw_weldment_tab(ui, state, &mut tool),
                    CadToolTab::PipeElbow => draw_pipe_elbow_tab(ui, state, &mut tool),
                    CadToolTab::BoltedFlange => draw_bolted_flange_tab(ui, state, &mut tool),
                    CadToolTab::KnurledKnob => draw_knurled_knob_tab(ui, state, &mut tool),
                    CadToolTab::SplitKeys => draw_split_keys_tab(ui, state, &mut tool),
                    CadToolTab::Heatsink => draw_heatsink_tab(ui, state, &mut tool),
                    CadToolTab::SheetBend => draw_sheet_bend_tab(ui, &mut tool),
                    CadToolTab::IsoFits => draw_iso_fits_tab(ui, &mut tool),
                    CadToolTab::TapDrill => draw_tap_drill_tab(ui),
                    CadToolTab::FeedsSpeeds => draw_feeds_speeds_tab(ui, &mut tool),
                    CadToolTab::MassInertia => draw_mass_inertia_tab(ui, state, &mut tool),
                    CadToolTab::SectionDxf => draw_section_dxf_tab(ui, state, &mut tool),
                    CadToolTab::Bom => draw_bom_tab(ui, state, &mut tool),
                }
            });
        });

    if !keep_open {
        CAD_TOOLS.with(|cell| cell.borrow_mut().open = false);
    }
}

fn draw_boolean_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let mesh_nodes: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter(|&(_, n)| matches!(n.data, NodeData::Mesh { .. }))
        .map(|(id, n)| (id, n.name.clone()))
        .collect();

    if tool.boolean_target.is_none() {
        tool.boolean_target = state.selected_node.or_else(|| mesh_nodes.first().map(|x| x.0));
    }
    if tool.boolean_tool.is_none() {
        tool.boolean_tool = mesh_nodes
            .iter()
            .find(|(id, _)| Some(*id) != tool.boolean_target)
            .map(|x| x.0);
    }

    ui.label("Solid CSG Boolean Operation:");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Union, "Union");
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Difference, "Subtract");
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Intersection, "Intersect");
    });

    let target_name = tool
        .boolean_target
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("<Select Target>");
    egui::ComboBox::from_label("Target Solid (A)")
        .selected_text(target_name)
        .show_ui(ui, |ui| {
            for (id, name) in &mesh_nodes {
                ui.selectable_value(&mut tool.boolean_target, Some(*id), name);
            }
        });

    let tool_name = tool
        .boolean_tool
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("<Select Tool>");
    egui::ComboBox::from_label("Tool Solid (B)")
        .selected_text(tool_name)
        .show_ui(ui, |ui| {
            for (id, name) in &mesh_nodes {
                ui.selectable_value(&mut tool.boolean_tool, Some(*id), name);
            }
        });

    if ui.button("Execute CSG Boolean").clicked() {
        if let (Some(tid), Some(bid)) = (tool.boolean_target, tool.boolean_tool) {
            if tid == bid {
                state.set_status_message("Target and Tool solids must be different bodies");
                return;
            }
            let mesh_a = state.scene.nodes.get(tid).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some((n.name.clone(), base_mesh.clone())),
                _ => None,
            });
            let mesh_b = state.scene.nodes.get(bid).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.clone()),
                _ => None,
            });
            if let (Some((name_a, a)), Some(b)) = (mesh_a, mesh_b) {
                match a.boolean(&b, tool.boolean_op) {
                    Ok(res) => {
                        spawn_cad_mesh(
                            state,
                            format!("{}_Bool", name_a),
                            res,
                            "Applied CAD CSG Boolean operation",
                        );
                    }
                    Err(err) => {
                        state.set_status_message(format!("Boolean failed: {:?}", err));
                    }
                }
            }
        }
    }
}

fn draw_pattern_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut tool.pattern_mode, PatternMode::Linear, "Linear Array");
        ui.selectable_value(&mut tool.pattern_mode, PatternMode::Circular, "Circular / Polar");
    });
    ui.separator();

    match tool.pattern_mode {
        PatternMode::Linear => {
            ui.add(egui::Slider::new(&mut tool.lin_count_x, 1..=16).text("X Count"));
            ui.add(egui::Slider::new(&mut tool.lin_spacing_x, 0.1..=10.0).text("X Spacing"));
            ui.add(egui::Slider::new(&mut tool.lin_count_y, 1..=16).text("Z Count"));
            ui.add(egui::Slider::new(&mut tool.lin_spacing_y, 0.1..=10.0).text("Z Spacing"));
            if ui.button("Generate Linear Pattern").clicked() {
                if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                    let res = linear_pattern_mesh(
                        &mesh,
                        Vec3::X,
                        tool.lin_spacing_x,
                        tool.lin_count_x,
                        Vec3::Z,
                        tool.lin_spacing_y,
                        tool.lin_count_y,
                    );
                    spawn_cad_mesh(
                        state,
                        format!("{}_LinearPattern", name),
                        res,
                        "Generated Linear Pattern array",
                    );
                } else {
                    state.set_status_message("Select a solid mesh first");
                }
            }
        }
        PatternMode::Circular => {
            ui.add(egui::Slider::new(&mut tool.circ_count, 2..=36).text("Instances"));
            ui.add(egui::Slider::new(&mut tool.circ_angle_deg, 15.0..=360.0).text("Angle (deg)"));
            ui.horizontal(|ui| {
                ui.label("Axis:");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::X, "X");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::Y, "Y");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::Z, "Z");
            });
            ui.checkbox(&mut tool.circ_rotate_instances, "Rotate Instances Around Axis");
            if ui.button("Generate Circular Pattern").clicked() {
                if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                    let res = circular_pattern_mesh(
                        &mesh,
                        Vec3::ZERO,
                        tool.circ_axis.vec(),
                        tool.circ_count,
                        tool.circ_angle_deg,
                        tool.circ_rotate_instances,
                    );
                    spawn_cad_mesh(
                        state,
                        format!("{}_CircularPattern", name),
                        res,
                        "Generated Circular Pattern array",
                    );
                } else {
                    state.set_status_message("Select a solid mesh first");
                }
            }
        }
    }
}

fn draw_mirror_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Mirror Plane:");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::X, "YZ (X)");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::Y, "XZ (Y)");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::Z, "XY (Z)");
    });
    ui.add(egui::Slider::new(&mut tool.mirror_offset, -10.0..=10.0).text("Plane Offset"));
    ui.checkbox(&mut tool.mirror_keep_original, "Keep Original Body");

    if ui.button("Mirror Selected Solid").clicked() {
        if let Some((id, name, mesh)) = selected_mesh_clone(state) {
            let n = tool.mirror_axis.vec();
            let pt = n * tool.mirror_offset;
            let mirrored = mirror_mesh_plane(&mesh, pt, n);
            if tool.mirror_keep_original {
                spawn_cad_mesh(
                    state,
                    format!("{}_Mirrored", name),
                    mirrored,
                    "Mirrored solid body across plane",
                );
            } else if let Some(node) = state.scene.nodes.get_mut(id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = mirrored;
                    *cached_render_mesh = None;
                    state.sync_gpu_meshes();
                    state.set_status_message("Mirrored solid body in-place");
                }
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

fn draw_shell_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.shell_thickness, 0.005..=1.0).text("Wall Thickness"));
    ui.horizontal(|ui| {
        ui.label("Direction:");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Inward, "Inward");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Outward, "Outward");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Centered, "Centered");
    });
    ui.checkbox(&mut tool.shell_miter, "Miter Corners");

    if ui.button("Shell / Hollow Selected Solid").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            let settings = ShellSettings {
                thickness: tool.shell_thickness,
                direction: tool.shell_direction,
                open_faces: Vec::new(),
                miter_corners: tool.shell_miter,
            };
            match mesh.shell_solid(&settings) {
                Ok(shelled) => {
                    spawn_cad_mesh(
                        state,
                        format!("{}_Shell", name),
                        shelled,
                        "Created shelled solid body",
                    );
                }
                Err(err) => {
                    state.set_status_message(format!("Shell failed: {:?}", err));
                }
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

fn draw_hole_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("ISO Fastener Size")
        .selected_text(tool.hole_preset.label())
        .show_ui(ui, |ui| {
            for p in [
                IsoMetricHolePreset::M3,
                IsoMetricHolePreset::M4,
                IsoMetricHolePreset::M5,
                IsoMetricHolePreset::M6,
                IsoMetricHolePreset::M8,
                IsoMetricHolePreset::M10,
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

    let params =
        HoleWizardParams::from_iso_preset(tool.hole_preset, tool.hole_type, tool.hole_unit_scale);
    ui.horizontal(|ui| {
        if ui.button("Spawn Hole Cutter").clicked() {
            let cutter = generate_hole_cutter(&params);
            spawn_cad_mesh(
                state,
                format!("HoleCutter_{:?}", tool.hole_preset),
                cutter,
                "Spawned ISO Hole Wizard cutter solid",
            );
        }
        if ui.button("Cut From Selected Solid").clicked() {
            if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                let cutter = generate_hole_cutter(&params);
                match mesh.boolean(&cutter, BooleanOp::Difference) {
                    Ok(res) => {
                        spawn_cad_mesh(
                            state,
                            format!("{}_Hole", name),
                            res,
                            "Cut ISO fastener hole from solid",
                        );
                    }
                    Err(err) => {
                        state.set_status_message(format!("Hole cut failed: {:?}", err));
                    }
                }
            } else {
                state.set_status_message("Select a target solid first");
            }
        }
    });
}

fn draw_helix_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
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
        spawn_cad_mesh(
            state,
            format!("Helix_{:?}", tool.helix_params.profile),
            solid,
            "Generated 3D helical coil / thread solid",
        );
    }
}

fn draw_weldment_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Structural Profile")
        .selected_text(format!("{:?}", tool.beam_params.profile))
        .show_ui(ui, |ui| {
            for p in [
                StructuralProfile::IBeam,
                StructuralProfile::CircularPipe,
                StructuralProfile::SquareTube,
                StructuralProfile::RectTube,
                StructuralProfile::LBeamAngle,
                StructuralProfile::CChannel,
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
        spawn_cad_mesh(
            state,
            format!("Beam_{:?}", tool.beam_params.profile),
            beam,
            "Generated structural weldment beam",
        );
    }
}

fn draw_bom_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Material")
        .selected_text(tool.bom_material.display_name())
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
                ui.selectable_value(&mut tool.bom_material, m, m.display_name());
            }
        });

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

    ui.label(format!("Unique Parts: {}  |  Total Mass: {:.1} g",
        entries.len(),
        entries.iter().map(|e| e.total_mass_g).sum::<f32>()
    ));

    egui::ScrollArea::vertical()
        .max_height(220.0)
        .show(ui, |ui| {
            egui::Grid::new("cad_bom_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Part");
                    ui.strong("Qty");
                    ui.strong("L×W×H (mm)");
                    ui.strong("Mass (g)");
                    ui.end_row();
                    for e in &entries {
                        ui.label(&e.part_name);
                        ui.label(format!("{}", e.quantity));
                        ui.label(format!(
                            "{:.0}×{:.0}×{:.0}",
                            e.bbox_mm[0], e.bbox_mm[1], e.bbox_mm[2]
                        ));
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

fn draw_chamfer_fillet_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Auto-detect sharp CAD edges and apply mitered Chamfer or Fillet:");
    ui.add(egui::Slider::new(&mut tool.bevel_width, 0.005..=0.5).text("Width / Radius"));
    ui.add(egui::Slider::new(&mut tool.bevel_segments, 1..=8).text("Segments (1=Chamfer)"));
    ui.add(egui::Slider::new(&mut tool.bevel_min_angle, 10.0..=120.0).text("Min Edge Angle°"));

    if ui.button("Apply Chamfer / Fillet to Selected").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            match chamfer_or_fillet_sharp_edges(
                &mesh,
                tool.bevel_min_angle,
                tool.bevel_width,
                tool.bevel_segments,
            ) {
                Ok(out) => {
                    let kind = if tool.bevel_segments <= 1 {
                        "Chamfer"
                    } else {
                        "Fillet"
                    };
                    spawn_cad_mesh(
                        state,
                        format!("{}_{}", name, kind),
                        out,
                        &format!("Applied CAD {} to sharp edges", kind),
                    );
                }
                Err(err) => state.set_status_message(format!("Chamfer/Fillet failed: {:?}", err)),
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

fn draw_split_body_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Cut Plane:");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::X, "YZ (X)");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::Y, "XZ (Y)");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::Z, "XY (Z)");
    });
    ui.add(egui::Slider::new(&mut tool.split_offset, -10.0..=10.0).text("Plane Offset"));
    ui.checkbox(&mut tool.split_fill_cap, "Cap Cut Faces (Watertight)");

    if ui.button("Split Selected Body into Two Halves").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            let n = tool.split_axis.vec();
            let origin = n * tool.split_offset;
            let (pos_half, neg_half) = mesh.split_into_halves(origin, n, tool.split_fill_cap);
            if !pos_half.faces.is_empty() {
                spawn_cad_mesh(
                    state,
                    format!("{}_HalfA", name),
                    pos_half,
                    "Split body into Half A & Half B",
                );
            }
            if !neg_half.faces.is_empty() {
                spawn_cad_mesh(
                    state,
                    format!("{}_HalfB", name),
                    neg_half,
                    "Split body into Half A & Half B",
                );
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

fn draw_rib_boss_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.strong("Structural Gusset / Rib");
    ui.add(egui::Slider::new(&mut tool.rib_params.length, 0.05..=3.0).text("Length"));
    ui.add(egui::Slider::new(&mut tool.rib_params.height, 0.05..=3.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.rib_params.thickness, 0.01..=0.5).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.rib_params.tip_flat, 0.0..=0.3).text("Tip Flat"));
    if ui.button("Spawn Gusset Rib").clicked() {
        let rib = generate_gusset_rib(&tool.rib_params);
        spawn_cad_mesh(state, "Gusset_Rib", rib, "Spawned structural gusset rib");
    }

    ui.separator();
    ui.strong("Screw Mounting Boss");
    ui.add(egui::Slider::new(&mut tool.boss_params.outer_radius, 0.05..=1.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.boss_params.inner_radius, 0.01..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.boss_params.height, 0.05..=2.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.boss_params.num_ribs, 0..=8).text("Radial Ribs"));
    if ui.button("Spawn Mounting Boss").clicked() {
        let boss = generate_mounting_boss(&tool.boss_params);
        spawn_cad_mesh(state, "Mounting_Boss", boss, "Spawned mounting boss");
    }
}

fn draw_iso_fits_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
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

fn draw_revolve_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Revolve Selected 2D Sketch into a 3D Solid:");
    ui.add(egui::Slider::new(&mut tool.revolve_angle_deg, 15.0..=360.0).text("Angle (deg)"));
    ui.add(egui::Slider::new(&mut tool.revolve_segments, 8..=64).text("Segments"));
    ui.horizontal(|ui| {
        ui.label("Sketch Axis:");
        ui.selectable_value(&mut tool.revolve_axis_y, true, "Y Axis");
        ui.selectable_value(&mut tool.revolve_axis_y, false, "X Axis");
    });

    if ui.button("Revolve Selected Sketch").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            let axis_dir = if tool.revolve_axis_y {
                Vec2::Y
            } else {
                Vec2::X
            };
            match revolve_sketch(
                &sk,
                Vec2::ZERO,
                axis_dir,
                tool.revolve_angle_deg.to_radians(),
                tool.revolve_segments,
            ) {
                Ok(mesh) => spawn_cad_mesh(
                    state,
                    format!("{}_Revolve", name),
                    mesh,
                    "Revolved 2D Sketch into 3D solid",
                ),
                Err(err) => state.set_status_message(format!("Revolve failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

fn draw_fasteners_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Hardware Type")
        .selected_text(tool.fastener_params.kind.label())
        .show_ui(ui, |ui| {
            for k in [
                FastenerKind::HexBolt,
                FastenerKind::SocketCapScrew,
                FastenerKind::HexNut,
                FastenerKind::FlatWasher,
            ] {
                ui.selectable_value(&mut tool.fastener_params.kind, k, k.label());
            }
        });
    egui::ComboBox::from_label("ISO Size")
        .selected_text(tool.fastener_params.size.label())
        .show_ui(ui, |ui| {
            for p in [
                IsoMetricHolePreset::M3,
                IsoMetricHolePreset::M4,
                IsoMetricHolePreset::M5,
                IsoMetricHolePreset::M6,
                IsoMetricHolePreset::M8,
                IsoMetricHolePreset::M10,
                IsoMetricHolePreset::M12,
            ] {
                ui.selectable_value(&mut tool.fastener_params.size, p, p.label());
            }
        });
    ui.add(
        egui::Slider::new(&mut tool.fastener_params.shank_length_mm, 5.0..=120.0)
            .text("Length (mm)"),
    );
    ui.add(
        egui::Slider::new(&mut tool.fastener_params.scale_factor, 1.0..=200.0)
            .text("Display Scale"),
    );

    if ui.button("Spawn ISO Fastener").clicked() {
        let hw = generate_fastener_solid(&tool.fastener_params);
        spawn_cad_mesh(
            state,
            format!("{:?}_{:?}", tool.fastener_params.size, tool.fastener_params.kind),
            hw,
            "Spawned ISO metric fastener",
        );
    }
}

fn draw_pipe_elbow_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.elbow_params.outer_radius, 0.04..=1.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.wall_thickness, 0.005..=0.2).text("Wall"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.bend_radius, 0.1..=3.0).text("Bend R"));
    ui.add(egui::Slider::new(&mut tool.elbow_params.bend_angle_deg, 15.0..=180.0).text("Bend°"));

    if ui.button("Generate Pipe Elbow").clicked() {
        let elbow = generate_pipe_elbow(&tool.elbow_params);
        spawn_cad_mesh(state, "Pipe_Elbow", elbow, "Generated hollow pipe elbow");
    }
}

fn draw_section_dxf_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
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
                    Ok(()) => {
                        state.set_status_message(format!("Exported DXF to: {}", path.display()))
                    }
                    Err(err) => state.set_status_message(format!("DXF export failed: {}", err)),
                }
            }
        }
    } else {
        ui.label("Select a solid mesh to extract a 2D DXF cross-section.");
    }
}

fn draw_draft_extrude_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Extrude Selected 2D Sketch with Casting/Mold Draft Angle:");
    ui.add(egui::Slider::new(&mut tool.draft_depth, 0.05..=5.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.draft_angle_deg, -35.0..=35.0).text("Draft Angle°"));
    if ui.button("Extrude With Draft").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            match extrude_sketch_with_draft(&sk, tool.draft_depth, tool.draft_angle_deg) {
                Ok(mesh) => spawn_cad_mesh(
                    state,
                    format!("{}_DraftExtrude", name),
                    mesh,
                    "Extruded 2D Sketch with draft angle",
                ),
                Err(err) => state.set_status_message(format!("Draft extrude failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

fn draw_sweep_sketch_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Sweep Selected 2D Sketch Along 3D Curve (or Default S-Bend):");
    let curves: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter(|&(_, n)| matches!(n.data, NodeData::Curve { .. }))
        .map(|(id, n)| (id, n.name.clone()))
        .collect();
    let curve_label = tool
        .sweep_curve_id
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("Default S-Bend Path");
    egui::ComboBox::from_label("Sweep Path")
        .selected_text(curve_label)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut tool.sweep_curve_id, None, "Default S-Bend Path");
            for (id, name) in &curves {
                ui.selectable_value(&mut tool.sweep_curve_id, Some(*id), name);
            }
        });

    if ui.button("Sweep Selected Sketch").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            let path: Vec<Vec3> = tool
                .sweep_curve_id
                .and_then(|cid| state.scene.nodes.get(cid))
                .and_then(|n| match &n.data {
                    NodeData::Curve { spline, .. } => Some(spline.sample(16)),
                    _ => None,
                })
                .unwrap_or_else(|| {
                    vec![
                        Vec3::new(0.0, 0.0, 0.0),
                        Vec3::new(0.0, 1.0, 0.3),
                        Vec3::new(0.0, 2.0, -0.3),
                        Vec3::new(0.0, 3.0, 0.0),
                    ]
                });
            match sweep_sketch_along_points(&sk, &path) {
                Ok(mesh) => spawn_cad_mesh(
                    state,
                    format!("{}_Sweep", name),
                    mesh,
                    "Swept 2D Sketch along 3D path",
                ),
                Err(err) => state.set_status_message(format!("Sweep failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

fn draw_spur_gear_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.gear_params.num_teeth, 8..=64).text("Teeth (Z)"));
    ui.add(egui::Slider::new(&mut tool.gear_params.module_size, 0.01..=0.25).text("Module (m)"));
    ui.add(egui::Slider::new(&mut tool.gear_params.thickness, 0.02..=1.0).text("Face Width"));
    ui.add(egui::Slider::new(&mut tool.gear_params.bore_radius, 0.01..=1.0).text("Bore Radius"));
    if ui.button("Spawn Spur Gear").clicked() {
        let gear = generate_spur_gear_solid(&tool.gear_params);
        spawn_cad_mesh(
            state,
            format!("SpurGear_Z{}", tool.gear_params.num_teeth),
            gear,
            "Spawned parametric spur gear",
        );
    }
}

fn draw_heatsink_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.heatsink_params.base_width, 0.3..=4.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.base_depth, 0.3..=4.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_count, 3..=24).text("Fins"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_height, 0.1..=2.0).text("Fin Height"));
    ui.add(egui::Slider::new(&mut tool.heatsink_params.fin_thickness, 0.01..=0.2).text("Fin Thick"));
    if ui.button("Spawn Finned Heatsink").clicked() {
        let hs = generate_heatsink_solid(&tool.heatsink_params);
        spawn_cad_mesh(state, "Finned_Heatsink", hs, "Spawned finned heatsink");
    }
}

fn draw_sheet_bend_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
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

fn draw_bolted_flange_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.flange_params.outer_radius, 0.2..=3.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bore_radius, 0.05..=2.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.thickness, 0.04..=0.8).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_circle_radius, 0.1..=2.8).text("Bolt Circle R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_hole_radius, 0.02..=0.4).text("Bolt Hole R"));
    ui.add(egui::Slider::new(&mut tool.flange_params.bolt_count, 3..=16).text("Bolt Count"));
    if ui.button("Spawn Bolted Flange").clicked() {
        let flange = generate_bolted_flange_solid(&tool.flange_params);
        spawn_cad_mesh(state, "Bolted_Flange", flange, "Spawned bolted pipe flange");
    }
}

fn draw_knurled_knob_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.knob_params.outer_radius, 0.1..=2.0).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.knob_params.height, 0.08..=2.0).text("Height"));
    ui.add(egui::Slider::new(&mut tool.knob_params.knurl_count, 8..=48).text("Knurls"));
    ui.add(egui::Slider::new(&mut tool.knob_params.knurl_depth, 0.005..=0.15).text("Knurl Depth"));
    ui.add(egui::Slider::new(&mut tool.knob_params.bore_radius, 0.02..=1.0).text("Bore R"));
    if ui.button("Spawn Knurled Knob").clicked() {
        let knob = generate_knurled_knob_solid(&tool.knob_params);
        spawn_cad_mesh(state, "Knurled_Knob", knob, "Spawned knurled control knob");
    }
}

fn draw_split_keys_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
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
        let key = generate_alignment_key_solid(&tool.key_params);
        spawn_cad_mesh(state, "Split_Alignment_Key", key, "Spawned 3D-print alignment key");
    }
}

fn draw_tap_drill_tab(ui: &mut egui::Ui) {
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

fn draw_feeds_speeds_tab(ui: &mut egui::Ui, tool: &mut CadToolsState) {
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

fn draw_pulley_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.pulley_params.pitch_radius, 0.1..=2.0).text("Pitch R"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.bore_radius, 0.02..=1.0).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.belt_width, 0.05..=1.0).text("Belt Width"));
    ui.add(egui::Slider::new(&mut tool.pulley_params.tooth_count, 8..=64).text("Teeth"));
    if ui.button("Spawn Timing Pulley").clicked() {
        let pulley = generate_pulley_solid(&tool.pulley_params);
        spawn_cad_mesh(state, "Timing_Pulley", pulley, "Spawned flanged timing pulley");
    }
}

fn draw_bearing_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.bearing_params.outer_radius, 0.15..=2.5).text("Outer R"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.bore_radius, 0.04..=1.5).text("Bore R"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.width, 0.05..=1.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.bearing_params.ball_count, 4..=20).text("Balls"));
    if ui.button("Spawn Ball Bearing").clicked() {
        let brg = generate_bearing_solid(&tool.bearing_params);
        spawn_cad_mesh(state, "Ball_Bearing", brg, "Spawned deep-groove ball bearing");
    }
}

fn draw_oring_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.oring_params.major_radius, 0.05..=2.5).text("Major R"));
    ui.add(egui::Slider::new(&mut tool.oring_params.cord_radius, 0.01..=0.4).text("Cord R"));
    if ui.button("Spawn O-Ring Seal").clicked() {
        let oring = generate_oring_solid(&tool.oring_params);
        spawn_cad_mesh(state, "ORing_Seal", oring, "Spawned toroidal O-ring seal");
    }
}

fn draw_snap_fit_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_length, 0.1..=2.5).text("Arm Length"));
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_thickness, 0.02..=0.4).text("Thickness"));
    ui.add(egui::Slider::new(&mut tool.snap_params.arm_width, 0.05..=1.0).text("Width"));
    ui.add(egui::Slider::new(&mut tool.snap_params.hook_overhang, 0.02..=0.4).text("Hook Overhang"));
    if ui.button("Spawn Snap-Fit Hook").clicked() {
        let clip = generate_snap_fit_hook(&tool.snap_params);
        spawn_cad_mesh(state, "SnapFit_Clip", clip, "Spawned cantilever snap-fit hook");
    }
}

fn draw_mass_inertia_tab(ui: &mut egui::Ui, state: &AppState, tool: &mut CadToolsState) {
    egui::ComboBox::from_label("Material")
        .selected_text(tool.bom_material.display_name())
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
                ui.selectable_value(&mut tool.bom_material, m, m.display_name());
            }
        });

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
            p.center_of_mass.x * 1000.0,
            p.center_of_mass.y * 1000.0,
            p.center_of_mass.z * 1000.0
        ));
        ui.label(format!(
            "Principal Inertia: ({:.3}, {:.3}, {:.3}) kg·m²",
            p.principal_moments.x, p.principal_moments.y, p.principal_moments.z
        ));
    } else {
        ui.label("Select a solid mesh to inspect Mass & Inertia properties.");
    }
}
