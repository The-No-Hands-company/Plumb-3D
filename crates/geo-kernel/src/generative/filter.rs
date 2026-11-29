//! Spatial Sensitivity & Density Filter for Checkerboard Prevention.
//!
//! Evaluates linear distance convolution weighting $H_{ei} = \max(0, R_{min} - \|\mathbf{x}_e - \mathbf{x}_i\|)$
//! enforcing minimum geometric feature size and mesh-independent convergence.

use core_math::Vec3;

/// A sparse entry in the sensitivity filter kernel representing a spatial neighbor element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilterNeighbor {
    /// Neighboring element index.
    pub neighbor_index: usize,
    /// Distance weight $H_{ei} = \max(0, R_{min} - d)$.
    pub weight: f32,
}

/// Mesh-independent spatial convolution filter preventing numerical checkerboard instabilities.
#[derive(Debug, Clone)]
pub struct SpatialSensitivityFilter {
    /// List of neighbor entries for each element.
    pub neighbors: Vec<Vec<FilterNeighbor>>,
    /// Sum of weights for each element: $\sum_i H_{ei}$.
    pub weight_sums: Vec<f32>,
    /// Filter radius in millimeters ($R_{min}$).
    pub radius: f32,
}

impl SpatialSensitivityFilter {
    /// Precomputes the spatial convolution filter for a set of element centroids.
    pub fn build(centroids: &[Vec3], radius: f32) -> Self {
        let n = centroids.len();
        let r = radius.max(1e-4);
        let mut neighbors = Vec::with_capacity(n);
        let mut weight_sums = Vec::with_capacity(n);

        for e in 0..n {
            let p_e = centroids[e];
            let mut elem_neighbors = Vec::new();
            let mut sum_h = 0.0f32;

            for i in 0..n {
                let dist = (p_e - centroids[i]).length();
                if dist < r {
                    let weight = r - dist;
                    elem_neighbors.push(FilterNeighbor {
                        neighbor_index: i,
                        weight,
                    });
                    sum_h += weight;
                }
            }

            weight_sums.push(sum_h.max(1e-12));
            neighbors.push(elem_neighbors);
        }

        Self {
            neighbors,
            weight_sums,
            radius: r,
        }
    }

    /// Filters element sensitivities $\frac{\partial c}{\partial \rho_e}$ using the convolution kernel:
    /// $$\widehat{\frac{\partial c}{\partial \rho_e}} = \frac{1}{\rho_e \sum_i H_{ei}} \sum_i H_{ei} \rho_i \frac{\partial c}{\partial \rho_i}$$
    pub fn apply_sensitivity_filter(
        &self,
        densities: &[f32],
        raw_sensitivities: &[f32],
        filtered_sensitivities: &mut [f32],
    ) {
        let n = densities.len();
        for e in 0..n {
            let rho_e = densities[e].max(1e-4);
            let sum_h = self.weight_sums[e];
            let mut conv_sum = 0.0f32;

            for nb in &self.neighbors[e] {
                let i = nb.neighbor_index;
                let h_ei = nb.weight;
                let rho_i = densities[i];
                let dc_i = raw_sensitivities[i];
                conv_sum += h_ei * rho_i * dc_i;
            }

            filtered_sensitivities[e] = conv_sum / (rho_e * sum_h);
        }
    }

    /// Filters density field $\boldsymbol{\rho}$ using element volume weighting.
    pub fn apply_density_filter(
        &self,
        densities: &[f32],
        volumes: &[f32],
        filtered_densities: &mut [f32],
    ) {
        let n = densities.len();
        for e in 0..n {
            let mut num = 0.0f32;
            let mut den = 0.0f32;

            for nb in &self.neighbors[e] {
                let i = nb.neighbor_index;
                let h_ei = nb.weight;
                let v_i = volumes[i];
                let term = h_ei * v_i;
                num += term * densities[i];
                den += term;
            }

            filtered_densities[e] = if den > 1e-12 { num / den } else { densities[e] };
        }
    }
}
