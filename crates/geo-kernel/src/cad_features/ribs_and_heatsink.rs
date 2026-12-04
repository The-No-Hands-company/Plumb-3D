//! Structural Reinforcement Ribs, Mounting Bosses & Finned Thermal Heatsinks.

use super::piping_structural::build_hollow_tube_rings;
use super::fasteners::regular_polygon_ring;
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Parameters for generating a triangular or tip-chamfered structural gusset rib.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GussetRibParams {
    pub length: f32,
    pub height: f32,
    pub thickness: f32,
    pub tip_flat: f32,
}

impl Default for GussetRibParams {
    fn default() -> Self {
        Self {
            length: 0.6,
            height: 0.6,
            thickness: 0.08,
            tip_flat: 0.06,
        }
    }
}

/// Generates a watertight structural reinforcement rib/gusset in the XY plane.
pub fn generate_gusset_rib(params: &GussetRibParams) -> Mesh {
    let len = params.length.max(0.02);
    let h = params.height.max(0.02);
    let half_t = (params.thickness * 0.5).max(0.004);
    let tip = params.tip_flat.clamp(0.0, len.min(h) * 0.45);

    let profile_xy: Vec<(f32, f32)> = if tip > 1e-4 {
        vec![(0.0, 0.0), (len, 0.0), (len, tip), (tip, h), (0.0, h)]
    } else {
        vec![(0.0, 0.0), (len, 0.0), (0.0, h)]
    };

    let mut mesh = Mesh::new();
    let front: Vec<_> = profile_xy
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_t)))
        .collect();
    let back: Vec<_> = profile_xy
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_t)))
        .collect();
    let n = profile_xy.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a hollowed screw mounting boss with optional radial gussets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MountingBossParams {
    pub outer_radius: f32,
    pub inner_radius: f32,
    pub height: f32,
    pub num_ribs: usize,
    pub rib_thickness: f32,
    pub rib_length: f32,
}

impl Default for MountingBossParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.25,
            inner_radius: 0.10,
            height: 0.50,
            num_ribs: 4,
            rib_thickness: 0.05,
            rib_length: 0.22,
        }
    }
}

/// Generates a watertight cylindrical mounting boss with concentric pilot bore and radial ribs.
pub fn generate_mounting_boss(params: &MountingBossParams) -> Mesh {
    let r_out = params.outer_radius.max(0.02);
    let r_in = params.inner_radius.clamp(0.005, r_out * 0.8);
    let h = params.height.max(0.02);
    let segs = 24usize;
    let mut parts = vec![build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_in, segs),
        h * 0.5,
    )];

    let n_ribs = params.num_ribs.min(8);
    if n_ribs > 0 && params.rib_length > 1e-3 {
        let rib_base = generate_gusset_rib(&GussetRibParams {
            length: params.rib_length,
            height: h * 0.75,
            thickness: params.rib_thickness,
            tip_flat: params.rib_thickness * 0.5,
        });
        for i in 0..n_ribs {
            let angle = std::f32::consts::TAU * i as f32 / n_ribs as f32;
            let rot = Quat::from_axis_angle(Vec3::Y, angle);
            let mut rib = rib_base.clone();
            for v in rib.vertices.values_mut() {
                let shifted = Vec3::new(v.position.x + r_out * 0.92, v.position.y - h * 0.5, v.position.z);
                v.position = rot * shifted;
            }
            parts.push(rib);
        }
    }

    let mut out = merge_meshes(&parts);
    out.update_face_weighted_normals(true);
    out
}

/// Parameters for generating a finned thermal heatsink solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatsinkParams {
    pub base_width: f32,
    pub base_depth: f32,
    pub base_height: f32,
    pub fin_count: usize,
    pub fin_height: f32,
    pub fin_thickness: f32,
}

impl Default for HeatsinkParams {
    fn default() -> Self {
        Self {
            base_width: 1.6,
            base_depth: 1.2,
            base_height: 0.14,
            fin_count: 9,
            fin_height: 0.45,
            fin_thickness: 0.04,
        }
    }
}

/// Generates a watertight extruded finned heatsink solid.
pub fn generate_heatsink_solid(params: &HeatsinkParams) -> Mesh {
    let w = params.base_width.max(0.1);
    let d = params.base_depth.max(0.1);
    let bh = params.base_height.max(0.02);
    let n_fins = params.fin_count.clamp(2, 32);
    let fh = params.fin_height.max(0.02);
    let max_ft = (w / (n_fins as f32 * 1.35)).max(0.004);
    let ft = params.fin_thickness.clamp(0.004, max_ft);

    let hw = w * 0.5;
    let mut poly = vec![(-hw, 0.0), (hw, 0.0), (hw, bh)];
    let span = (w - ft).max(0.01);
    for i in (0..n_fins).rev() {
        let cx = if n_fins <= 1 {
            0.0
        } else {
            -span * 0.5 + span * (i as f32 / (n_fins - 1) as f32)
        };
        let x_right = (cx + ft * 0.5).min(hw);
        let x_left = (cx - ft * 0.5).max(-hw);
        poly.push((x_right, bh));
        poly.push((x_right, bh + fh));
        poly.push((x_left, bh + fh));
        poly.push((x_left, bh));
    }
    poly.push((-hw, bh));

    let half_d = d * 0.5;
    let mut mesh = Mesh::new();
    let front: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, half_d)))
        .collect();
    let back: Vec<_> = poly
        .iter()
        .map(|&(x, y)| mesh.add_vertex(Vec3::new(x, y, -half_d)))
        .collect();
    let n = poly.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[front[j], front[i], back[i], back[j]]);
    }
    let _ = mesh.add_face(&front);
    let mut back_cap = back;
    back_cap.reverse();
    let _ = mesh.add_face(&back_cap);
    mesh.update_face_weighted_normals(true);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ribs_boss_and_heatsink() {
        assert_eq!(generate_gusset_rib(&GussetRibParams::default()).face_count(), 7);
        assert!(generate_mounting_boss(&MountingBossParams::default()).face_count() > 50);
        assert!(generate_heatsink_solid(&HeatsinkParams::default()).face_count() > 20);
    }
}
