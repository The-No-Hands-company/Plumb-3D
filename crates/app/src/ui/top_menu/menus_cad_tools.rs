//! CAD Operations, Mechanical Engineering, and Geometry Tools Top Menu.
//!
//! Provides direct top-menu access to all discrete modeling engines,
//! parametric design tables, FEA structural analysis, and CAM toolpath generators.

use crate::state::AppState;
use crate::types::*;
use crate::ui::actions::UiActions;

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

        if ui.button("Quick CAD Precision Layout").clicked() {
            crate::ui::workspaces::apply_workspace(
                state,
                crate::ui::workspaces::WorkspaceTemplate::CadPrecision,
            );
            ui.close_menu();
        }
        if ui.button("Quick Hard-Surface Modeling Layout").clicked() {
            crate::ui::workspaces::apply_workspace(
                state,
                crate::ui::workspaces::WorkspaceTemplate::HardSurface,
            );
            ui.close_menu();
        }
    });
}
