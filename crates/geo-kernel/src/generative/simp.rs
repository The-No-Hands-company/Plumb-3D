//! SIMP (Solid Isotropic Material with Penalization) Topology Optimization Engine.
//!
//! Solves compliance minimization subject to volume fraction constraints,
//! computing density fields $\boldsymbol{\rho}$ through Optimality Criteria (OC) updates.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use super::config::TopologyOptimizationConfig;
use super::filter::SpatialSensitivityFilter;
use crate::fea::{FeaConfig, SupportType, TetMesh};

/// Record of a single optimization iteration step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptimizationStepRecord {
    /// Iteration step index.
    pub iteration: usize,
    /// Total structural compliance (strain energy) in Joules.
    pub compliance: f32,
    /// Current solid volume fraction $\sum \rho_e v_e / V_{total}$.
    pub volume_fraction: f32,
    /// Maximum density change $\Delta \rho_{max}$ in this step.
    pub max_density_change: f32,
}

/// Comprehensive report resulting from SIMP Topology Optimization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopologyOptimizationReport {
    /// Final pseudo-density field per tetrahedral element ($\rho_e \in [\rho_{min}, 1.0]$).
    pub element_densities: Vec<f32>,
    /// Interpolated density field per mesh node ($\rho_v \in [0.0, 1.0]$).
    pub node_densities: Vec<f32>,
    /// Initial structural compliance before optimization.
    pub initial_compliance: f32,
    /// Final structural compliance of the optimized design.
    pub final_compliance: f32,
    /// Achieved solid volume fraction.
    pub final_volume_fraction: f32,
    /// Percentage of material mass removed: $(1.0 - V_f) \times 100\%$.
    pub mass_reduction_percentage: f32,
    /// Iteration convergence history.
    pub iteration_history: Vec<OptimizationStepRecord>,
    /// Whether the optimization converged within specified tolerance.
    pub converged: bool,
}

/// SIMP Topology Optimizer.
pub struct SimpOptimizer;

impl SimpOptimizer {
    /// Executes SIMP topology optimization on a tetrahedral mesh.
    #[must_use = "handle or propagate the result"]
    pub fn optimize(
        tet_mesh: &TetMesh,
        fea_config: &FeaConfig,
        opt_config: &TopologyOptimizationConfig,
    ) -> Result<TopologyOptimizationReport, String> {
        let num_elements = tet_mesh.elements.len();
        let num_nodes = tet_mesh.nodes.len();

        if num_elements == 0 || num_nodes == 0 {
            return Err("Cannot optimize empty tetrahedral mesh".to_string());
        }

        let num_dofs = num_nodes * 3;

        // 1. Precompute element geometry: centroids, volumes, and base stiffness matrices [k_0]
        let mut volumes = Vec::with_capacity(num_elements);
        let mut centroids = Vec::with_capacity(num_elements);
        let mut base_ke = Vec::with_capacity(num_elements);
        let mut total_volume = 0.0f32;

        for elem in &tet_mesh.elements {
            let v = elem.volume(&tet_mesh.nodes);
            volumes.push(v);
            total_volume += v;
            centroids.push(elem.centroid(&tet_mesh.nodes));
            base_ke.push(elem.element_stiffness_12x12(&tet_mesh.nodes, &fea_config.material));
        }

        if total_volume <= 0.0 {
            return Err("Total tetrahedral volume is zero or degenerate".to_string());
        }

        let target_vol = total_volume * opt_config.target_volume_fraction.clamp(0.05, 0.95);

        // Identify preserve elements containing keep-in nodes
        let preserve_set: HashSet<usize> =
            opt_config.preserve_node_indices.iter().copied().collect();
        let mut is_elem_preserved = vec![false; num_elements];
        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            if elem.nodes.iter().any(|n| preserve_set.contains(n)) {
                is_elem_preserved[e] = true;
            }
        }

        // 2. Build spatial sensitivity convolution filter
        let filter = SpatialSensitivityFilter::build(&centroids, opt_config.filter_radius_mm);

        // 3. Assemble global external force vector {F}
        let mut f_global = vec![0.0f32; num_dofs];
        for load in &fea_config.loads {
            if load.node_indices.is_empty() {
                continue;
            }
            let per_node = load.force_vector_n / load.node_indices.len() as f32;
            for &idx in &load.node_indices {
                if idx < num_nodes {
                    f_global[idx * 3] += per_node.x;
                    f_global[idx * 3 + 1] += per_node.y;
                    f_global[idx * 3 + 2] += per_node.z;
                }
            }
        }

        // Ensure non-zero force vector
        let f_norm: f32 = f_global.iter().map(|&x| x * x).sum();
        if f_norm < 1e-8 {
            // Apply a default gravity load along -Z if no load specified
            for idx in 0..num_nodes {
                f_global[idx * 3 + 2] -= 100.0 / num_nodes as f32;
            }
        }

        // Identify fixed degrees of freedom from supports
        let mut fixed_dofs = vec![false; num_dofs];
        for support in &fea_config.supports {
            for &node_idx in &support.node_indices {
                if node_idx < num_nodes {
                    match support.support_type {
                        SupportType::Fixed => {
                            fixed_dofs[node_idx * 3] = true;
                            fixed_dofs[node_idx * 3 + 1] = true;
                            fixed_dofs[node_idx * 3 + 2] = true;
                        }
                        SupportType::RollerX => {
                            fixed_dofs[node_idx * 3] = true;
                        }
                        SupportType::RollerY => {
                            fixed_dofs[node_idx * 3 + 1] = true;
                        }
                        SupportType::RollerZ => {
                            fixed_dofs[node_idx * 3 + 2] = true;
                        }
                    }
                }
            }
        }

        // Ensure at least one anchor to prevent rigid body modes
        if !fixed_dofs.iter().any(|&b| b) {
            let mut min_z_node = 0;
            let mut min_z = f32::MAX;
            for (idx, p) in tet_mesh.nodes.iter().enumerate() {
                if p.z < min_z {
                    min_z = p.z;
                    min_z_node = idx;
                }
            }
            fixed_dofs[min_z_node * 3] = true;
            fixed_dofs[min_z_node * 3 + 1] = true;
            fixed_dofs[min_z_node * 3 + 2] = true;
        }

        // 4. Initialize density field: uniform target volume fraction
        let mut densities = vec![opt_config.target_volume_fraction; num_elements];
        for e in 0..num_elements {
            if is_elem_preserved[e] {
                densities[e] = 1.0;
            }
        }

        let p = opt_config.penalization_power.max(1.0);
        let e_min = opt_config.min_density.max(1e-4);
        let mut iteration_history = Vec::new();
        let mut initial_compliance = 0.0f32;
        let mut final_compliance = 0.0f32;
        let mut converged = false;

        let mut raw_sensitivities = vec![0.0f32; num_elements];
        let mut filtered_sensitivities = vec![0.0f32; num_elements];

        // 5. SIMP Optimization Iteration Loop
        for iter in 0..opt_config.max_iterations {
            // A. Solve [K(rho)]{U} = {F}
            let u_global = Self::solve_equilibrium(
                tet_mesh,
                &base_ke,
                &densities,
                p,
                e_min,
                &f_global,
                &fixed_dofs,
            )?;

            // B. Evaluate element strain energy, compliance, and raw sensitivities
            let mut total_compliance = 0.0f32;

            for (e, elem) in tet_mesh.elements.iter().enumerate() {
                let rho = densities[e];
                let rho_p = rho.powf(p);
                let e_factor = e_min + rho_p * (1.0 - e_min);

                // Extract local element displacement {u_e} (12 DOFs)
                let mut u_e = [0.0f32; 12];
                for i in 0..4 {
                    let n = elem.nodes[i];
                    u_e[i * 3] = u_global[n * 3];
                    u_e[i * 3 + 1] = u_global[n * 3 + 1];
                    u_e[i * 3 + 2] = u_global[n * 3 + 2];
                }

                // Strain energy: s_e = u_e^T * [k_0] * u_e
                let ke = &base_ke[e];
                let mut s_e = 0.0f32;
                for r in 0..12 {
                    let mut row_sum = 0.0f32;
                    for c in 0..12 {
                        row_sum += ke[r][c] * u_e[c];
                    }
                    s_e += u_e[r] * row_sum;
                }
                s_e = s_e.max(0.0);

                // Compliance contribution
                total_compliance += e_factor * s_e;

                // Sensitivity dc/drho = -p * rho^(p-1) * (1 - e_min) * s_e
                let dc_drho = -p * rho.powf((p - 1.0).max(0.0)) * (1.0 - e_min) * s_e;
                raw_sensitivities[e] = dc_drho;
            }

            if iter == 0 {
                initial_compliance = total_compliance;
            }
            final_compliance = total_compliance;

            // C. Apply spatial sensitivity convolution filter
            filter.apply_sensitivity_filter(
                &densities,
                &raw_sensitivities,
                &mut filtered_sensitivities,
            );

            // D. Optimality Criteria (OC) update with bisection search on Lagrange multiplier lambda
            let mut l1 = 1e-6f32;
            let mut l2 = 1e8f32;
            let move_limit = opt_config.move_limit.clamp(0.05, 0.5);
            let mut new_densities = vec![0.0f32; num_elements];

            for _ in 0..50 {
                let l_mid = (l1 + l2) * 0.5;
                let mut vol_sum = 0.0f32;

                for e in 0..num_elements {
                    if is_elem_preserved[e] {
                        new_densities[e] = 1.0;
                        vol_sum += volumes[e];
                        continue;
                    }

                    let rho = densities[e];
                    let dc = filtered_sensitivities[e];
                    let v = volumes[e].max(1e-6);

                    // B_e = - (dc / drho) / (lambda * v_e)
                    let be = (-dc / (l_mid * v)).max(1e-8).sqrt(); // eta = 0.5

                    let updated = rho * be;
                    let clamped = updated.clamp(
                        (rho - move_limit).max(opt_config.min_density),
                        (rho + move_limit).min(1.0),
                    );
                    new_densities[e] = clamped;
                    vol_sum += clamped * volumes[e];
                }

                if vol_sum > target_vol {
                    l1 = l_mid;
                } else {
                    l2 = l_mid;
                }

                if (l2 - l1) / (l1 + l2).max(1e-6) < 1e-4 {
                    break;
                }
            }

            // E. Compute maximum density change for convergence check
            let mut max_change = 0.0f32;
            let mut current_vol = 0.0f32;
            for e in 0..num_elements {
                let diff = (new_densities[e] - densities[e]).abs();
                if diff > max_change {
                    max_change = diff;
                }
                densities[e] = new_densities[e];
                current_vol += densities[e] * volumes[e];
            }

            let cur_vf = current_vol / total_volume;
            iteration_history.push(OptimizationStepRecord {
                iteration: iter + 1,
                compliance: total_compliance,
                volume_fraction: cur_vf,
                max_density_change: max_change,
            });

            if max_change < opt_config.convergence_tolerance && iter >= 5 {
                converged = true;
                break;
            }
        }

        // 6. Compute node-averaged densities for smooth boundary reconstruction
        let mut node_densities = vec![0.0f32; num_nodes];
        let mut node_counts = vec![0.0f32; num_nodes];

        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            let rho = densities[e];
            for &n in &elem.nodes {
                node_densities[n] += rho;
                node_counts[n] += 1.0;
            }
        }

        for n in 0..num_nodes {
            if node_counts[n] > 0.0 {
                node_densities[n] /= node_counts[n];
            }
        }

        let final_vol: f32 = densities.iter().zip(&volumes).map(|(&d, &v)| d * v).sum();
        let final_vf = final_vol / total_volume;

        Ok(TopologyOptimizationReport {
            element_densities: densities,
            node_densities,
            initial_compliance,
            final_compliance,
            final_volume_fraction: final_vf,
            mass_reduction_percentage: ((1.0 - final_vf) * 100.0).clamp(0.0, 100.0),
            iteration_history,
            converged,
        })
    }

    /// Fast iterative Preconditioned Conjugate Gradient (PCG) solver for [K(rho)]{U} = {F}.
    fn solve_equilibrium(
        tet_mesh: &TetMesh,
        base_ke: &[[[f32; 12]; 12]],
        densities: &[f32],
        p: f32,
        e_min: f32,
        f_global: &[f32],
        fixed_dofs: &[bool],
    ) -> Result<Vec<f32>, String> {
        let num_dofs = f_global.len();
        let mut diag = vec![0.0f32; num_dofs];

        // 1. Compute diagonal preconditioner entries
        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            let rho = densities[e];
            let factor = e_min + rho.powf(p) * (1.0 - e_min);
            let ke = &base_ke[e];

            for i in 0..4 {
                let n = elem.nodes[i];
                for dof in 0..3 {
                    let global_dof = n * 3 + dof;
                    let local_dof = i * 3 + dof;
                    diag[global_dof] += factor * ke[local_dof][local_dof];
                }
            }
        }

        // Apply boundary constraints on diagonal
        for d in 0..num_dofs {
            if fixed_dofs[d] || diag[d].abs() < 1e-8 {
                diag[d] = 1.0;
            }
        }

        // 2. PCG Iteration
        let mut u = vec![0.0f32; num_dofs];
        let mut r = f_global.to_vec();
        for d in 0..num_dofs {
            if fixed_dofs[d] {
                r[d] = 0.0;
            }
        }

        let mut z = vec![0.0f32; num_dofs];
        for d in 0..num_dofs {
            z[d] = r[d] / diag[d];
        }

        let mut p_vec = z.clone();
        let mut rz_old: f32 = r.iter().zip(&z).map(|(&ri, &zi)| ri * zi).sum();

        let max_cg_iters = num_dofs.clamp(50, 600);

        for _ in 0..max_cg_iters {
            if rz_old < 1e-12 {
                break;
            }

            // Compute Ap = [K] * p_vec
            let mut ap = vec![0.0f32; num_dofs];
            for (e, elem) in tet_mesh.elements.iter().enumerate() {
                let rho = densities[e];
                let factor = e_min + rho.powf(p) * (1.0 - e_min);
                let ke = &base_ke[e];

                let mut p_e = [0.0f32; 12];
                for i in 0..4 {
                    let n = elem.nodes[i];
                    p_e[i * 3] = p_vec[n * 3];
                    p_e[i * 3 + 1] = p_vec[n * 3 + 1];
                    p_e[i * 3 + 2] = p_vec[n * 3 + 2];
                }

                for r_idx in 0..12 {
                    let node_r = elem.nodes[r_idx / 3];
                    let dof_r = node_r * 3 + (r_idx % 3);
                    if fixed_dofs[dof_r] {
                        continue;
                    }
                    let mut row_sum = 0.0f32;
                    for c_idx in 0..12 {
                        row_sum += ke[r_idx][c_idx] * p_e[c_idx];
                    }
                    ap[dof_r] += factor * row_sum;
                }
            }

            for d in 0..num_dofs {
                if fixed_dofs[d] {
                    ap[d] = p_vec[d];
                }
            }

            let pap: f32 = p_vec.iter().zip(&ap).map(|(&pi, &api)| pi * api).sum();
            if pap.abs() < 1e-16 {
                break;
            }

            let alpha = rz_old / pap;
            for d in 0..num_dofs {
                u[d] += alpha * p_vec[d];
                r[d] -= alpha * ap[d];
            }

            for d in 0..num_dofs {
                z[d] = r[d] / diag[d];
            }

            let rz_new: f32 = r.iter().zip(&z).map(|(&ri, &zi)| ri * zi).sum();
            if rz_new < 1e-12 {
                break;
            }

            let beta = rz_new / rz_old;
            for d in 0..num_dofs {
                p_vec[d] = z[d] + beta * p_vec[d];
            }
            rz_old = rz_new;
        }

        Ok(u)
    }
}
