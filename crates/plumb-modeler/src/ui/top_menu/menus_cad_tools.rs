//! CAD Operations, Mechanical Engineering, and Geometry Tools Top Menu.
//!
//! Provides direct top-menu access to all discrete modeling engines,
//! parametric design tables, FEA structural analysis, and CAM toolpath generators.

use app::state::{AppState, SketchFeatureOp, SketchSolidLink};
use app::types::*;
use app::ui::actions::UiActions;
use core_math::{vec2, vec3, Transform};
use geo_kernel::{extrude_sketch, loft_sketches, Primitives, Sketch, Workplane};
use graph_engine::SceneNode;

pub fn spawn_mechanical_starter(state: &mut AppState, kind: u8) {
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

pub fn draw_cad_tools_menu(state: &mut AppState, _actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.menu_button("CAD & Tools", |ui| {
        ui.menu_button("Solid & CAD B-Rep", |ui| {
            if ui.button("2D CAD Sketcher (S)").clicked() {
                state.interaction_mode = InteractionMode::Sketch;
                ui.close_menu();
            }
            if ui.button("Sheet Metal & Edge Flange...").clicked() {
                state.inspector_tab = InspectorTab::SheetMetal;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Mechanical Fasteners & Gears...").clicked() {
                state.inspector_tab = InspectorTab::Mechanical;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Kinematic Assembly Mates...").clicked() {
                state.inspector_tab = InspectorTab::Assembly;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("2D Orthographic Drafting Sheet...").clicked() {
                state.inspector_tab = InspectorTab::Drafting;
                state.show_inspector = true;
                ui.close_menu();
            }
        });

        ui.menu_button("Mesh Topology & Surgery", |ui| {
            if ui.button("Voronoi Fracture & Shatter...").clicked() {
                state.inspector_tab = InspectorTab::Fracture;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Radial Ribs & Structural Webs...").clicked() {
                state.inspector_tab = InspectorTab::Radial;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("OpenVDB Level-Set & Remesh...").clicked() {
                state.inspector_tab = InspectorTab::OpenVdb;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Corner Table Topological Surgery...").clicked() {
                state.inspector_tab = InspectorTab::CornerTable;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui
                .button("Differential Geometry (Laplace-Beltrami)...")
                .clicked()
            {
                state.inspector_tab = InspectorTab::Differential;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Multi-Kernel Geometry Bridge...").clicked() {
                state.inspector_tab = InspectorTab::Bridge;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Meshlet Cluster DAG Streaming...").clicked() {
                state.inspector_tab = InspectorTab::Meshlet;
                state.show_inspector = true;
                ui.close_menu();
            }
        });

        ui.separator();

        ui.menu_button("Engineering & Quality Audit", |ui| {
            if ui
                .button("CAD Quality Audit & Mass Properties...")
                .clicked()
            {
                state.inspector_tab = InspectorTab::CadAudit;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("Mold Draft Angle & Parting Line...").clicked() {
                state.inspector_tab = InspectorTab::Mold;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("FEA Structural Stress Simulation...").clicked() {
                state.inspector_tab = InspectorTab::Fea;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui.button("CAM 3-Axis Toolpath & G-Code...").clicked() {
                state.inspector_tab = InspectorTab::Cam;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui
                .button("Generative Design & Topology Optimization...")
                .clicked()
            {
                state.inspector_tab = InspectorTab::Generative;
                state.show_inspector = true;
                ui.close_menu();
            }
            if ui
                .button("Parametric Design Table & Variables...")
                .clicked()
            {
                state.inspector_tab = InspectorTab::DesignTable;
                state.show_inspector = true;
                ui.close_menu();
            }
        });

        ui.separator();

        ui.menu_button("Mechanical Quick-Starters", |ui| {
            if ui.button("Flanged Bracket (Associative Sketch)").clicked() {
                spawn_mechanical_starter(state, 0);
                ui.close_menu();
            }
            if ui.button("Hex Bolt & Head Assembly").clicked() {
                spawn_mechanical_starter(state, 1);
                ui.close_menu();
            }
            if ui.button("Lofted Transition Duct (2-Sketch Loft)").clicked() {
                spawn_mechanical_starter(state, 2);
                ui.close_menu();
            }
        });

        ui.separator();

        if ui.button("Quick CAD Precision Layout").clicked() {
            app::ui::workspaces::apply_workspace(
                state,
                app::ui::workspaces::WorkspaceTemplate::CadPrecision,
            );
            ui.close_menu();
        }
        if ui.button("Quick Hard-Surface Modeling Layout").clicked() {
            app::ui::workspaces::apply_workspace(
                state,
                app::ui::workspaces::WorkspaceTemplate::HardSurface,
            );
            ui.close_menu();
        }
    });
}
