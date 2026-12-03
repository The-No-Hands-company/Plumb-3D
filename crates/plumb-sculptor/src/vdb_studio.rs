//! VDB Volumetric Clay Filters & Smooth Boolean Primitive Stamps for Plumb Sculptor.

use app::commands::SculptStrokeCommand;
use app::state::AppState;
use core_math::Vec3;
use geo_kernel::openvdb::{
    create_level_set_box, create_level_set_capsule, create_level_set_sphere,
    create_level_set_torus, mesh_to_level_set, vdb_close_gaps, vdb_crop_plane, vdb_csg_boolean,
    vdb_dilate, vdb_erode, vdb_hollow_shell, vdb_open_despike, vdb_smooth_filter,
    vdb_symmetrize_axis, vdb_symmetrize_x, LevelSetConfig, VdbBooleanOp, VdbGrid,
};
use graph_engine::NodeData;

fn apply_vdb_op<F: FnOnce(&VdbGrid) -> VdbGrid>(state: &mut AppState, op_name: &str, f: F) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let vs = state.vdb_voxel_size.clamp(0.04, 0.25);

    let old_mesh = match state.scene.nodes.get(sel_id).map(|n| &n.data) {
        Some(NodeData::Mesh { base_mesh, .. }) => base_mesh.clone(),
        _ => return,
    };

    state.vdb_sculpt_grids.entry(sel_id).or_insert_with(|| {
        mesh_to_level_set(
            &old_mesh,
            LevelSetConfig {
                voxel_size: vs,
                half_width_voxels: 3.0,
            },
        )
    });

    let Some(curr_vdb) = state.vdb_sculpt_grids.get(&sel_id).cloned() else {
        return;
    };
    let next_vdb = f(&curr_vdb);
    let new_mesh = next_vdb.extract_isosurface(0.0);
    state.vdb_sculpt_grids.insert(sel_id, next_vdb);
    state.vdb_dirty = false;

    let cmd = Box::new(SculptStrokeCommand {
        node_id: sel_id,
        brush_name: op_name.to_string(),
        old_mesh,
        new_mesh,
    });
    let _ = state.history.execute(cmd, &mut state.scene);
    state.sync_gpu_meshes();
    state.set_status_message(format!("Applied {}", op_name));
}

/// Draws VDB Volumetric Filters and Smooth Boolean Stamp controls.
pub fn draw_vdb_studio(state: &mut AppState, ui: &mut egui::Ui) {
    let vs = state.vdb_voxel_size.clamp(0.04, 0.25);

    ui.label(egui::RichText::new("Voxel Resolution Presets").small().strong());
    ui.horizontal_wrapped(|ui| {
        for (label, preset_vs) in [("Coarse", 0.16_f32), ("Medium", 0.10_f32), ("Fine", 0.06_f32)] {
            if ui
                .selectable_label((state.vdb_voxel_size - preset_vs).abs() < 0.01, label)
                .clicked()
            {
                state.vdb_voxel_size = preset_vs;
                state.vdb_sculpt_grids.clear();
            }
        }
        if ui.small_button("Re-voxelize").clicked() {
            if let Some(sel_id) = state.selected_node {
                state.vdb_sculpt_grids.remove(&sel_id);
                apply_vdb_op(state, "VDB Re-voxelize", |g| g.clone());
            }
        }
        if ui.small_button("Step Finer").clicked() {
            state.vdb_voxel_size = (state.vdb_voxel_size * 0.7).clamp(0.04, 0.25);
            if let Some(sel_id) = state.selected_node {
                state.vdb_sculpt_grids.remove(&sel_id);
                apply_vdb_op(state, "VDB Step Finer", |g| g.clone());
            }
        }
    });
    if let Some(sel_id) = state.selected_node {
        if let Some(grid) = state.vdb_sculpt_grids.get(&sel_id) {
            ui.label(
                egui::RichText::new(format!(
                    "Active VDB Bricks: {} (voxel {:.2})",
                    grid.active_brick_count(),
                    grid.voxel_size
                ))
                .small()
                .weak(),
            );
        }
    }

    ui.add_space(4.0);
    ui.label(egui::RichText::new("Volumetric Clay Filters").small().strong());
    ui.horizontal_wrapped(|ui| {
        if ui.small_button("Smooth VDB").clicked() {
            apply_vdb_op(state, "VDB Smooth", |g| vdb_smooth_filter(g, 1));
        }
        if ui.small_button("Dilate +").clicked() {
            apply_vdb_op(state, "VDB Dilate", |g| vdb_dilate(g, vs * 0.5));
        }
        if ui.small_button("Erode -").clicked() {
            apply_vdb_op(state, "VDB Erode", |g| vdb_erode(g, vs * 0.5));
        }
        if ui.small_button("Close Gaps").clicked() {
            apply_vdb_op(state, "VDB Close Gaps", |g| vdb_close_gaps(g, vs * 0.8));
        }
        if ui.small_button("Despike").clicked() {
            apply_vdb_op(state, "VDB Despike", |g| vdb_open_despike(g, vs * 0.6));
        }
        if ui.small_button("Hollow Shell").clicked() {
            apply_vdb_op(state, "VDB Hollow Shell", |g| vdb_hollow_shell(g, (vs * 2.0).max(0.15)));
        }
        if ui.small_button("Mirror +X->-X").clicked() {
            apply_vdb_op(state, "VDB Symmetrize +X", |g| vdb_symmetrize_x(g, true));
        }
        if ui.small_button("Mirror -X->+X").clicked() {
            apply_vdb_op(state, "VDB Symmetrize -X", |g| vdb_symmetrize_x(g, false));
        }
        if ui.small_button("Mirror +Y->-Y").clicked() {
            apply_vdb_op(state, "VDB Symmetrize +Y", |g| vdb_symmetrize_axis(g, 1, true));
        }
        if ui.small_button("Mirror +Z->-Z").clicked() {
            apply_vdb_op(state, "VDB Symmetrize +Z", |g| vdb_symmetrize_axis(g, 2, true));
        }
        if ui.small_button("Slice Flat Base").clicked() {
            apply_vdb_op(state, "VDB Slice Flat Base", |g| {
                let (bmin, _) = g.world_bounds();
                vdb_crop_plane(g, Vec3::new(0.0, bmin.y + vs * 1.5, 0.0), -Vec3::Y)
            });
        }
        if ui.small_button("Bake Clay Cavity AO").clicked() {
            if let Some(sel_id) = state.selected_node {
                let old_mesh = match state.scene.nodes.get(sel_id).map(|n| &n.data) {
                    Some(NodeData::Mesh { base_mesh, .. }) => base_mesh.clone(),
                    _ => return,
                };
                let grid = state
                    .vdb_sculpt_grids
                    .entry(sel_id)
                    .or_insert_with(|| {
                        mesh_to_level_set(
                            &old_mesh,
                            LevelSetConfig {
                                voxel_size: vs,
                                half_width_voxels: 3.0,
                            },
                        )
                    })
                    .clone();
                let mut new_mesh = old_mesh.clone();
                grid.bake_cavity_clay_tint(
                    &mut new_mesh,
                    [0.86, 0.72, 0.62, 1.0],
                    [0.28, 0.18, 0.14, 1.0],
                    0.85,
                );
                let cmd = Box::new(SculptStrokeCommand {
                    node_id: sel_id,
                    brush_name: "Bake Clay Cavity AO".to_string(),
                    old_mesh,
                    new_mesh,
                });
                let _ = state.history.execute(cmd, &mut state.scene);
                state.sync_gpu_meshes();
                state.set_status_message("Baked volumetric clay cavity AO");
            }
        }
    });

    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Volumetric CSG Stamps (at Cursor / Top)")
            .small()
            .strong(),
    );
    let stamp_pos = state
        .last_sculpt_hit
        .map(|(p, _)| p)
        .unwrap_or(Vec3::new(0.0, 1.35, 0.0));
    let stamp_n = state
        .last_sculpt_hit
        .map(|(_, n)| n.normalize_or_zero())
        .filter(|n| n.length_squared() > 1e-4)
        .unwrap_or(Vec3::Y);
    let r = state.sculpt_settings.radius.clamp(0.15, 1.5);
    let blend = (vs * 2.5).max(0.1);

    ui.horizontal_wrapped(|ui| {
        if ui.small_button("+ Union Sphere").clicked() {
            apply_vdb_op(state, "VDB Smooth Union Sphere", |g| {
                let s = create_level_set_sphere(stamp_pos, r, g.voxel_size, 3.0);
                vdb_csg_boolean(g, &s, VdbBooleanOp::SmoothUnion, blend)
            });
        }
        if ui.small_button("- Carve Sphere").clicked() {
            apply_vdb_op(state, "VDB Carve Sphere", |g| {
                let s = create_level_set_sphere(stamp_pos, r, g.voxel_size, 3.0);
                vdb_csg_boolean(g, &s, VdbBooleanOp::Difference, 0.0)
            });
        }
        if ui.small_button("+ Union Box").clicked() {
            apply_vdb_op(state, "VDB Smooth Union Box", |g| {
                let b = create_level_set_box(stamp_pos, Vec3::splat(r * 0.75), g.voxel_size, 3.0);
                vdb_csg_boolean(g, &b, VdbBooleanOp::SmoothUnion, blend)
            });
        }
        if ui.small_button("- Carve Box").clicked() {
            apply_vdb_op(state, "VDB Carve Box", |g| {
                let b = create_level_set_box(stamp_pos, Vec3::splat(r * 0.75), g.voxel_size, 3.0);
                vdb_csg_boolean(g, &b, VdbBooleanOp::Difference, 0.0)
            });
        }
        if ui.small_button("+ Union Capsule").clicked() {
            apply_vdb_op(state, "VDB Smooth Union Capsule", |g| {
                let c = create_level_set_capsule(
                    stamp_pos,
                    stamp_pos + stamp_n * (r * 1.4),
                    r * 0.48,
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &c, VdbBooleanOp::SmoothUnion, blend)
            });
        }
        if ui.small_button("- Carve Capsule").clicked() {
            apply_vdb_op(state, "VDB Carve Capsule", |g| {
                let c = create_level_set_capsule(
                    stamp_pos - stamp_n * (r * 0.7),
                    stamp_pos + stamp_n * (r * 0.7),
                    r * 0.45,
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &c, VdbBooleanOp::Difference, 0.0)
            });
        }
        if ui.small_button("+ Union Torus").clicked() {
            apply_vdb_op(state, "VDB Smooth Union Torus", |g| {
                let t = create_level_set_torus(
                    stamp_pos,
                    r * 0.9,
                    (r * 0.28).max(g.voxel_size * 1.5),
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &t, VdbBooleanOp::SmoothUnion, blend)
            });
        }
        if ui.small_button("- Carve Torus").clicked() {
            apply_vdb_op(state, "VDB Carve Torus", |g| {
                let t = create_level_set_torus(
                    stamp_pos,
                    r * 0.9,
                    (r * 0.28).max(g.voxel_size * 1.5),
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &t, VdbBooleanOp::Difference, 0.0)
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use core_math::Vec3;
    use geo_kernel::openvdb::{
        create_level_set_box, create_level_set_capsule, create_level_set_sphere,
        create_level_set_torus, vdb_close_gaps, vdb_crop_plane, vdb_csg_boolean, vdb_dilate,
        vdb_erode, vdb_hollow_shell, vdb_open_despike, vdb_smooth_filter, vdb_symmetrize_axis,
        vdb_symmetrize_x, VdbBooleanOp,
    };

    #[test]
    fn test_vdb_studio_filters_and_csg_stamps() {
        let base = create_level_set_sphere(Vec3::ZERO, 1.2, 0.14, 3.0);
        let smoothed = vdb_smooth_filter(&base, 1);
        assert!(!smoothed.extract_isosurface(0.0).faces.is_empty());

        let dilated = vdb_dilate(&base, 0.07);
        let eroded = vdb_erode(&dilated, 0.07);
        assert!(!eroded.extract_isosurface(0.0).faces.is_empty());

        let stamp = create_level_set_box(Vec3::splat(0.6), Vec3::splat(0.45), 0.14, 3.0);
        let unioned = vdb_csg_boolean(&base, &stamp, VdbBooleanOp::SmoothUnion, 0.2);
        assert!(!unioned.extract_isosurface(0.0).faces.is_empty());

        let carved = vdb_csg_boolean(&base, &stamp, VdbBooleanOp::Difference, 0.0);
        assert!(!carved.extract_isosurface(0.0).faces.is_empty());

        let capsule = create_level_set_capsule(Vec3::Y * 0.8, Vec3::Y * 1.8, 0.4, 0.14, 3.0);
        let union_cap = vdb_csg_boolean(&base, &capsule, VdbBooleanOp::SmoothUnion, 0.2);
        assert!(!union_cap.extract_isosurface(0.0).faces.is_empty());

        let torus = create_level_set_torus(Vec3::Y * 1.1, 0.7, 0.22, 0.14, 3.0);
        let union_torus = vdb_csg_boolean(&base, &torus, VdbBooleanOp::SmoothUnion, 0.2);
        assert!(!union_torus.extract_isosurface(0.0).faces.is_empty());

        let shell = vdb_hollow_shell(&base, 0.35);
        assert!(!shell.extract_isosurface(0.0).faces.is_empty());

        let sym = vdb_symmetrize_x(&unioned, true);
        assert!(!sym.extract_isosurface(0.0).faces.is_empty());

        let closed = vdb_close_gaps(&base, 0.1);
        assert!(!closed.extract_isosurface(0.0).faces.is_empty());

        let opened = vdb_open_despike(&base, 0.08);
        assert!(!opened.extract_isosurface(0.0).faces.is_empty());

        let sym_y = vdb_symmetrize_axis(&unioned, 1, true);
        assert!(!sym_y.extract_isosurface(0.0).faces.is_empty());

        let cropped = vdb_crop_plane(&base, Vec3::ZERO, -Vec3::Y);
        assert!(!cropped.extract_isosurface(0.0).faces.is_empty());
    }
}
