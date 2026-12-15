//! Corner-Table High-Density Sculpting & DynTopo Inspector Panel
//!
//! Provides interactive controls for:
//! - Pointerless flat-array digital clay sculpting without Half-Edge memory overhead.
//! - Dynamic topology adaptive edge splitting and decimation.
//! - Real-time triangle/vertex telemetry and memory consumption metrics.

use core_math::{vec3, Vec3};
use geo_kernel::{CornerBrushType, CornerSculptBrush};
use graph_engine::{Command, NodeData, NodeId};

use crate::commands::modeling::corner_table::{
    ApplyCornerTableSculptCommand, RemeshCornerTableCommand,
};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the Corner-Table Sculpting Inspector panel
#[derive(Debug, Clone)]
pub struct CornerTableUiState {
    pub brush_type: CornerBrushType,
    pub radius: f32,
    pub strength: f32,
    pub dyntopo_enabled: bool,
    pub detail_size: f32,
    pub remesh_target_edge: f32,
    pub status_message: Option<String>,
}

impl Default for CornerTableUiState {
    fn default() -> Self {
        Self {
            brush_type: CornerBrushType::Clay,
            radius: 0.8,
            strength: 0.35,
            dyntopo_enabled: true,
            detail_size: 0.25,
            remesh_target_edge: 0.3,
            status_message: None,
        }
    }
}

/// Renders the Corner-Table Sculpting Inspector panel
pub fn draw_corner_table_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Corner-Table Sculpting & DynTopo");
    ui.label(
        egui::RichText::new(
            "Pointerless V & O flat-array kernel for 10M+ dense triangle sculpting.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("corner_table_ui_state");
    let mut ct_state = ui
        .data_mut(|d| d.get_temp::<CornerTableUiState>(state_id))
        .unwrap_or_default();

    let target_node_id = sel_id.or_else(|| {
        state.scene.nodes.iter().find_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some(id)
            } else {
                None
            }
        })
    });

    if let Some(node_id) = target_node_id {
        let node_name = state
            .scene
            .nodes
            .get(node_id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let (vert_count, face_count) = if let Some(node) = state.scene.nodes.get(node_id) {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                (base_mesh.vertices.len(), base_mesh.faces.len())
            } else {
                (0, 0)
            }
        } else {
            (0, 0)
        };

        ui.group(|ui| {
            ui.label(egui::RichText::new(format!("Target: {}", node_name)).strong());
            ui.label(format!(
                "Active Vertices: {} | Triangles: {}",
                vert_count, face_count
            ));
            let ct_ram_kb = (face_count * 24 + vert_count * 24) / 1024;
            let he_ram_kb = (face_count * 96 + vert_count * 64) / 1024;
            ui.label(
                egui::RichText::new(format!(
                    "RAM Footprint: ~{} KB (vs Half-Edge ~{} KB, 75% savings)",
                    ct_ram_kb, he_ram_kb
                ))
                .small()
                .color(egui::Color32::from_rgb(120, 220, 140)),
            );
        });

        ui.add_space(6.0);

        // SECTION 1: Sculpt Brush Controls
        ui.group(|ui| {
            ui.label(egui::RichText::new("1. Digital Clay Brush").strong());
            egui::ComboBox::from_label("Brush Type")
                .selected_text(format!("{:?}", ct_state.brush_type))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Clay,
                        "Clay Strips",
                    );
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Draw,
                        "Surface Draw",
                    );
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Inflate,
                        "Inflate / Bulge",
                    );
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Smooth,
                        "Laplacian Smooth",
                    );
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Flatten,
                        "Planar Flatten",
                    );
                    ui.selectable_value(
                        &mut ct_state.brush_type,
                        CornerBrushType::Pinch,
                        "Crease Pinch",
                    );
                });

            ui.add(egui::Slider::new(&mut ct_state.radius, 0.05..=3.0).text("Radius (m)"));
            ui.add(egui::Slider::new(&mut ct_state.strength, 0.01..=1.0).text("Strength"));

            ui.separator();
            ui.checkbox(
                &mut ct_state.dyntopo_enabled,
                "Adaptive Dynamic Topology (DynTopo)",
            );
            if ct_state.dyntopo_enabled {
                ui.add(
                    egui::Slider::new(&mut ct_state.detail_size, 0.05..=1.0)
                        .text("Detail Edge Size"),
                );
            }

            if ui.button("Apply Clay Sculpt Stroke").clicked() {
                let brush = CornerSculptBrush {
                    brush_type: ct_state.brush_type,
                    center: vec3(0.0, 0.5, 0.0),
                    radius: ct_state.radius,
                    strength: ct_state.strength,
                    normal: Vec3::Y,
                    drag_delta: Vec3::ZERO,
                    dyntopo_enabled: ct_state.dyntopo_enabled,
                    detail_size: ct_state.detail_size,
                    ..Default::default()
                };
                let mut cmd = ApplyCornerTableSculptCommand::new(node_id, brush);
                if cmd.execute(&mut state.scene).is_ok() {
                    ct_state.status_message = Some(format!(
                        "Applied {:?} stroke ({} vertices affected)",
                        ct_state.brush_type, cmd.affected_vertices
                    ));
                }
            }
        });

        ui.add_space(6.0);

        // SECTION 2: Uniform Refinement
        ui.group(|ui| {
            ui.label(egui::RichText::new("2. Uniform Corner-Table Refinement").strong());
            ui.add(
                egui::Slider::new(&mut ct_state.remesh_target_edge, 0.05..=1.5)
                    .text("Target Edge Length"),
            );

            if ui.button("⚡ Subdivide & Refine Surface").clicked() {
                let mut cmd = RemeshCornerTableCommand::new(node_id, ct_state.remesh_target_edge);
                if cmd.execute(&mut state.scene).is_ok() {
                    ct_state.status_message =
                        Some("Refined surface using Corner-Table kernel".into());
                }
            }
        });
    } else {
        ui.label("Select a mesh node in Outliner to sculpt with Corner-Table.");
    }

    if let Some(msg) = &ct_state.status_message {
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(100, 220, 120), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, ct_state));
}
