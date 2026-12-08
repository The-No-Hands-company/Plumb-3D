use crate::mesh::MeshError;
use crate::modifiers::deform::skin::SkinBone;
use bytemuck::{Pod, Zeroable};
use core_math::{Mat4, Quat, Vec3, Vec4};
use rayon::prelude::*;

/// GPU-ready 32-byte aligned Dual Quaternion for `wgpu` storage-buffer skinning.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct GpuDualQuat {
    pub real: [f32; 4],
    pub dual: [f32; 4],
}

impl GpuDualQuat {
    /// Converts a rigid/skinning `Mat4` into a unit dual quaternion `(real, dual)`.
    #[must_use]
    pub fn from_mat4(m: Mat4) -> Self {
        let (_, rot, trans) = m.to_scale_rotation_translation();
        let real = rot.normalize();
        let t_quat = Quat::from_xyzw(trans.x, trans.y, trans.z, 0.0);
        let d = t_quat * real;
        let dual = Vec4::new(d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5);
        Self {
            real: [real.x, real.y, real.z, real.w],
            dual: [dual.x, dual.y, dual.z, dual.w],
        }
    }
}

/// Converts a slice of `SkinBone`s into GPU-ready `GpuDualQuat`s, using `rayon`
/// parallel evaluation for rigs with `>= 16` bones.
#[must_use]
pub fn build_gpu_dual_quats(bones: &[SkinBone]) -> Vec<GpuDualQuat> {
    if bones.len() >= 16 {
        return bones
            .par_iter()
            .map(|b| GpuDualQuat::from_mat4(b.current_world_matrix * b.inverse_bind_matrix))
            .collect();
    }
    bones
        .iter()
        .map(|b| GpuDualQuat::from_mat4(b.current_world_matrix * b.inverse_bind_matrix))
        .collect()
}

/// Bone/constraint node in a parallelizable rigging hierarchy DAG.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigConstraintNode {
    pub parent_index: Option<usize>,
    pub local_matrix: Mat4,
}

/// Evaluates a rigging hierarchy in topological depth levels, computing all sibling
/// bones at each depth in parallel with `rayon`.
#[must_use = "handle or propagate rig evaluation errors"]
pub fn evaluate_rig_hierarchy_levels(nodes: &[RigConstraintNode]) -> Result<Vec<Mat4>, MeshError> {
    if nodes.is_empty() {
        return Ok(Vec::new());
    }
    let n = nodes.len();
    let mut depths = vec![0_usize; n];
    let mut visited = vec![false; n];
    let mut visiting = vec![false; n];

    for i in 0..n {
        depths[i] = compute_node_depth(i, nodes, &mut depths, &mut visited, &mut visiting)?;
    }

    let max_depth = depths.iter().copied().max().unwrap_or(0);
    let mut levels: Vec<Vec<usize>> = vec![Vec::new(); max_depth + 1];
    for (idx, &d) in depths.iter().enumerate() {
        levels[d].push(idx);
    }

    let mut world = vec![Mat4::IDENTITY; n];
    for level in &levels {
        if level.len() >= 8 {
            let computed: Vec<(usize, Mat4)> = level
                .par_iter()
                .map(|&idx| {
                    let parent_mat = nodes[idx]
                        .parent_index
                        .map_or(Mat4::IDENTITY, |p| world[p]);
                    (idx, parent_mat * nodes[idx].local_matrix)
                })
                .collect();
            for (idx, mat) in computed {
                world[idx] = mat;
            }
        } else {
            for &idx in level {
                let parent_mat = nodes[idx]
                    .parent_index
                    .map_or(Mat4::IDENTITY, |p| world[p]);
                world[idx] = parent_mat * nodes[idx].local_matrix;
            }
        }
    }

    Ok(world)
}

fn compute_node_depth(
    idx: usize,
    nodes: &[RigConstraintNode],
    depths: &mut [usize],
    visited: &mut [bool],
    visiting: &mut [bool],
) -> Result<usize, MeshError> {
    if visited[idx] {
        return Ok(depths[idx]);
    }
    if visiting[idx] {
        return Err(MeshError::InvariantFailed(format!(
            "Cycle detected in rig hierarchy at bone {idx}"
        )));
    }
    visiting[idx] = true;
    let depth = match nodes[idx].parent_index {
        None => 0,
        Some(p) if p >= nodes.len() => {
            return Err(MeshError::InvariantFailed(format!(
                "Parent bone index {p} out of bounds"
            )));
        }
        Some(p) => compute_node_depth(p, nodes, depths, visited, visiting)? + 1,
    };
    visiting[idx] = false;
    visited[idx] = true;
    depths[idx] = depth;
    Ok(depth)
}

/// Analytic law-of-cosines two-bone IK solver returning `(root_delta_rot, mid_delta_rot)`.
#[must_use]
pub fn solve_two_bone_ik(
    root: Vec3,
    mid: Vec3,
    end: Vec3,
    target: Vec3,
    pole: Vec3,
) -> (Quat, Quat) {
    let upper = mid - root;
    let lower = end - mid;
    let len_a = upper.length();
    let len_b = lower.length();
    if len_a < 1e-6 || len_b < 1e-6 {
        return (Quat::IDENTITY, Quat::IDENTITY);
    }

    let to_target = target - root;
    let dist_raw = to_target.length();
    if dist_raw < 1e-6 {
        return (Quat::IDENTITY, Quat::IDENTITY);
    }

    let min_reach = (len_a - len_b).abs() + 1e-4;
    let max_reach = (len_a + len_b) - 1e-4;
    let dist = dist_raw.clamp(min_reach, max_reach.max(min_reach));

    let cos_upper =
        ((len_a * len_a + dist * dist - len_b * len_b) / (2.0 * len_a * dist)).clamp(-1.0, 1.0);
    let angle_upper = cos_upper.acos();

    let cos_knee =
        ((len_a * len_a + len_b * len_b - dist * dist) / (2.0 * len_a * len_b)).clamp(-1.0, 1.0);
    let desired_interior = cos_knee.acos();

    let target_dir = to_target / dist_raw;
    let pole_dir = (pole - root) - target_dir * (pole - root).dot(target_dir);
    let bend_axis = if pole_dir.length_squared() > 1e-8 {
        target_dir.cross(pole_dir.normalize()).normalize_or_zero()
    } else {
        upper.cross(lower).normalize_or_zero()
    };

    let desired_upper_dir = if bend_axis.length_squared() > 1e-6 {
        Quat::from_axis_angle(bend_axis, angle_upper) * target_dir
    } else {
        target_dir
    };

    let root_rot = Quat::from_rotation_arc(upper.normalize(), desired_upper_dir.normalize());
    let cur_interior = (-upper.normalize())
        .dot(lower.normalize())
        .clamp(-1.0, 1.0)
        .acos();
    let knee_delta = desired_interior - cur_interior;
    let mid_rot = if bend_axis.length_squared() > 1e-6 {
        Quat::from_axis_angle(bend_axis, knee_delta)
    } else {
        Quat::IDENTITY
    };

    (root_rot, mid_rot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_rig_hierarchy_levels_when_chain_should_accumulate_transforms() {
        let nodes = vec![
            RigConstraintNode {
                parent_index: None,
                local_matrix: Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0)),
            },
            RigConstraintNode {
                parent_index: Some(0),
                local_matrix: Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0)),
            },
            RigConstraintNode {
                parent_index: Some(1),
                local_matrix: Mat4::from_translation(Vec3::new(0.0, 0.0, 3.0)),
            },
        ];

        let world = evaluate_rig_hierarchy_levels(&nodes).expect("valid DAG should succeed");
        let tip = world[2].transform_point3(Vec3::ZERO);
        assert!((tip - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
    }

    #[test]
    fn test_build_gpu_dual_quats_when_32_bones_should_produce_normalized_real_part() {
        let bones: Vec<SkinBone> = (0..32)
            .map(|i| {
                SkinBone::new(
                    format!("bone_{i}"),
                    Mat4::IDENTITY,
                    Mat4::from_translation(Vec3::new(i as f32, 0.0, 0.0)),
                )
            })
            .collect();

        let dqs = build_gpu_dual_quats(&bones);
        assert_eq!(dqs.len(), 32);
        assert!((dqs[5].real[3] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_solve_two_bone_ik_when_reachable_target_should_rotate_root() {
        let (root_rot, _mid_rot) = solve_two_bone_ik(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(1.2, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
        );
        assert!(root_rot.angle_between(Quat::IDENTITY) > 0.01);
    }
}
