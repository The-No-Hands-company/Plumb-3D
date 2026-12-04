//! Plumb CAD Solid Features, Patterns, Mirror, Shell, Hole Wizard, Threads, Weldments & BOM UI.

use std::cell::RefCell;

use app::state::AppState;
use core_math::{vec3, Transform, Vec3};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::config::MaterialDensity;
use geo_kernel::cad_features::{
    circular_pattern_mesh, format_bom_csv, generate_bom_entries, generate_helix_solid,
    generate_hole_cutter, generate_structural_beam, linear_pattern_mesh, mirror_mesh_plane,
    HelixParams, HelixProfile, HoleType, HoleWizardParams, IsoMetricHolePreset,
    StructuralBeamParams, StructuralProfile,
};
use geo_kernel::operators::shell::{ShellDirection, ShellSettings};
use geo_kernel::Mesh;
use graph_engine::{NodeData, NodeId, SceneNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CadToolTab {
    Boolean,
    Pattern,
    Mirror,
    Shell,
    HoleWizard,
    HelixThread,
    Weldment,
    Bom,
}

impl CadToolTab {
    const ALL: [Self; 8] = [
        Self::Boolean,
        Self::Pattern,
        Self::Mirror,
        Self::Shell,
        Self::HoleWizard,
        Self::HelixThread,
        Self::Weldment,
        Self::Bom,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::Boolean => "Boolean",
            Self::Pattern => "Pattern",
            Self::Mirror => "Mirror",
            Self::Shell => "Shell",
            Self::HoleWizard => "Hole Wizard",
            Self::HelixThread => "Helix/Thread",
            Self::Weldment => "Weldment",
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
                    CadToolTab::Pattern => draw_pattern_tab(ui, state, &mut tool),
                    CadToolTab::Mirror => draw_mirror_tab(ui, state, &mut tool),
                    CadToolTab::Shell => draw_shell_tab(ui, state, &mut tool),
                    CadToolTab::HoleWizard => draw_hole_tab(ui, state, &mut tool),
                    CadToolTab::HelixThread => draw_helix_tab(ui, state, &mut tool),
                    CadToolTab::Weldment => draw_weldment_tab(ui, state, &mut tool),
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
    let _ = vec3(0.0, 0.0, 0.0);
}
