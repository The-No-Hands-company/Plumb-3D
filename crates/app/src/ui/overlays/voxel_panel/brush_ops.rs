//! Discrete Voxel & Block Modeling Studio Window (MagicaVoxel / Goxel Style).

use graph_engine::NodeId;

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

use super::state_and_ui::{VoxelStudioState, VoxelToolMode};
use super::viewport::ensure_voxel_target;

pub(super) fn update_voxel_preview_mesh(state: &mut AppState, target_id: NodeId) {
    let mesh = state
        .voxel_studio
        .grid
        .to_greedy_mesh(state.voxel_studio.voxel_size);
    if let Some(node) = state.scene.nodes.get_mut(target_id) {
        if let graph_engine::NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            *base_mesh = mesh;
            *cached_render_mesh = None;
            state.scene.mark_dirty(target_id);
        }
    }
    state.sync_gpu_meshes();
}

pub(super) fn apply_voxel_brush(
    studio: &mut VoxelStudioState,
    center: [i32; 3],
    mode: VoxelToolMode,
) -> bool {
    if mode == VoxelToolMode::Fill {
        return flood_fill_voxels(studio, center);
    }
    let r = studio.brush_radius.clamp(0, 2);
    let col = studio.color;
    let mut changed = false;
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                let p = [center[0] + dx, center[1] + dy, center[2] + dz];
                changed |= apply_voxel_op(studio, p, col, mode);
                if studio.mirror_x && p[0] != 0 {
                    changed |= apply_voxel_op(studio, [-p[0], p[1], p[2]], col, mode);
                }
            }
        }
    }
    if mode != VoxelToolMode::Erase {
        studio.cursor = center;
    }
    changed
}

pub(super) fn flood_fill_voxels(studio: &mut VoxelStudioState, start: [i32; 3]) -> bool {
    let Some(&target_col) = studio.grid.voxels.get(&start) else {
        return false;
    };
    let new_col = studio.color;
    if target_col == new_col {
        return false;
    }
    let mut queue = std::collections::VecDeque::new();
    let mut visited = std::collections::HashSet::new();
    queue.push_back(start);
    visited.insert(start);
    let mut count = 0usize;
    while let Some(c) = queue.pop_front() {
        if count >= 4096 {
            break;
        }
        studio.grid.set_voxel(c, new_col);
        if studio.mirror_x && c[0] != 0 {
            let m = [-c[0], c[1], c[2]];
            if studio.grid.voxels.contains_key(&m) {
                studio.grid.set_voxel(m, new_col);
            }
        }
        count += 1;
        for d in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let n = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
            if !visited.contains(&n) && studio.grid.voxels.get(&n) == Some(&target_col) {
                visited.insert(n);
                queue.push_back(n);
            }
        }
    }
    studio.cursor = start;
    count > 0
}

pub(super) fn apply_voxel_op(
    studio: &mut VoxelStudioState,
    coord: [i32; 3],
    col: [u8; 4],
    mode: VoxelToolMode,
) -> bool {
    match mode {
        VoxelToolMode::Erase => studio.grid.erase_voxel(coord),
        VoxelToolMode::Paint | VoxelToolMode::Place | VoxelToolMode::Fill => {
            studio.grid.set_voxel(coord, col);
            true
        }
    }
}

pub(super) fn apply_voxel_mesh_update(state: &mut AppState) {
    let mesh = state
        .voxel_studio
        .grid
        .to_greedy_mesh(state.voxel_studio.voxel_size);
    let target_id = ensure_voxel_target(state);
    let cmd = Box::new(ReplaceNodeMeshCommand {
        label: "Voxel Greedy Mesh Edit",
        node_id: target_id,
        new_mesh: mesh,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
    }
}

pub(super) fn ray_aabb_hit(
    orig: core_math::Vec3,
    dir: core_math::Vec3,
    bmin: core_math::Vec3,
    bmax: core_math::Vec3,
) -> Option<(f32, [i32; 3])> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut hit_normal = [0i32; 3];

    for axis in 0..3 {
        let o = orig[axis];
        let d = dir[axis];
        let mn = bmin[axis];
        let mx = bmax[axis];
        if d.abs() < 1e-7 {
            if o < mn || o > mx {
                return None;
            }
            continue;
        }
        let mut t1 = (mn - o) / d;
        let mut t2 = (mx - o) / d;
        let mut n = [0i32; 3];
        n[axis] = -1;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            n[axis] = 1;
        }
        if t1 > tmin {
            tmin = t1;
            hit_normal = n;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    Some((tmin, hit_normal))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voxel_brush_symmetry_and_flood_fill() {
        let mut st = VoxelStudioState::default();
        st.mirror_x = true;
        st.brush_radius = 0;
        assert!(apply_voxel_brush(&mut st, [2, 0, 0], VoxelToolMode::Place));
        assert!(st.grid.voxels.contains_key(&[2, 0, 0]));
        assert!(st.grid.voxels.contains_key(&[-2, 0, 0]));
        st.color = [255, 0, 0, 255];
        assert!(flood_fill_voxels(&mut st, [2, 0, 0]));
        assert_eq!(st.grid.voxels.get(&[2, 0, 0]), Some(&[255, 0, 0, 255]));
    }
}
