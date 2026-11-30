//! Discrete Differential Geometry (DDG) & Keenan Crane's Geodesic Heat Method
//!
//! Provides the Cotangent-Laplacian operator $L$, lumped Voronoi mass matrix $M$,
//! the Heat Method for exact surface geodesic distances, harmonic scalar fields,
//! and Mean Curvature Flow surface smoothing.

pub mod cotangent;
pub mod geodesic;
pub mod harmonic;

pub use cotangent::{CotangentWeights, SparseSymMatrix};
pub use geodesic::{GeodesicDistanceResult, GeodesicHeatSolver};
pub use harmonic::{HarmonicFieldSolver, MeanCurvatureFlow};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cotangent_weights_and_mass() {
        let cube = Primitives::create_cube(2.0);
        let weights =
            CotangentWeights::build(&cube).expect("Should build cotangent weights on cube");

        assert_eq!(weights.idx_to_key.len(), cube.vertices.len());
        assert!(weights.total_surface_area > 23.0 && weights.total_surface_area < 25.0); // 6 * 4 = 24.0
        assert!(weights.mean_edge_length > 0.0);

        let sum_mass: f32 = weights.lumped_mass.iter().sum();
        assert!((sum_mass - weights.total_surface_area).abs() < 1e-3);
    }

    #[test]
    fn test_sparse_pcg_solver() {
        let mut mat = SparseSymMatrix::new(3);
        mat.diag[0] = 4.0;
        mat.diag[1] = 4.0;
        mat.diag[2] = 4.0;
        mat.add_off_diagonal(0, 1, -1.0);
        mat.add_off_diagonal(1, 2, -1.0);

        let b = vec![3.0, 2.0, 3.0];
        let mut x = vec![0.0; 3];
        let ok = mat.solve_pcg(&b, &mut x, 1e-6, 100);
        assert!(ok);

        let mut ax = vec![0.0; 3];
        mat.matvec(&x, &mut ax);
        for i in 0..3 {
            assert!((ax[i] - b[i]).abs() < 1e-4);
        }
    }

    #[test]
    fn test_geodesic_heat_sphere() {
        // Sphere with radius 1.0. Distance from north pole to south pole should approximate pi = 3.14159
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let weights = CotangentWeights::build(&sphere).expect("Cotangent weights on sphere");

        // Find north pole (max Y) and south pole (min Y)
        let mut north_pole = weights.idx_to_key[0];
        let mut south_pole = weights.idx_to_key[0];
        let mut max_y = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;

        for &vk in &weights.idx_to_key {
            let p = sphere.vertices[vk].position;
            if p.y > max_y {
                max_y = p.y;
                north_pole = vk;
            }
            if p.y < min_y {
                min_y = p.y;
                south_pole = vk;
            }
        }

        let result = GeodesicHeatSolver::compute_distances(&sphere, &[north_pole], 1.0)
            .expect("Geodesic heat solve should succeed");

        let south_idx = weights.key_to_idx[&south_pole];
        let south_dist = result.distances[south_idx];

        // North-to-south geodesic distance on unit sphere is pi ~ 3.14159
        assert!(
            south_dist > 2.8 && south_dist < 3.5,
            "South pole dist: {}",
            south_dist
        );
        assert!(result.min_distance < 0.05);
    }

    #[test]
    fn test_geodesic_isolines() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let weights = CotangentWeights::build(&sphere).expect("Cotangent weights on sphere");
        let source = weights.idx_to_key[0];

        let result = GeodesicHeatSolver::compute_distances(&sphere, &[source], 1.0).unwrap();
        let isolines = result.extract_isolines(&sphere, &weights, 0.5);

        assert!(!isolines.is_empty(), "Should extract geodesic isolines");
    }

    #[test]
    fn test_harmonic_scalar_field() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let weights = CotangentWeights::build(&sphere).unwrap();

        let mut pole_a = weights.idx_to_key[0];
        let mut pole_b = weights.idx_to_key[0];
        let mut max_y = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;

        for &vk in &weights.idx_to_key {
            let p = sphere.vertices[vk].position;
            if p.y > max_y {
                max_y = p.y;
                pole_a = vk;
            }
            if p.y < min_y {
                min_y = p.y;
                pole_b = vk;
            }
        }

        let field = HarmonicFieldSolver::solve(&sphere, &[pole_a], &[pole_b]).unwrap();
        assert_eq!(field.len(), sphere.vertices.len());
        assert!((field[&pole_a] - 0.0).abs() < 1e-4);
        assert!((field[&pole_b] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_mean_curvature_flow_smoothing() {
        let mut cube = Primitives::create_cube(2.0);
        let initial_pos = cube.vertices[cube.vertices.keys().next().unwrap()].position;

        MeanCurvatureFlow::smooth(&mut cube, 2, 0.05, true).expect("Smooth should succeed");
        let new_pos = cube.vertices[cube.vertices.keys().next().unwrap()].position;

        // Position should have shifted towards center to round corners
        assert_ne!(initial_pos, new_pos);
    }
}
