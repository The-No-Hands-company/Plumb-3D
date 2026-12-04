//! Harmonic Scalar Fields & Mean Curvature Flow Surface Smoothing
//!
//! Provides Dirichlet harmonic potential solving ($\Delta \phi = 0$) and
//! discrete mean curvature flow surface smoothing with volume preservation.

use super::cotangent::{CotangentWeights, SparseSymMatrix};
use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use std::collections::HashMap;

/// Harmonic Scalar Field Solver
pub struct HarmonicFieldSolver;

impl HarmonicFieldSolver {
    /// Solve Dirichlet Laplace problem $\Delta \phi = 0$ with constrained boundary sets A ($\phi = 0$) and B ($\phi = 1$)
    #[must_use = "handle or propagate the result"]
    pub fn solve(
        mesh: &Mesh,
        boundary_a: &[VertexKey],
        boundary_b: &[VertexKey],
    ) -> Result<HashMap<VertexKey, f32>, String> {
        if boundary_a.is_empty() || boundary_b.is_empty() {
            return Err("Both boundary sets A and B must contain at least one vertex".to_string());
        }

        let weights = CotangentWeights::build(mesh)?;
        let n = weights.idx_to_key.len();

        let mut fixed_vals = HashMap::new();
        for &k in boundary_a {
            if let Some(&idx) = weights.key_to_idx.get(&k) {
                fixed_vals.insert(idx, 0.0f32);
            }
        }
        for &k in boundary_b {
            if let Some(&idx) = weights.key_to_idx.get(&k) {
                fixed_vals.insert(idx, 1.0f32);
            }
        }

        if fixed_vals.is_empty() {
            return Err("Boundary vertices not found in mesh".to_string());
        }

        // Build system: -L phi = 0 with penalty constraints on fixed vertices
        let mut mat = SparseSymMatrix::new(n);
        for (&(i, j), &w) in &weights.edge_weights {
            let clamped_w = w.max(0.0);
            mat.add_off_diagonal(i, j, -clamped_w);
            mat.diag[i] += clamped_w;
            mat.diag[j] += clamped_w;
        }

        let mut rhs = vec![0.0f32; n];
        for (&idx, &val) in &fixed_vals {
            mat.diag[idx] += 1e7;
            rhs[idx] += 1e7 * val;
        }

        let mut phi = vec![0.5f32; n];
        for (&idx, &val) in &fixed_vals {
            phi[idx] = val;
        }

        mat.solve_pcg(&rhs, &mut phi, 1e-5, 300);

        let mut result = HashMap::with_capacity(n);
        for (i, &k) in weights.idx_to_key.iter().enumerate() {
            result.insert(k, phi[i].clamp(0.0, 1.0));
        }

        Ok(result)
    }
}

/// Discrete Mean Curvature Flow Surface Smoother
pub struct MeanCurvatureFlow;

impl MeanCurvatureFlow {
    /// Compute mean curvature normal vectors $H \mathbf{n}$ for each vertex
    #[must_use = "handle or propagate the result"]
    pub fn compute_mean_curvature_normals(mesh: &Mesh) -> Result<HashMap<VertexKey, Vec3>, String> {
        let weights = CotangentWeights::build(mesh)?;
        let n = weights.idx_to_key.len();
        let mut h_normals = vec![Vec3::ZERO; n];

        for (&(i, j), &w) in &weights.edge_weights {
            let clamped_w = w.max(0.0);
            let pi = weights.positions[i];
            let pj = weights.positions[j];
            let delta_ij = (pi - pj) * clamped_w;

            h_normals[i] += delta_ij;
            h_normals[j] -= delta_ij;
        }

        let mut result = HashMap::with_capacity(n);
        for i in 0..n {
            let m_i = weights.lumped_mass[i].max(1e-7);
            let normal_h = h_normals[i] / (2.0 * m_i);
            result.insert(weights.idx_to_key[i], normal_h);
        }

        Ok(result)
    }

    /// Apply iterative Mean Curvature Flow smoothing to the mesh vertices with optional volume preservation
    #[must_use = "handle or propagate the result"]
    pub fn smooth(
        mesh: &mut Mesh,
        iterations: usize,
        step_lambda: f32,
        preserve_volume: bool,
    ) -> Result<(), String> {
        if iterations == 0 || step_lambda <= 1e-6 {
            return Ok(());
        }

        let lambda = step_lambda.clamp(0.001, 0.5);

        // Calculate initial centroid and radius for volume preservation
        let mut init_centroid = Vec3::ZERO;
        let n_verts = mesh.vertices.len() as f32;
        if n_verts == 0.0 {
            return Ok(());
        }

        for (_, v) in &mesh.vertices {
            init_centroid += v.position;
        }
        init_centroid /= n_verts;

        let mut init_variance = 0.0f32;
        for (_, v) in &mesh.vertices {
            init_variance += (v.position - init_centroid).length_squared();
        }

        for _ in 0..iterations {
            let normals = Self::compute_mean_curvature_normals(mesh)?;

            for (k, v) in &mut mesh.vertices {
                if v.sculpt_mask > 0.999 {
                    continue;
                }
                if let Some(&hn) = normals.get(&k) {
                    let mask_factor = 1.0 - v.sculpt_mask.clamp(0.0, 1.0);
                    v.position -= hn * (lambda * mask_factor);
                }
            }
        }

        if preserve_volume && init_variance > 1e-6 {
            let mut new_centroid = Vec3::ZERO;
            for (_, v) in &mesh.vertices {
                new_centroid += v.position;
            }
            new_centroid /= n_verts;

            let mut new_variance = 0.0f32;
            for (_, v) in &mesh.vertices {
                new_variance += (v.position - new_centroid).length_squared();
            }

            if new_variance > 1e-6 {
                let scale = (init_variance / new_variance).sqrt();
                for (_, v) in &mut mesh.vertices {
                    v.position = new_centroid + (v.position - new_centroid) * scale;
                }
            }
        }

        mesh.update_normals();
        Ok(())
    }
}
