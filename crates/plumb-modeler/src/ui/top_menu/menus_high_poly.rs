//! Dedicated High-Poly & SubD Pipeline menu for `plumb-modeler` (v1.80.0).

use app::state::AppState;
use geo_kernel::high_poly_pipeline::{FuseRemeshConfig, RetopoProjectConfig};
use geo_kernel::modifiers::generate::{AutoSmoothMode, BevelModifier, SubdivideModifier};
use graph_engine::NodeData;

use geo_kernel::mandelbulb::MandelbulbParams;

use crate::ui::high_poly_studio::{
    add_weighted_normals_modifier, apply_edge_crease_or_auto, instantiate_selected_shared,
    is_high_poly_studio_open, open_high_poly_studio, run_fuse_visible_primitives,
    run_retopo_and_project_selected, spawn_live_gpu_mandelbulb, spawn_mandelbulb_fractal,
    toggle_high_poly_studio, virtualize_selected_to_meshlet_dag,
};

pub fn draw_high_poly_menu(state: &mut AppState, ui: &mut egui::Ui) {
    ui.menu_button("Mesh", |ui| {
        if ui
            .selectable_label(is_high_poly_studio_open(), "High-Poly & SubD Pipeline Studio...")
            .clicked()
        {
            toggle_high_poly_studio();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Fuse Visible Primitives -> Voxel Remesh -> Polish").clicked() {
            run_fuse_visible_primitives(state, &FuseRemeshConfig::default());
            ui.close_menu();
        }
        if ui.button("Auto-Retopo (QuadriFlow) + Shrinkwrap Project").clicked() {
            run_retopo_and_project_selected(state, &RetopoProjectConfig::default());
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Add Live Bevel (Holding Edges)").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get_mut(id) {
                    if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                        modifier_stack.add_modifier(Box::new(BevelModifier::new(0.04)));
                        state.sync_gpu_meshes();
                    }
                }
            }
            ui.close_menu();
        }
        if ui.button("Add Live Catmull-Clark SubD (2x)").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get_mut(id) {
                    if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                        modifier_stack.add_modifier(Box::new(SubdivideModifier::new(2)));
                        state.sync_gpu_meshes();
                    }
                }
            }
            ui.close_menu();
        }
        if ui.button("Add Weighted Normals (Area-Weighted)").clicked() {
            add_weighted_normals_modifier(state, AutoSmoothMode::AreaWeighted);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Auto-Crease Sharp Edges (35°)").clicked() {
            apply_edge_crease_or_auto(state, None, 35.0);
            ui.close_menu();
        }
        if ui.button("Crease Selected Edges (1.0)").clicked() {
            apply_edge_crease_or_auto(state, Some(1.0), 35.0);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Virtualize Selected to Meshlet DAG (Nanite LOD)").clicked() {
            virtualize_selected_to_meshlet_dag(state);
            ui.close_menu();
        }
        if ui.button("Instantiate Shared (Zero-Copy)").clicked() {
            instantiate_selected_shared(state);
            ui.close_menu();
        }
        if ui.button("Spawn 3D Mandelbulb Fractal (Power-8)").clicked() {
            spawn_mandelbulb_fractal(state, &MandelbulbParams::default());
            ui.close_menu();
        }
        if ui.button("Spawn Live GPU Mandelbulb (Raymarched SDF)").clicked() {
            spawn_live_gpu_mandelbulb(state, 1.5);
            ui.close_menu();
        }
        if ui
            .button("Bake High-Poly -> Low-Poly Maps (Normal/AO/Curvature)...")
            .clicked()
        {
            if state.bake_state.high_poly_node.is_none() {
                state.bake_state.high_poly_node = state.selected_node;
            }
            state.bake_state.show_dialog = true;
            ui.close_menu();
        }
        if ui.button("Open Pipeline Studio...").clicked() {
            open_high_poly_studio();
            ui.close_menu();
        }
    });
}
