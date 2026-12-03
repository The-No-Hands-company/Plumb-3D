//! OpenVDB Volumetrics, Sparse Level Set CSG & NanoVDB Studio Panel.

use crate::commands::modeling::vdb::VdbRemeshCommand;
use crate::commands::SculptStrokeCommand;
use crate::state::AppState;
use core_math::{vec3, Transform};
use egui::Ui;
use geo_kernel::{
    create_level_set_box, create_level_set_capsule, create_level_set_sphere,
    create_level_set_torus, mesh_to_level_set, vdb_close_gaps, vdb_crop_plane, vdb_csg_boolean,
    vdb_dilate, vdb_erode, vdb_hollow_shell, vdb_open_despike, vdb_smooth_filter,
    vdb_symmetrize_axis, LevelSetConfig, NanoGridBuffer, VdbBooleanOp, VdbGrid, VolumeGenerators,
};
use graph_engine::{NodeData, NodeId, SceneNode};

/// Persistent UI state for the OpenVDB & NanoVDB inspector panel.
#[derive(Debug, Clone)]
pub struct VdbUiState {
    pub voxel_size: f32,
    pub csg_op: VdbBooleanOp,
    pub smooth_radius: f32,
    pub morph_offset: f32,
    pub csg_target_id: Option<NodeId>,
    pub cached_nano_stats: Option<(NodeId, usize, usize, f32, u32, u64)>,
    pub status_message: Option<String>,
}

impl Default for VdbUiState {
    fn default() -> Self {
        Self {
            voxel_size: 0.1,
            csg_op: VdbBooleanOp::SmoothUnion,
            smooth_radius: 0.15,
            morph_offset: 0.1,
            csg_target_id: None,
            cached_nano_stats: None,
            status_message: None,
        }
    }
}

fn apply_vdb_mesh_filter<F: FnOnce(&VdbGrid) -> VdbGrid>(
    state: &mut AppState,
    sel_id: NodeId,
    voxel_size: f32,
    op_name: &str,
    f: F,
) -> bool {
    let old_mesh = match state.scene.nodes.get(sel_id).map(|n| &n.data) {
        Some(NodeData::Mesh { base_mesh, .. }) => base_mesh.clone(),
        _ => return false,
    };
    let grid = mesh_to_level_set(
        &old_mesh,
        LevelSetConfig {
            voxel_size: voxel_size.clamp(0.03, 0.35),
            half_width_voxels: 3.0,
        },
    );
    let next_grid = f(&grid);
    let new_mesh = next_grid.extract_isosurface(0.0);
    let cmd = Box::new(SculptStrokeCommand {
        node_id: sel_id,
        brush_name: op_name.to_string(),
        old_mesh,
        new_mesh,
    });
    let ok = state.history.execute(cmd, &mut state.scene).is_ok();
    if ok {
        state.sync_gpu_meshes();
    }
    ok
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

        // CSG Operand Mesh Selector & Execution
        let other_meshes: Vec<(NodeId, String)> = state
            .scene
            .nodes
            .iter()
            .filter_map(|(id, n)| {
                if Some(id) != sel_id && matches!(n.data, NodeData::Mesh { .. }) {
                    Some((id, n.name.clone()))
                } else {
                    None
                }
            })
            .collect();
        if !other_meshes.is_empty() {
            if v_state
                .csg_target_id
                .is_none_or(|tid| !other_meshes.iter().any(|(id, _)| *id == tid))
            {
                v_state.csg_target_id = Some(other_meshes[0].0);
            }
            ui.horizontal(|ui| {
                ui.label("Operand Mesh:");
                let sel_label = other_meshes
                    .iter()
                    .find(|(id, _)| Some(*id) == v_state.csg_target_id)
                    .map(|(_, name)| name.as_str())
                    .unwrap_or("None");
                egui::ComboBox::from_id_salt("vdb_csg_operand_mesh")
                    .selected_text(sel_label)
                    .show_ui(ui, |ui| {
                        for (id, name) in &other_meshes {
                            ui.selectable_value(&mut v_state.csg_target_id, Some(*id), name);
                        }
                    });
                if ui
                    .add_enabled(has_mesh, egui::Button::new("Apply VDB CSG"))
                    .clicked()
                {
                    if let (Some(a_id), Some(b_id)) = (sel_id, v_state.csg_target_id) {
                        let b_data = state.scene.nodes.get(b_id).and_then(|bn| {
                            if let NodeData::Mesh { base_mesh, .. } = &bn.data {
                                Some((base_mesh.clone(), bn.world_matrix))
                            } else {
                                None
                            }
                        });
                        let a_inv = state
                            .scene
                            .nodes
                            .get(a_id)
                            .map(|an| an.world_matrix.inverse())
                            .unwrap_or(core_math::Mat4::IDENTITY);
                        if let Some((mut b_mesh, b_world)) = b_data {
                            let rel = a_inv * b_world;
                            for (_, v) in b_mesh.vertices.iter_mut() {
                                v.position = rel.transform_point3(v.position);
                            }
                            let cfg = LevelSetConfig {
                                voxel_size: v_state.voxel_size.clamp(0.03, 0.35),
                                half_width_voxels: 3.0,
                            };
                            let b_grid = mesh_to_level_set(&b_mesh, cfg);
                            let op = v_state.csg_op;
                            let blend = v_state.smooth_radius;
                            if apply_vdb_mesh_filter(
                                state,
                                a_id,
                                v_state.voxel_size,
                                "VDB CSG Boolean",
                                |a_grid| vdb_csg_boolean(a_grid, &b_grid, op, blend),
                            ) {
                                v_state.status_message = Some("Applied VDB CSG Boolean".into());
                            }
                        }
                    }
                }
            });
        }
    });

    ui.add_space(6.0);

    // 1b. Volumetric Level-Set Filters & Primitives
    ui.group(|ui| {
        ui.label(egui::RichText::new("Volumetric Level-Set Filters & Primitives").strong());
        let vs = v_state.voxel_size.clamp(0.03, 0.35);
        let off = v_state.morph_offset.abs().max(vs * 0.5);
        ui.horizontal_wrapped(|ui| {
            if let Some(target) = sel_id.filter(|_| has_mesh) {
                if ui.small_button("Smooth").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Smooth", |g| vdb_smooth_filter(g, 1))
                {
                    v_state.status_message = Some("Applied VDB Smooth".into());
                }
                if ui.small_button("Dilate").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Dilate", |g| vdb_dilate(g, off))
                {
                    v_state.status_message = Some("Applied VDB Dilate".into());
                }
                if ui.small_button("Erode").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Erode", |g| vdb_erode(g, off))
                {
                    v_state.status_message = Some("Applied VDB Erode".into());
                }
                if ui.small_button("Hollow Shell").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Hollow Shell", |g| vdb_hollow_shell(g, off.max(vs * 2.0)))
                {
                    v_state.status_message = Some("Applied VDB Hollow Shell".into());
                }
                if ui.small_button("Close Gaps").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Close Gaps", |g| vdb_close_gaps(g, off))
                {
                    v_state.status_message = Some("Applied VDB Close Gaps".into());
                }
                if ui.small_button("Despike").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Despike", |g| vdb_open_despike(g, off))
                {
                    v_state.status_message = Some("Applied VDB Despike".into());
                }
                if ui.small_button("Slice Flat Base").clicked()
                    && apply_vdb_mesh_filter(state, target, vs, "VDB Slice Flat Base", |g| {
                        let (bmin, _) = g.world_bounds();
                        vdb_crop_plane(g, vec3(0.0, bmin.y + vs * 1.5, 0.0), -core_math::Vec3::Y)
                    })
                {
                    v_state.status_message = Some("Applied VDB Slice Flat Base".into());
                }
                for (lbl, axis) in [("Mirror X", 0u8), ("Mirror Y", 1u8), ("Mirror Z", 2u8)] {
                    if ui.small_button(lbl).clicked()
                        && apply_vdb_mesh_filter(state, target, vs, lbl, |g| vdb_symmetrize_axis(g, axis, true))
                    {
                        v_state.status_message = Some(format!("Applied VDB {lbl}"));
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Spawn Level-Set:");
            let mut spawn_vdb = |name: &str, grid: VdbGrid| {
                let mesh = grid.extract_isosurface(0.0);
                let id = state.scene.add_node(SceneNode::new_mesh(name, Transform::IDENTITY, mesh));
                state.selected_node = Some(id);
                state.sync_gpu_meshes();
                v_state.status_message = Some(format!("Spawned {name}"));
            };
            if ui.small_button("+ Sphere").clicked() {
                spawn_vdb("VDB_Sphere", create_level_set_sphere(vec3(0.0, 1.0, 0.0), 1.0, vs, 3.0));
            }
            if ui.small_button("+ Box").clicked() {
                spawn_vdb("VDB_Box", create_level_set_box(vec3(0.0, 1.0, 0.0), vec3(0.9, 0.9, 0.9), vs, 3.0));
            }
            if ui.small_button("+ Capsule").clicked() {
                spawn_vdb("VDB_Capsule", create_level_set_capsule(vec3(0.0, 0.5, 0.0), vec3(0.0, 1.8, 0.0), 0.55, vs, 3.0));
            }
            if ui.small_button("+ Torus").clicked() {
                spawn_vdb("VDB_Torus", create_level_set_torus(vec3(0.0, 1.0, 0.0), 1.0, 0.35, vs, 3.0));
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
                    let vc = base_mesh.vertices.len();
                    let fc = base_mesh.faces.len();
                    let vs = v_state.voxel_size.clamp(0.03, 0.35);
                    let needs_recompute = v_state.cached_nano_stats.is_none_or(|(cid, cv, cf, cvs, _, _)| {
                        cid != id || cv != vc || cf != fc || (cvs - vs).abs() > 1e-4
                    });
                    if needs_recompute {
                        let config = LevelSetConfig {
                            voxel_size: vs,
                            half_width_voxels: 3.0,
                        };
                        let grid = mesh_to_level_set(base_mesh, config);
                        let nano = NanoGridBuffer::from_vdb_grid(&grid);
                        v_state.cached_nano_stats = Some((
                            id,
                            vc,
                            fc,
                            vs,
                            nano.header.brick_count,
                            nano.header.total_byte_size,
                        ));
                    }
                    let (brick_count, total_byte_size) = v_state
                        .cached_nano_stats
                        .map(|(_, _, _, _, b, s)| (b, s))
                        .unwrap_or((0, 0));

                    ui.horizontal(|ui| {
                        ui.label(format!("Active Bricks: {}", brick_count));
                        ui.separator();
                        ui.label(format!("Voxels: {}", brick_count * 512));
                        ui.separator();
                        ui.label(format!("Size: {:.1} KB", total_byte_size as f32 / 1024.0));
                    });

                    ui.add_space(4.0);

                    if ui.button("Export NanoVDB Buffer (.nvdb)").clicked() {
                        let grid = mesh_to_level_set(
                            base_mesh,
                            LevelSetConfig {
                                voxel_size: vs,
                                half_width_voxels: 3.0,
                            },
                        );
                        let nano = NanoGridBuffer::from_vdb_grid(&grid);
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

    #[test]
    fn test_vdb_boolean_modifier_smooth_union_and_filters() {
        use geo_kernel::{Modifier, Primitives, VdbBooleanModifier};
        let a = Primitives::create_cube(1.4);
        let mut b = Primitives::create_uv_sphere(0.85, 12, 12);
        for (_, v) in b.vertices.iter_mut() {
            v.position += vec3(0.6, 0.4, 0.0);
        }
        let m = VdbBooleanModifier::new(b, VdbBooleanOp::SmoothUnion, 0.14, 0.2);
        let out = m.apply(&a).expect("VdbBooleanModifier succeeds");
        assert!(!out.faces.is_empty());
    }
}
