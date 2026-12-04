//! Discrete Cotangent-Laplacian Operator & Lumped Mass Matrix
//!
//! Evaluates discrete Laplace-Beltrami operators $L$ and lumped Voronoi/barycentric mass matrices $M$
//! on 2-manifold surface meshes using cotangent angle weights for discrete differential geometry.

use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use std::collections::HashMap;

/// Sparse Symmetric Positive-Definite Matrix with Jacobi Preconditioned Conjugate Gradient (PCG)
#[derive(Debug, Clone)]
pub struct SparseSymMatrix {
    pub dim: usize,
    pub diag: Vec<f32>,
    pub off_diag: Vec<Vec<(usize, f32)>>,
}

impl SparseSymMatrix {
    pub fn new(dim: usize) -> Self {
        Self {
            dim,
            diag: vec![0.0; dim],
            off_diag: vec![Vec::new(); dim],
        }
    }

    /// Add an entry to (i, j) and symmetrically to (j, i)
    pub fn add_off_diagonal(&mut self, i: usize, j: usize, val: f32) {
        if i == j {
            self.diag[i] += val;
        } else {
            self.off_diag[i].push((j, val));
            self.off_diag[j].push((i, val));
        }
    }

    /// Multiply matrix by vector x: y = A * x
    pub fn matvec(&self, x: &[f32], y: &mut [f32]) {
        for (i, row) in self.off_diag.iter().enumerate() {
            let mut sum = self.diag[i] * x[i];
            for &(j, val) in row {
                sum += val * x[j];
            }
            y[i] = sum;
        }
    }

    /// Solve A * x = b using Jacobi-Preconditioned Conjugate Gradient (PCG)
    pub fn solve_pcg(&self, b: &[f32], x: &mut [f32], tol: f32, max_iters: usize) -> bool {
        let n = self.dim;
        if n == 0 || b.len() != n || x.len() != n {
            return false;
        }

        let mut r = vec![0.0; n];
        let mut ax = vec![0.0; n];
        self.matvec(x, &mut ax);
        for i in 0..n {
            r[i] = b[i] - ax[i];
        }

        let r_norm: f32 = r.iter().map(|v| v * v).sum::<f32>().sqrt();
        if r_norm < tol {
            return true;
        }

        let mut z = vec![0.0; n];
        for i in 0..n {
            let d = self.diag[i].abs().max(1e-7);
            z[i] = r[i] / d;
        }

        let mut p = z.clone();
        let mut rz_old: f32 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
        let mut ap = vec![0.0; n];

        for _ in 0..max_iters {
            self.matvec(&p, &mut ap);
            let p_ap: f32 = p.iter().zip(&ap).map(|(a, b)| a * b).sum();
            if p_ap.abs() < 1e-12 {
                break;
            }

            let alpha = rz_old / p_ap;
            for i in 0..n {
                x[i] += alpha * p[i];
                r[i] -= alpha * ap[i];
            }

            let res: f32 = r.iter().map(|v| v * v).sum::<f32>().sqrt();
            if res < tol {
                return true;
            }

            for i in 0..n {
                let d = self.diag[i].abs().max(1e-7);
                z[i] = r[i] / d;
            }

            let rz_new: f32 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
            if rz_new.abs() < 1e-14 {
                break;
            }

            let beta = rz_new / rz_old;
            for i in 0..n {
                p[i] = z[i] + beta * p[i];
            }
            rz_old = rz_new;
        }

        true
    }
}

/// Cotangent and mass data computed on a mesh
#[derive(Debug, Clone)]
pub struct CotangentWeights {
    pub key_to_idx: HashMap<VertexKey, usize>,
    pub idx_to_key: Vec<VertexKey>,
    pub positions: Vec<Vec3>,
    pub lumped_mass: Vec<f32>,
    pub edge_weights: HashMap<(usize, usize), f32>,
    pub mean_edge_length: f32,
    pub total_surface_area: f32,
}

impl CotangentWeights {
    /// Compute Cotangent weights and lumped mass matrix on a polygonal Mesh (triangulating faces on the fly)
    #[must_use = "handle or propagate the result"]
    pub fn build(mesh: &Mesh) -> Result<Self, String> {
        let n_verts = mesh.vertices.len();
        if n_verts < 3 {
            return Err("Mesh requires at least 3 vertices for cotangent operator".to_string());
        }

        let mut key_to_idx = HashMap::with_capacity(n_verts);
        let mut idx_to_key = Vec::with_capacity(n_verts);
        let mut positions = Vec::with_capacity(n_verts);

        for (k, v) in &mesh.vertices {
            let idx = idx_to_key.len();
            key_to_idx.insert(k, idx);
            idx_to_key.push(k);
            positions.push(v.position);
        }

        let mut lumped_mass = vec![0.0f32; n_verts];
        let mut edge_weights: HashMap<(usize, usize), f32> = HashMap::new();
        let mut total_surface_area = 0.0f32;
        let mut edge_length_sum = 0.0f32;
        let mut edge_count = 0usize;

        for (f_key, _) in &mesh.faces {
            let v_keys = mesh.face_vertices(f_key);
            if v_keys.len() < 3 {
                continue;
            }

            let base_vk = v_keys[0];
            let base_idx = key_to_idx[&base_vk];
            let p0 = positions[base_idx];

            for i in 1..(v_keys.len() - 1) {
                let vk1 = v_keys[i];
                let vk2 = v_keys[i + 1];
                let idx1 = key_to_idx[&vk1];
                let idx2 = key_to_idx[&vk2];

                let p1 = positions[idx1];
                let p2 = positions[idx2];

                let e01 = p1 - p0;
                let e12 = p2 - p1;
                let e20 = p0 - p2;

                let cross = e01.cross(p2 - p0);
                let double_area = cross.length();
                let area = 0.5 * double_area;
                total_surface_area += area;

                let mass_share = area / 3.0;
                lumped_mass[base_idx] += mass_share;
                lumped_mass[idx1] += mass_share;
                lumped_mass[idx2] += mass_share;

                let l01 = e01.length();
                let l12 = e12.length();
                let l20 = e20.length();
                edge_length_sum += l01 + l12 + l20;
                edge_count += 3;

                let cot0 = (-(e20).dot(e01)) / double_area.max(1e-7);
                let cot1 = (-(e01).dot(e12)) / double_area.max(1e-7);
                let cot2 = (-(e12).dot(e20)) / double_area.max(1e-7);

                let add_edge_cot =
                    |weights: &mut HashMap<(usize, usize), f32>, u: usize, v: usize, cot: f32| {
                        let key = if u < v { (u, v) } else { (v, u) };
                        let entry = weights.entry(key).or_insert(0.0);
                        *entry += 0.5 * cot;
                    };

                add_edge_cot(&mut edge_weights, idx1, idx2, cot0);
                add_edge_cot(&mut edge_weights, idx2, base_idx, cot1);
                add_edge_cot(&mut edge_weights, base_idx, idx1, cot2);
            }
        }

        for m in &mut lumped_mass {
            if *m < 1e-7 {
                *m = 1e-7;
            }
        }

        let mean_edge_length = if edge_count > 0 {
            edge_length_sum / (edge_count as f32)
        } else {
            1.0
        };

        Ok(Self {
            key_to_idx,
            idx_to_key,
            positions,
            lumped_mass,
            edge_weights,
            mean_edge_length,
            total_surface_area,
        })
    }

    /// Build the standard Cotangent Laplacian matrix L: L_ij = w_ij, L_ii = -sum_j w_ij
    pub fn build_laplacian_matrix(&self) -> SparseSymMatrix {
        let n = self.idx_to_key.len();
        let mut mat = SparseSymMatrix::new(n);

        for (&(i, j), &w) in &self.edge_weights {
            let clamped_w = w.max(0.0);
            mat.add_off_diagonal(i, j, clamped_w);
            mat.diag[i] -= clamped_w;
            mat.diag[j] -= clamped_w;
        }

        mat
    }

    /// Build the heat diffusion matrix: (M - t * L)
    pub fn build_heat_matrix(&self, time_step: f32) -> SparseSymMatrix {
        let n = self.idx_to_key.len();
        let mut mat = SparseSymMatrix::new(n);

        for i in 0..n {
            mat.diag[i] = self.lumped_mass[i];
        }

        for (&(i, j), &w) in &self.edge_weights {
            let clamped_w = w.max(0.0);
            let off = -time_step * clamped_w;
            mat.add_off_diagonal(i, j, off);
            mat.diag[i] += time_step * clamped_w;
            mat.diag[j] += time_step * clamped_w;
        }

        mat
    }
}
