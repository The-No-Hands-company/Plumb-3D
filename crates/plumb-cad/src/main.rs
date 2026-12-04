//! Plumb CAD — Standalone Parametric CAD, Assemblies, Drafting, FEA, CAM & Mold App.

mod cad_tools;

use cad_tools::{draw_cad_tools_window, is_cad_tools_open, open_cad_tool_tab, toggle_cad_tools_open, CadToolTab};
use std::path::PathBuf;

use app::state::{AppState, SketchFeatureOp, SketchSolidLink};
use app::types::{AppProfile, InspectorTab, InteractionMode, SnapTarget};
use app::ui::actions::{execute_ui_actions, handoff_to_app, UiActions};
use app::ui::workspace_storage::load_default_startup_layout;
use app::ui::workspaces::{apply_workspace, WorkspaceTemplate};
use app::{parse_open_arg, App, StudioAppDelegate};
use core_math::{vec2, vec3, Transform};
use geo_kernel::{extrude_sketch, loft_sketches, Primitives, Sketch, UnitType, Workplane};
use graph_engine::SceneNode;
use winit::event_loop::{ControlFlow, EventLoop};

struct CadAppDelegate;

impl StudioAppDelegate for CadAppDelegate {
    fn window_title(&self) -> &str {
        "Plumb CAD v1.12.0 — Parametric CAD, Assemblies, Drafting & Simulation"
    }

    fn profile(&self) -> AppProfile {
        AppProfile::Cad
    }

    fn draw_ui(&self) -> fn(&mut AppState) {
        draw_cad_frame
    }

    fn init_state(&self, state: &mut AppState, _open_path: Option<&PathBuf>) {
        apply_workspace(state, WorkspaceTemplate::CadPrecision);
        state.interaction_mode = InteractionMode::Object;
        state.inspector_tab = InspectorTab::DesignTable;
        state.show_pro_inspector_tabs = true;
        state.scene_unit = UnitType::Mm;
        state.grid_snap_size = 0.005;
        state.show_viewport_hud = true;
        state.show_left_toolbar = true;
        state.welcome_hub.show_dialog = false;
        load_default_startup_layout(state);
    }
}

fn spawn_cad_starter(state: &mut AppState, kind: u8) {
    match kind {
        0 => {
            let mut sk = Sketch::new("Bracket_Sketch", Workplane::xy());
            sk.add_rectangle(vec2(-1.2, -0.6), vec2(1.2, 0.6));
            if let Ok(mesh) = extrude_sketch(&sk, 0.4) {
                let sk_id = state.scene.add_node(SceneNode::new_sketch(
                    "Bracket_Sketch",
                    Transform::IDENTITY,
                    sk,
                ));
                let solid_id = state.scene.add_node(SceneNode::new_mesh(
                    "Flanged_Bracket",
                    Transform::IDENTITY,
                    mesh,
                ));
                state.sketch_solid_links.insert(
                    solid_id,
                    SketchSolidLink {
                        sketch_id: sk_id,
                        depth: 0.4,
                        op: SketchFeatureOp::Extrude,
                    },
                );
                state.selected_node = Some(solid_id);
                state.sync_gpu_meshes();
                state.set_status_message("Spawned Associative Flanged Bracket starter");
            }
        }
        1 => {
            let shank = Primitives::create_cylinder(0.25, 1.4, 16);
            let head = Primitives::create_cylinder(0.48, 0.35, 6);
            let mut t_head = Transform::IDENTITY;
            t_head.translation = vec3(0.0, 0.85, 0.0);
            let s_id = state.scene.add_node(SceneNode::new_mesh(
                "HexBolt_Shank",
                Transform::IDENTITY,
                shank,
            ));
            let _h_id = state
                .scene
                .add_node(SceneNode::new_mesh("HexBolt_Head", t_head, head));
            state.selected_node = Some(s_id);
            state.sync_gpu_meshes();
            state.set_status_message("Spawned Hex Bolt & Head Assembly");
        }
        _ => {
            let mut sa = Sketch::new("Duct_Base", Workplane::xy());
            sa.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
            let mut sb = Sketch::new(
                "Duct_Top",
                Workplane::from_point_and_normal(vec3(0.0, 0.0, 2.2), vec3(0.0, 0.0, 1.0)),
            );
            sb.add_rectangle(vec2(-0.55, -0.55), vec2(0.55, 0.55));
            if let Ok(mesh) = loft_sketches(&sa, &sb) {
                let sa_id = state
                    .scene
                    .add_node(SceneNode::new_sketch("Duct_Base", Transform::IDENTITY, sa));
                let sb_id = state
                    .scene
                    .add_node(SceneNode::new_sketch("Duct_Top", Transform::IDENTITY, sb));
                let solid_id = state.scene.add_node(SceneNode::new_mesh(
                    "Lofted_Transition_Duct",
                    Transform::IDENTITY,
                    mesh,
                ));
                state.sketch_solid_links.insert(
                    solid_id,
                    SketchSolidLink {
                        sketch_id: sa_id,
                        depth: 1.0,
                        op: SketchFeatureOp::Loft {
                            other_sketch_id: sb_id,
                        },
                    },
                );
                state.selected_node = Some(solid_id);
                state.sync_gpu_meshes();
                state.set_status_message("Spawned Associative Lofted Transition Duct");
            }
        }
    }
}

fn draw_cad_top_bar(state: &mut AppState, actions: &mut UiActions) {
    let ctx = state.egui_ctx.clone();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);

    egui::TopBottomPanel::top("top_app_menu_bar").show(&ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .selectable_label(state.welcome_hub.show_dialog, "Welcome")
                    .on_hover_text("Open Welcome & Project Templates Hub (F2)")
                    .clicked()
                {
                    state.welcome_hub.show_dialog = !state.welcome_hub.show_dialog;
                }
                if ui
                    .selectable_label(state.show_help_dialog, "Help (F1)")
                    .on_hover_text("Open User Manual & Shortcuts (F1)")
                    .clicked()
                {
                    state.show_help_dialog = !state.show_help_dialog;
                }
                if ui
                    .button("Render (F12)")
                    .on_hover_text("Open Production Path Tracer")
                    .clicked()
                {
                    state.production_render.show_dialog = true;
                    app::ui::render_dialog::start_production_render(state);
                }
                ui.menu_button("Theme", |ui| {
                    for preset in app::ui::theme::ThemePreset::ALL {
                        if ui
                            .selectable_label(state.current_theme == preset, preset.name())
                            .clicked()
                        {
                            state.set_theme(preset);
                            ui.close_menu();
                        }
                    }
                });

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.menu_button("File", |ui| {
                    if ui.button("Open Project... (Ctrl+O)").clicked() {
                        actions.trigger_open_plmb = true;
                        ui.close_menu();
                    }
                    if ui.button("Save Project (Ctrl+S)").clicked() {
                        actions.export_plmb = true;
                        ui.close_menu();
                    }
                    if ui.button("Save Project As...").clicked() {
                        actions.export_plmb_as = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Import CAD / Mesh... (STEP, IGES, STL, OBJ)").clicked() {
                        actions.trigger_import_dialog = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export CAD STEP Solid (.step)").clicked() {
                        actions.export_step = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body STEP Assembly (.step)").clicked() {
                        actions.export_step_assembly = true;
                        ui.close_menu();
                    }
                    if ui.button("Export CAD IGES Solid (.igs)").clicked() {
                        actions.export_iges = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body IGES Assembly (.igs)").clicked() {
                        actions.export_iges_assembly = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Multi-Body 3MF (.3mf)").clicked() {
                        actions.export_3mf = true;
                        ui.close_menu();
                    }
                    if ui.button("Export Binary STL (.stl)").clicked() {
                        actions.export_stl = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Send to Plumb Modeler...").clicked() {
                        handoff_to_app(state, "plumb-modeler");
                        ui.close_menu();
                    }
                    if ui.button("Send to Plumb Sculptor...").clicked() {
                        handoff_to_app(state, "plumb-sculptor");
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo (Ctrl+Z)").clicked() {
                        actions.trigger_undo = true;
                        ui.close_menu();
                    }
                    if ui.button("Redo (Ctrl+Y)").clicked() {
                        actions.trigger_redo = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Duplicate Selected (Shift+D)").clicked() {
                        actions.trigger_duplicate_node = true;
                        ui.close_menu();
                    }
                    if ui.button("Delete Selected (Del)").clicked() {
                        actions.delete_selected = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...").clicked() {
                        state.preferences.show_dialog = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Add", |ui| {
                    if ui.button("2D Parametric Sketch").clicked() {
                        let mut sk = Sketch::new("CAD_Sketch", Workplane::xy());
                        sk.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
                        let id = state.scene.add_node(SceneNode::new_sketch(
                            "CAD_Sketch",
                            Transform::IDENTITY,
                            sk,
                        ));
                        state.selected_node = Some(id);
                        state.interaction_mode = InteractionMode::Sketch;
                        ui.close_menu();
                    }
                    if ui.button("3D Bezier Curve / Spline").clicked() {
                        actions.spawn_curve = Some(0);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Box / Block").clicked() {
                        actions.spawn_mesh = Some(("Cube", Primitives::create_cube(2.0)));
                        ui.close_menu();
                    }
                    if ui.button("Cylinder").clicked() {
                        actions.spawn_mesh = Some(("Cylinder", Primitives::create_cylinder(1.0, 2.5, 16)));
                        ui.close_menu();
                    }
                    if ui.button("Sphere").clicked() {
                        actions.spawn_mesh = Some(("Sphere", Primitives::create_uv_sphere(1.2, 16, 16)));
                        ui.close_menu();
                    }
                });

                ui.menu_button("Solid Features", |ui| {
                    if ui.button("CSG Boolean (Union / Subtract / Intersect)...").clicked() {
                        open_cad_tool_tab(CadToolTab::Boolean);
                        ui.close_menu();
                    }
                    if ui.button("Chamfer & Fillet Sharp Edges...").clicked() {
                        open_cad_tool_tab(CadToolTab::ChamferFillet);
                        ui.close_menu();
                    }
                    if ui.button("Split Body by Plane...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitBody);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Alignment Keys & Pins...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitKeys);
                        ui.close_menu();
                    }
                    if ui.button("Extrude 2D Sketch with Draft Angle...").clicked() {
                        open_cad_tool_tab(CadToolTab::DraftExtrude);
                        ui.close_menu();
                    }
                    if ui.button("Revolve 2D Sketch...").clicked() {
                        open_cad_tool_tab(CadToolTab::Revolve);
                        ui.close_menu();
                    }
                    if ui.button("Sweep 2D Sketch Along Path...").clicked() {
                        open_cad_tool_tab(CadToolTab::SweepSketch);
                        ui.close_menu();
                    }
                    if ui.button("Linear & Circular Pattern...").clicked() {
                        open_cad_tool_tab(CadToolTab::Pattern);
                        ui.close_menu();
                    }
                    if ui.button("Mirror Body Across Plane...").clicked() {
                        open_cad_tool_tab(CadToolTab::Mirror);
                        ui.close_menu();
                    }
                    if ui.button("Shell / Hollow Solid...").clicked() {
                        open_cad_tool_tab(CadToolTab::Shell);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Hole Wizard (ISO Counterbore / Countersink)...").clicked() {
                        open_cad_tool_tab(CadToolTab::HoleWizard);
                        ui.close_menu();
                    }
                    if ui.button("ISO Standard Fasteners (Bolt / Nut / Washer)...").clicked() {
                        open_cad_tool_tab(CadToolTab::Fasteners);
                        ui.close_menu();
                    }
                    if ui.button("Parametric Spur Gear...").clicked() {
                        open_cad_tool_tab(CadToolTab::SpurGear);
                        ui.close_menu();
                    }
                    if ui.button("Flanged Timing Pulley...").clicked() {
                        open_cad_tool_tab(CadToolTab::Pulley);
                        ui.close_menu();
                    }
                    if ui.button("ISO Deep-Groove Ball Bearing...").clicked() {
                        open_cad_tool_tab(CadToolTab::Bearing);
                        ui.close_menu();
                    }
                    if ui.button("Toroidal O-Ring / Gasket Seal...").clicked() {
                        open_cad_tool_tab(CadToolTab::ORing);
                        ui.close_menu();
                    }
                    if ui.button("Cantilever Snap-Fit Hook...").clicked() {
                        open_cad_tool_tab(CadToolTab::SnapFit);
                        ui.close_menu();
                    }
                    if ui.button("Finned Thermal Heatsink...").clicked() {
                        open_cad_tool_tab(CadToolTab::Heatsink);
                        ui.close_menu();
                    }
                    if ui.button("Project Enclosure Box...").clicked() {
                        open_cad_tool_tab(CadToolTab::Enclosure);
                        ui.close_menu();
                    }
                    if ui.button("Lipped Enclosure Lid...").clicked() {
                        open_cad_tool_tab(CadToolTab::EnclosureLid);
                        ui.close_menu();
                    }
                    if ui.button("Stepped Keyed Drive Shaft...").clicked() {
                        open_cad_tool_tab(CadToolTab::KeyedShaft);
                        ui.close_menu();
                    }
                    if ui.button("Rigid Shaft Coupler...").clicked() {
                        open_cad_tool_tab(CadToolTab::ShaftCoupler);
                        ui.close_menu();
                    }
                    if ui.button("Mounting L-Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::LBracket);
                        ui.close_menu();
                    }
                    if ui.button("Aluminum T-Slot Extrusion Rail...").clicked() {
                        open_cad_tool_tab(CadToolTab::TSlotRail);
                        ui.close_menu();
                    }
                    if ui.button("NEMA Stepper Motor Mount...").clicked() {
                        open_cad_tool_tab(CadToolTab::NemaMount);
                        ui.close_menu();
                    }
                    if ui.button("Pipe / Conduit Saddle Clamp...").clicked() {
                        open_cad_tool_tab(CadToolTab::SaddleClamp);
                        ui.close_menu();
                    }
                    if ui.button("Hex Standoff Spacer...").clicked() {
                        open_cad_tool_tab(CadToolTab::HexSpacer);
                        ui.close_menu();
                    }
                    if ui.button("DIN-35 Top-Hat Rail...").clicked() {
                        open_cad_tool_tab(CadToolTab::DinRail);
                        ui.close_menu();
                    }
                    if ui.button("Flanged Sleeve Bushing...").clicked() {
                        open_cad_tool_tab(CadToolTab::FlangedBushing);
                        ui.close_menu();
                    }
                    if ui.button("Parabolic Reflector Dish...").clicked() {
                        open_cad_tool_tab(CadToolTab::ParabolicDish);
                        ui.close_menu();
                    }
                    if ui.button("Belleville Disc Spring...").clicked() {
                        open_cad_tool_tab(CadToolTab::BellevilleSpring);
                        ui.close_menu();
                    }
                    if ui.button("Rotary Cam Lobe...").clicked() {
                        open_cad_tool_tab(CadToolTab::CamLobe);
                        ui.close_menu();
                    }
                    if ui.button("Perforated Vent Grille Plate...").clicked() {
                        open_cad_tool_tab(CadToolTab::VentGrille);
                        ui.close_menu();
                    }
                    if ui.button("Shaft Collar (Set Screw)...").clicked() {
                        open_cad_tool_tab(CadToolTab::ShaftCollar);
                        ui.close_menu();
                    }
                    if ui.button("Geneva Indexing Wheel...").clicked() {
                        open_cad_tool_tab(CadToolTab::GenevaWheel);
                        ui.close_menu();
                    }
                    if ui.button("Tapered Funnel / Reducer...").clicked() {
                        open_cad_tool_tab(CadToolTab::TaperedFunnel);
                        ui.close_menu();
                    }
                    if ui.button("Structural Gusset Rib & Mounting Boss...").clicked() {
                        open_cad_tool_tab(CadToolTab::RibBoss);
                        ui.close_menu();
                    }
                    if ui.button("Helical Coil / ISO Screw Thread...").clicked() {
                        open_cad_tool_tab(CadToolTab::HelixThread);
                        ui.close_menu();
                    }
                    if ui.button("Structural Weldment & Pipe Beams...").clicked() {
                        open_cad_tool_tab(CadToolTab::Weldment);
                        ui.close_menu();
                    }
                    if ui.button("Curved Pipe Elbow / Bend...").clicked() {
                        open_cad_tool_tab(CadToolTab::PipeElbow);
                        ui.close_menu();
                    }
                    if ui.button("Bolted Pipe Flange...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltedFlange);
                        ui.close_menu();
                    }
                    if ui.button("Knurled Control Knob...").clicked() {
                        open_cad_tool_tab(CadToolTab::KnurledKnob);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Sheet Metal Bend & K-Factor Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::SheetBend);
                        ui.close_menu();
                    }
                    if ui.button("ISO 286 Limits & Fits Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::IsoFits);
                        ui.close_menu();
                    }
                    if ui.button("ISO Metric Tap-Drill Reference...").clicked() {
                        open_cad_tool_tab(CadToolTab::TapDrill);
                        ui.close_menu();
                    }
                    if ui.button("Bolt-Circle (PCD) Coordinate Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltCircle);
                        ui.close_menu();
                    }
                    if ui.button("ISO Bolt Torque & Preload Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltTorque);
                        ui.close_menu();
                    }
                    if ui.button("Cantilever Beam Deflection Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BeamDeflection);
                        ui.close_menu();
                    }
                    if ui.button("Open Belt Drive & Length Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BeltDrive);
                        ui.close_menu();
                    }
                    if ui.button("CNC Milling Feeds & Speeds Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::FeedsSpeeds);
                        ui.close_menu();
                    }
                    if ui.button("Mass, Volume & Inertia Properties...").clicked() {
                        open_cad_tool_tab(CadToolTab::MassInertia);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Overhang Analyzer...").clicked() {
                        open_cad_tool_tab(CadToolTab::OverhangCheck);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Filament & Cost Estimator...").clicked() {
                        open_cad_tool_tab(CadToolTab::PrintCost);
                        ui.close_menu();
                    }
                    if ui.button("2D Cross-Section DXF Export...").clicked() {
                        open_cad_tool_tab(CadToolTab::SectionDxf);
                        ui.close_menu();
                    }
                    if ui.button("Bill of Materials (BOM) & CSV Export...").clicked() {
                        open_cad_tool_tab(CadToolTab::Bom);
                        ui.close_menu();
                    }
                });

                ui.menu_button("CAD & Engineering", |ui| {
                    if ui.button("2D Parametric Sketcher (S)").clicked() {
                        state.interaction_mode = InteractionMode::Sketch;
                        ui.close_menu();
                    }
                    if ui.button("Design Table & Variables...").clicked() {
                        state.inspector_tab = InspectorTab::DesignTable;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Assemblies & Kinematic Mates...").clicked() {
                        state.inspector_tab = InspectorTab::Assembly;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("2D Orthographic Drafting...").clicked() {
                        state.inspector_tab = InspectorTab::Drafting;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Sheet Metal & Edge Flange...").clicked() {
                        state.inspector_tab = InspectorTab::SheetMetal;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Standard Parts & Gears...").clicked() {
                        state.inspector_tab = InspectorTab::Mechanical;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("FEA Structural Stress...").clicked() {
                        state.inspector_tab = InspectorTab::Fea;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("CAM 3-Axis Toolpaths & G-Code...").clicked() {
                        state.inspector_tab = InspectorTab::Cam;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("Mold Draft & Parting Line...").clicked() {
                        state.inspector_tab = InspectorTab::Mold;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    if ui.button("CAD Quality Audit & Mass Props...").clicked() {
                        state.inspector_tab = InspectorTab::CadAudit;
                        state.show_inspector = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button("Mechanical Quick-Starters", |ui| {
                        if ui.button("Flanged Bracket (Associative)").clicked() {
                            spawn_cad_starter(state, 0);
                            ui.close_menu();
                        }
                        if ui.button("Hex Bolt & Head Assembly").clicked() {
                            spawn_cad_starter(state, 1);
                            ui.close_menu();
                        }
                        if ui.button("Lofted Transition Duct").clicked() {
                            spawn_cad_starter(state, 2);
                            ui.close_menu();
                        }
                    });
                });

                ui.menu_button("Inspect & Measure", |ui| {
                    if ui.button("Toggle 2-Point Measure Tape").clicked() {
                        state.measure_tool.active = !state.measure_tool.active;
                        ui.close_menu();
                    }
                    if ui.button("Toggle Live CAD Section Cut").clicked() {
                        app::ui::overlays::measure_overlay::toggle_section_cut(state);
                        ui.close_menu();
                    }
                    if ui.button("3D Print Wall-Thickness Inspector...").clicked() {
                        state.print_inspector.show_dialog = !state.print_inspector.show_dialog;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut state.show_wireframe, "Wireframe Overlay");
                    ui.checkbox(&mut state.show_grid, "Engineering Grid");
                    ui.separator();
                    if ui.button("Front View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Front);
                        ui.close_menu();
                    }
                    if ui.button("Top View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Top);
                        ui.close_menu();
                    }
                    if ui.button("Right View").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Right);
                        ui.close_menu();
                    }
                    if ui.button("Perspective / Isometric").clicked() {
                        state.camera.set_standard_view(render_viewport::StandardView::Isometric);
                        ui.close_menu();
                    }
                });

                ui.menu_button("Window", |ui| {
                    ui.checkbox(&mut state.show_outliner, "Outliner");
                    ui.checkbox(&mut state.show_inspector, "Engineering Inspector");
                    ui.checkbox(&mut state.show_viewport_hud, "Viewport HUD");
                    ui.checkbox(&mut state.show_left_toolbar, "Left Toolbar");
                    if ui.button("Preferences...").clicked() {
                        state.preferences.show_dialog = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("CAD Help & Shortcuts (F1)").clicked() {
                        state.show_help_dialog = true;
                        ui.close_menu();
                    }
                });
                });
            });
        });
    });

    egui::TopBottomPanel::top("viewport_ribbon_header")
        .frame(tokens.header_frame())
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_label(state.show_inspector, "Inspector")
                        .clicked()
                        .then(|| state.show_inspector = !state.show_inspector);
                    ui.selectable_label(state.show_outliner, "Outliner")
                        .clicked()
                        .then(|| state.show_outliner = !state.show_outliner);
                    ui.selectable_label(state.show_viewport_hud, "HUD")
                        .clicked()
                        .then(|| state.show_viewport_hud = !state.show_viewport_hud);
                    ui.selectable_label(state.show_left_toolbar, "Tools")
                        .clicked()
                        .then(|| state.show_left_toolbar = !state.show_left_toolbar);
                });

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("MODE:")
                            .small()
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Object, "Object");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Sketch, "Sketch");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::Edit, "Edit");
                    ui.selectable_value(&mut state.interaction_mode, InteractionMode::CurveEdit, "Curve");
                    ui.separator();

                    let grid_lbl = state
                        .camera
                        .adaptive_grid_label_in_unit(state.unit_scale(), state.unit_suffix());
                    ui.menu_button(
                        format!("Unit: {} (Grid {})", state.unit_suffix(), grid_lbl),
                        |ui| {
                            for (lbl, u, snap_m) in [
                                ("Millimeters (mm)", UnitType::Mm, 0.005_f32),
                                ("Centimeters (cm)", UnitType::Cm, 0.01),
                                ("Meters (m)", UnitType::M, 0.1),
                                ("Inches (in)", UnitType::In, 0.0254),
                            ] {
                                if ui.selectable_label(state.scene_unit == u, lbl).clicked() {
                                    state.scene_unit = u;
                                    state.grid_snap_size = snap_m;
                                    ui.close_menu();
                                }
                            }
                        },
                    );

                    if ui.selectable_label(state.snap_enabled, "Snap").clicked() {
                        state.snap_enabled = !state.snap_enabled;
                        if state.snap_enabled {
                            state.snap_target = SnapTarget::Grid;
                        }
                    }
                    if ui.selectable_label(state.measure_tool.active, "Measure").clicked() {
                        state.measure_tool.active = !state.measure_tool.active;
                    }
                    if ui.selectable_label(state.section_cut.enabled, "Section").clicked() {
                        app::ui::overlays::measure_overlay::toggle_section_cut(state);
                    }
                    ui.toggle_value(&mut state.show_wireframe, "Wire");
                    ui.toggle_value(&mut state.show_grid, "Grid");
                    if ui.selectable_label(is_cad_tools_open(), "Solid Features").clicked() {
                        toggle_cad_tools_open();
                    }
                });
            });
        });
}

fn draw_cad_frame(state: &mut AppState) {
    let mut actions = UiActions::default();

    draw_cad_top_bar(state, &mut actions);
    if state.show_status_bar {
        app::ui::timeline::draw_status_bar(state);
    }

    if state.docking_state.is_enabled {
        app::ui::docking::draw_dock_area(state, &mut actions);
    } else {
        app::ui::outliner::draw_outliner(state, &mut actions);
        app::ui::inspector::draw_inspector(state, &mut actions);
    }

    app::ui::render_dialog::draw_render_dialog(state);
    app::ui::help_dialog::draw_help_dialog(state);
    app::ui::print_inspector::draw_print_inspector(state);
    app::ui::history_panel::draw_history_window(state);
    app::ui::welcome_hub::draw_welcome_hub(state, &mut actions);
    app::ui::preferences::draw_preferences_dialog(state);
    draw_cad_tools_window(state);

    execute_ui_actions(state, actions);
    app::ui::overlays::draw_overlays(state);
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut application = App::with_delegate(Box::new(CadAppDelegate), parse_open_arg());
    event_loop.run_app(&mut application).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cad_delegate_profile() {
        let d = CadAppDelegate;
        assert_eq!(d.profile(), AppProfile::Cad);
        assert!(d.window_title().contains("Plumb CAD"));
    }
}
