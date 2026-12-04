//! Keenan Crane's Geodesic Heat Method for Robust Distance Computation
//!
//! Implements exact surface geodesic distance evaluation on 2-manifold triangle meshes
//! via heat diffusion, gradient vector field normalization, and Poisson reconstruction (Crane et al. 2013).

use super::cotangent::{CotangentWeights, SparseSymMatrix};
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;

/// Result of Geodesic Distance Computation on a Mesh
#[derive(Debug, Clone)]
pub struct GeodesicDistanceResult {
    /// Geodesic distance value for each vertex in the mesh
    pub distances: Vec<f32>,
    /// Minimum calculated geodesic distance
    pub min_distance: f32,
    /// Maximum calculated geodesic distance
    pub max_distance: f32,
    /// Mean edge length of the underlying mesh
    pub mean_edge_length: f32,
    /// Diffusion time step t used for heat propagation
    pub time_step: f32,
}

impl GeodesicDistanceResult {
    /// Extract 3D line segment contour isolines at fixed distance intervals
    pub fn extract_isolines(
        &self,
        mesh: &Mesh,
        weights: &CotangentWeights,
        interval: f32,
    ) -> Vec<[Vec3; 2]> {
        if interval <= 1e-6 {
            return Vec::new();
        }

        let mut segments = Vec::new();
        let min_d = self.min_distance;
        let max_d = self.max_distance;

        let start_k = (min_d / interval).ceil() as i32;
        let end_k = (max_d / interval).floor() as i32;

        if start_k > end_k {
            return segments;
        }

        for (f_key, _) in &mesh.faces {
            let v_keys = mesh.face_vertices(f_key);
            if v_keys.len() < 3 {
                continue;
            }

            let base_idx = weights.key_to_idx[&v_keys[0]];
            for i in 1..(v_keys.len() - 1) {
                let i0 = base_idx;
                let i1 = weights.key_to_idx[&v_keys[i]];
                let i2 = weights.key_to_idx[&v_keys[i + 1]];

                let p0 = weights.positions[i0];
                let p1 = weights.positions[i1];
                let p2 = weights.positions[i2];

                let d0 = self.distances[i0];
                let d1 = self.distances[i1];
                let d2 = self.distances[i2];

                let tri_min = d0.min(d1.min(d2));
                let tri_max = d0.max(d1.max(d2));

                let k_first = (tri_min / interval).ceil() as i32;
                let k_last = (tri_max / interval).floor() as i32;

                for k in k_first..=k_last {
                    let c = k as f32 * interval;
                    let mut pts = Vec::with_capacity(2);

                    let mut interp_edge = |a_p: Vec3, b_p: Vec3, a_d: f32, b_d: f32| {
                        if (a_d <= c && c <= b_d) || (b_d <= c && c <= a_d) {
                            let denom = (b_d - a_d).abs();
                            let t = if denom > 1e-7 {
                                ((c - a_d) / (b_d - a_d)).clamp(0.0, 1.0)
                            } else {
                                0.5
                            };
                            pts.push(a_p + (b_p - a_p) * t);
                        }
                    };

                    interp_edge(p0, p1, d0, d1);
                    interp_edge(p1, p2, d1, d2);
                    interp_edge(p2, p0, d2, d0);

                    if pts.len() >= 2 {
                        segments.push([pts[0], pts[1]]);
                    }
                }
            }
        }

        segments
    }
}

/// Keenan Crane's Geodesic Heat Method Solver
pub struct GeodesicHeatSolver;

impl GeodesicHeatSolver {
    /// Compute exact surface geodesic distances from a set of source vertices on the mesh
    #[must_use = "handle or propagate the result"]
    pub fn compute_distances(
        mesh: &Mesh,
        source_keys: &[VertexKey],
        time_step_multiplier: f32,
    ) -> Result<GeodesicDistanceResult, String> {
        if source_keys.is_empty() {
            return Err("At least one source vertex must be specified".to_string());
        }

        let weights = CotangentWeights::build(mesh)?;
        let n = weights.idx_to_key.len();

        let mut source_indices = Vec::new();
        for &vk in source_keys {
            if let Some(&idx) = weights.key_to_idx.get(&vk) {
                source_indices.push(idx);
            }
        }

        if source_indices.is_empty() {
            return Err("Specified source vertices not found in mesh".to_string());
        }

        // Step 1: Heat diffusion time step t = m * h^2
        let h = weights.mean_edge_length.max(1e-4);
        let m = time_step_multiplier.clamp(0.1, 10.0);
        let t = m * h * h;

        // Step 2: Solve heat diffusion (M - t * L) u = delta_s
        let heat_mat = weights.build_heat_matrix(t);
        let mut delta_s = vec![0.0f32; n];
        for &s_idx in &source_indices {
            delta_s[s_idx] = 1.0;
        }

        let mut u = vec![0.0f32; n];
        let pcg_ok = heat_mat.solve_pcg(&delta_s, &mut u, 1e-5, 300);
        if !pcg_ok {
            return Err("Heat diffusion PCG solve did not converge".to_string());
        }

        // Ensure strictly positive temperature
        for val in &mut u {
            *val = val.abs().max(1e-12);
        }

        // Step 3 & 4: Evaluate normalized vector field X = -grad(u) / ||grad(u)|| and integrated divergence
        let mut div_x = vec![0.0f32; n];

        for (f_key, _) in &mesh.faces {
            let v_keys = mesh.face_vertices(f_key);
            if v_keys.len() < 3 {
                continue;
            }

            let base_idx = weights.key_to_idx[&v_keys[0]];
            for i in 1..(v_keys.len() - 1) {
                let i0 = base_idx;
                let i1 = weights.key_to_idx[&v_keys[i]];
                let i2 = weights.key_to_idx[&v_keys[i + 1]];

                let p0 = weights.positions[i0];
                let p1 = weights.positions[i1];
                let p2 = weights.positions[i2];

                let u0 = u[i0];
                let u1 = u[i1];
                let u2 = u[i2];

                let e01 = p1 - p0;
                let e12 = p2 - p1;
                let e20 = p0 - p2;

                let normal_cross = e01.cross(p2 - p0);
                let double_area = normal_cross.length();
                if double_area < 1e-8 {
                    continue;
                }
                let face_normal = normal_cross / double_area;

                // Gradient: grad(u) = (1 / 2A) * (n x [u0 * e12 + u1 * e20 + u2 * e01])
                let rotated_grad = face_normal.cross(e12 * u0 + e20 * u1 + e01 * u2);
                let grad_u = rotated_grad / double_area;

                let grad_len = grad_u.length();
                let x_field = if grad_len > 1e-8 {
                    -(grad_u / grad_len)
                } else {
                    Vec3::ZERO
                };

                // Integrated divergence contribution at each vertex
                // flux = 0.5 * X . (face_normal x e_opp)
                let div0 = 0.5 * x_field.dot(face_normal.cross(e12));
                let div1 = 0.5 * x_field.dot(face_normal.cross(e20));
                let div2 = 0.5 * x_field.dot(face_normal.cross(e01));

                div_x[i0] += div0;
                div_x[i1] += div1;
                div_x[i2] += div2;
            }
        }

        // Step 5: Solve Poisson equation -L phi = div(X)
        // System: A = -L + penalty on source vertices to anchor phi = 0
        let mut poisson_mat = SparseSymMatrix::new(n);
        for (&(i, j), &w) in &weights.edge_weights {
            let clamped_w = w.max(0.0);
            poisson_mat.add_off_diagonal(i, j, -clamped_w);
            poisson_mat.diag[i] += clamped_w;
            poisson_mat.diag[j] += clamped_w;
        }

        // Anchor source vertices with quadratic penalty constraint
        for &s_idx in &source_indices {
            poisson_mat.diag[s_idx] += 1e7;
            div_x[s_idx] = 0.0;
        }

        let mut phi = vec![0.0f32; n];
        poisson_mat.solve_pcg(&div_x, &mut phi, 1e-5, 400);

        // Normalize distance so minimum on source is exactly 0.0
        let min_source_phi = source_indices
            .iter()
            .map(|&idx| phi[idx])
            .fold(f32::INFINITY, f32::min);

        let mut min_distance = f32::INFINITY;
        let mut max_distance = f32::NEG_INFINITY;

        for val in &mut phi {
            *val -= min_source_phi;
            if *val < 0.0 {
                *val = 0.0;
            }
            if *val < min_distance {
                min_distance = *val;
            }
            if *val > max_distance {
                max_distance = *val;
            }
        }

        Ok(GeodesicDistanceResult {
            distances: phi,
            min_distance,
            max_distance,
            mean_edge_length: h,
            time_step: t,
        })
    }
}
