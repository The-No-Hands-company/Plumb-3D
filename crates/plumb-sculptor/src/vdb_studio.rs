//! VDB Volumetric Clay Filters & Smooth Boolean Primitive Stamps for Plumb Sculptor.

use app::commands::SculptStrokeCommand;
use app::state::AppState;
use core_math::Vec3;
use geo_kernel::openvdb::{
    create_level_set_box, create_level_set_sphere, mesh_to_level_set, vdb_csg_boolean, vdb_dilate,
    vdb_erode, vdb_smooth_filter, LevelSetConfig, VdbBooleanOp, VdbGrid,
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
                let b = create_level_set_box(
                    stamp_pos - Vec3::splat(r * 0.75),
                    stamp_pos + Vec3::splat(r * 0.75),
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &b, VdbBooleanOp::SmoothUnion, blend)
            });
        }
        if ui.small_button("- Carve Box").clicked() {
            apply_vdb_op(state, "VDB Carve Box", |g| {
                let b = create_level_set_box(
                    stamp_pos - Vec3::splat(r * 0.75),
                    stamp_pos + Vec3::splat(r * 0.75),
                    g.voxel_size,
                    3.0,
                );
                vdb_csg_boolean(g, &b, VdbBooleanOp::Difference, 0.0)
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use core_math::Vec3;
    use geo_kernel::openvdb::{
        create_level_set_box, create_level_set_sphere, vdb_csg_boolean, vdb_dilate, vdb_erode,
        vdb_smooth_filter, VdbBooleanOp,
    };

    #[test]
    fn test_vdb_studio_filters_and_csg_stamps() {
        let base = create_level_set_sphere(Vec3::ZERO, 1.2, 0.14, 3.0);
        let smoothed = vdb_smooth_filter(&base, 1);
        assert!(!smoothed.extract_isosurface(0.0).faces.is_empty());

        let dilated = vdb_dilate(&base, 0.07);
        let eroded = vdb_erode(&dilated, 0.07);
        assert!(!eroded.extract_isosurface(0.0).faces.is_empty());

        let stamp = create_level_set_box(Vec3::splat(0.4), Vec3::splat(1.2), 0.14, 3.0);
        let unioned = vdb_csg_boolean(&base, &stamp, VdbBooleanOp::SmoothUnion, 0.2);
        assert!(!unioned.extract_isosurface(0.0).faces.is_empty());

        let carved = vdb_csg_boolean(&base, &stamp, VdbBooleanOp::Difference, 0.0);
        assert!(!carved.extract_isosurface(0.0).faces.is_empty());
    }
}
