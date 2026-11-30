//! OpenVDB Volumetrics, Sparse Level Set CSG & NanoVDB Studio Panel.

use crate::commands::modeling::vdb::VdbRemeshCommand;
use crate::state::AppState;
use core_math::{vec3, Transform};
use egui::Ui;
use geo_kernel::{
    mesh_to_level_set, LevelSetConfig, NanoGridBuffer, VdbBooleanOp, VolumeGenerators,
};
use graph_engine::{NodeData, SceneNode};

/// Persistent UI state for the OpenVDB & NanoVDB inspector panel.
#[derive(Debug, Clone)]
pub struct VdbUiState {
    pub voxel_size: f32,
    pub csg_op: VdbBooleanOp,
    pub smooth_radius: f32,
    pub morph_offset: f32,
    pub status_message: Option<String>,
}

impl Default for VdbUiState {
    fn default() -> Self {
        Self {
            voxel_size: 0.1,
            csg_op: VdbBooleanOp::SmoothUnion,
            smooth_radius: 0.15,
            morph_offset: 0.1,
            status_message: None,
        }
    }
}

pub fn draw_volumetrics_panel(ui: &mut Ui, state: &mut AppState) {
    ui.heading("OpenVDB & NanoVDB Volumetrics");
    ui.label(
        egui::RichText::new(
            "Sparse hierarchical voxel grids (8x8x8 bricks), level set CSG, and NanoVDB GPU buffers.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("openvdb_ui_state");
    let mut v_state = ui
        .data_mut(|d| d.get_temp::<VdbUiState>(state_id))
        .unwrap_or_default();

    let sel_id = state.selected_node;
    let has_mesh = sel_id.is_some_and(|id| {
        state
            .scene
            .nodes
            .get(id)
            .is_some_and(|n| matches!(n.data, NodeData::Mesh { .. }))
    });

    // 1. Level Set CSG Booleans
    ui.group(|ui| {
        ui.label(egui::RichText::new("Sparse Level Set CSG Booleans").strong());

        ui.horizontal(|ui| {
            ui.label("Voxel Size:");
            ui.add(egui::Slider::new(&mut v_state.voxel_size, 0.04..=0.3).text("m"));
        });

        ui.horizontal(|ui| {
            ui.label("CSG Operation:");
            ui.selectable_value(
                &mut v_state.csg_op,
                VdbBooleanOp::SmoothUnion,
                "Smooth Union",
            );
            ui.selectable_value(&mut v_state.csg_op, VdbBooleanOp::Union, "Union");
            ui.selectable_value(&mut v_state.csg_op, VdbBooleanOp::Difference, "Diff");
            ui.selectable_value(&mut v_state.csg_op, VdbBooleanOp::Intersection, "Intersect");
        });

        if v_state.csg_op == VdbBooleanOp::SmoothUnion {
            ui.horizontal(|ui| {
                ui.label("Smooth Blend Radius:");
                ui.add(egui::Slider::new(&mut v_state.smooth_radius, 0.02..=0.5).text("m"));
            });
        }

        ui.horizontal(|ui| {
            ui.label("Morphological Offset:");
            ui.add(egui::Slider::new(&mut v_state.morph_offset, -0.5..=0.5).text("m"));
        });

        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_mesh, egui::Button::new("Execute Volumetric Remesh"))
                .on_hover_text(
                    "Converts active mesh to sparse level set and reconstructs manifold isosurface",
                )
                .clicked()
            {
                if let Some(target) = sel_id {
                    let mut cmd = VdbRemeshCommand::new(target, v_state.voxel_size);
                    if let Err(e) = cmd.execute(state) {
                        v_state.status_message = Some(format!("Remesh failed: {e}"));
                    } else {
                        v_state.status_message =
                            Some("Level set remesh completed successfully".to_string());
                    }
                }
            }
        });
    });

    ui.add_space(6.0);

    // 2. NanoVDB Contiguous GPU Buffer Telemetry
    ui.group(|ui| {
        ui.label(egui::RichText::new("NanoVDB GPU Buffer Architecture").strong());

        if let Some(id) = sel_id {
            if let Some(node) = state.scene.nodes.get(id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let config = LevelSetConfig {
                        voxel_size: v_state.voxel_size,
                        half_width_voxels: 3.0,
                    };
                    let grid = mesh_to_level_set(base_mesh, config);
                    let nano = NanoGridBuffer::from_vdb_grid(&grid);

                    ui.horizontal(|ui| {
                        ui.label(format!("Active Bricks: {}", nano.header.brick_count));
                        ui.separator();
                        ui.label(format!("Voxels: {}", nano.header.brick_count * 512));
                        ui.separator();
                        ui.label(format!(
                            "Size: {:.1} KB",
                            nano.header.total_byte_size as f32 / 1024.0
                        ));
                    });

                    ui.add_space(4.0);

                    if ui.button("Export NanoVDB Buffer (.nvdb)").clicked() {
                        let bytes = nano.to_bytes();
                        v_state.status_message = Some(format!(
                            "Packed NanoVDB binary buffer: {} bytes (Ready for GPU compute)",
                            bytes.len()
                        ));
                    }
                }
            }
        } else {
            ui.label("Select a mesh node to inspect NanoVDB buffer parameters.");
        }
    });

    ui.add_space(6.0);

    // 3. Procedural Atmospheric VFX Volumes
    ui.group(|ui| {
        ui.label(egui::RichText::new("Procedural Atmospheric VFX").strong());

        ui.horizontal(|ui| {
            ui.label("Fog Density:");
            ui.add(egui::Slider::new(&mut state.vdb_density, 0.05..=2.0));
        });

        ui.horizontal(|ui| {
            if ui.button("Spawn Ground Fog Grid").clicked() {
                let grid = VolumeGenerators::create_ground_fog(4.0, 1.2, state.vdb_density, 0.15);
                let active_bricks = grid.active_brick_count();
                let iso_mesh = grid.extract_isosurface(0.08);

                let node = SceneNode::new_mesh("GroundFog_Volume", Transform::IDENTITY, iso_mesh);
                let id = state.scene.add_node(node);
                state.selected_node = Some(id);
                state.sync_gpu_meshes();
                v_state.status_message = Some(format!(
                    "Spawned OpenVDB ground fog ({} active bricks)",
                    active_bricks
                ));
            }

            if ui.button("Spawn Cumulus Cloud").clicked() {
                let center = vec3(0.0, 2.5, 0.0);
                let grid = VolumeGenerators::create_cumulus_cloud(
                    center,
                    state.vdb_cloud_radius,
                    state.vdb_density,
                    0.12,
                );
                let active_bricks = grid.active_brick_count();
                let iso_mesh = grid.extract_isosurface(state.vdb_iso_level);

                let node =
                    SceneNode::new_mesh("CumulusCloud_Volume", Transform::IDENTITY, iso_mesh);
                let id = state.scene.add_node(node);
                state.selected_node = Some(id);
                state.sync_gpu_meshes();
                v_state.status_message = Some(format!(
                    "Spawned Cumulus Cloud ({} active bricks)",
                    active_bricks
                ));
            }
        });
    });

    if let Some(msg) = &v_state.status_message {
        ui.add_space(6.0);
        ui.colored_label(egui::Color32::from_rgb(100, 220, 120), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, v_state));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vdb_cloud_generation() {
        let grid = VolumeGenerators::create_cumulus_cloud(vec3(0.0, 0.0, 0.0), 0.8, 1.0, 0.2);
        assert!(grid.active_brick_count() > 0);
        let mesh = grid.extract_isosurface(0.1);
        assert!(!mesh.vertices.is_empty());
    }
}
