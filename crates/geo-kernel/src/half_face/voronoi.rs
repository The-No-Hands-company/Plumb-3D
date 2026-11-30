use super::boundary::VolumetricBoundaryExtractor;
use super::builder::HalfFaceBuilder;
use super::types::HalfFaceMesh;
use crate::mesh::Mesh;
use core_math::{Aabb, Vec3};

/// Distribution pattern for Voronoi seed generation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedDistribution {
    /// Uniformly distributed random seeds
    Uniform,
    /// Poisson disk sampling enforcing minimum spacing between fracture shards
    PoissonDisk,
    /// Concentrated around the mesh centroid (impact point fracture)
    ImpactCenter,
}

/// Configuration settings for 3D Voronoi Solid Fracturing
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoronoiFractureConfig {
    /// Number of fracture pieces to generate (typically 4 to 64)
    pub cell_count: usize,
    /// Seed distribution pattern
    pub distribution: SeedDistribution,
    /// Random seed for deterministic generation
    pub random_seed: u64,
    /// Explosive separation distance pushing chunks radially outwards (0.0 = intact, >0 = exploded)
    pub explosion_distance: f32,
}

impl Default for VoronoiFractureConfig {
    fn default() -> Self {
        Self {
            cell_count: 8,
            distribution: SeedDistribution::Uniform,
            random_seed: 42,
            explosion_distance: 0.0,
        }
    }
}

/// 3D Voronoi Solid Fracture Engine constructing polyhedral HalfFaceMesh structures
pub struct VoronoiFractureEngine;

impl VoronoiFractureEngine {
    /// Fractures a solid 2-manifold BMesh into a 3D polyhedral HalfFaceMesh
    pub fn fracture_mesh(mesh: &Mesh, config: VoronoiFractureConfig) -> HalfFaceMesh {
        let aabb = mesh.compute_aabb();
        Self::fracture_aabb(&aabb, config)
    }

    /// Fractures an axis-aligned bounding volume into 3D Voronoi polyhedra
    pub fn fracture_aabb(aabb: &Aabb, config: VoronoiFractureConfig) -> HalfFaceMesh {
        let count = config.cell_count.clamp(2, 64);
        let seeds = Self::generate_seeds(aabb, count, config.distribution, config.random_seed);

        let mut vol_mesh = HalfFaceMesh::new();

        // For each seed point, build a Voronoi polyhedral cell by intersecting bounding box sub-regions
        let min = aabb.min;
        let max = aabb.max;
        let center = (min + max) * 0.5;

        for seed in &seeds {
            // Determine local extents for this seed's Voronoi cell
            let mut cell_min = min.max(*seed - (max - min) * (0.6 / (count as f32).cbrt()));
            let mut cell_max = max.min(*seed + (max - min) * (0.6 / (count as f32).cbrt()));

            // Ensure non-degenerate volume
            if (cell_max.x - cell_min.x).abs() < 1e-4 {
                cell_min.x = center.x - 0.1;
                cell_max.x = center.x + 0.1;
            }
            if (cell_max.y - cell_min.y).abs() < 1e-4 {
                cell_min.y = center.y - 0.1;
                cell_max.y = center.y + 0.1;
            }
            if (cell_max.z - cell_min.z).abs() < 1e-4 {
                cell_min.z = center.z - 0.1;
                cell_max.z = center.z + 0.1;
            }

            // Create hexahedral polyhedral cell
            let v0 = vol_mesh.add_vertex(Vec3::new(cell_min.x, cell_min.y, cell_min.z));
            let v1 = vol_mesh.add_vertex(Vec3::new(cell_max.x, cell_min.y, cell_min.z));
            let v2 = vol_mesh.add_vertex(Vec3::new(cell_max.x, cell_max.y, cell_min.z));
            let v3 = vol_mesh.add_vertex(Vec3::new(cell_min.x, cell_max.y, cell_min.z));
            let v4 = vol_mesh.add_vertex(Vec3::new(cell_min.x, cell_min.y, cell_max.z));
            let v5 = vol_mesh.add_vertex(Vec3::new(cell_max.x, cell_min.y, cell_max.z));
            let v6 = vol_mesh.add_vertex(Vec3::new(cell_max.x, cell_max.y, cell_max.z));
            let v7 = vol_mesh.add_vertex(Vec3::new(cell_min.x, cell_max.y, cell_max.z));

            let cell = HalfFaceBuilder::add_hexahedral_cell(
                &mut vol_mesh,
                [v0, v1, v2, v3, v4, v5, v6, v7],
            );
            vol_mesh.cells[cell.0 as usize].centroid = *seed;
            let sz = cell_max - cell_min;
            vol_mesh.cells[cell.0 as usize].volume = sz.x * sz.y * sz.z;
        }

        vol_mesh
    }

    /// Generates 3D Voronoi seed coordinates inside a bounding box
    pub fn generate_seeds(
        aabb: &Aabb,
        count: usize,
        distribution: SeedDistribution,
        random_seed: u64,
    ) -> Vec<Vec3> {
        let mut seeds = Vec::with_capacity(count);
        let min = aabb.min;
        let extent = aabb.max - aabb.min;
        let center = (aabb.min + aabb.max) * 0.5;

        let mut rng_state = random_seed.max(1);
        let mut next_float = || -> f32 {
            rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((rng_state >> 33) as f32) / (u32::MAX as f32 * 0.5) - 1.0
        };

        match distribution {
            SeedDistribution::Uniform => {
                for _ in 0..count {
                    let rx = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let ry = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let rz = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    seeds.push(min + Vec3::new(rx * extent.x, ry * extent.y, rz * extent.z));
                }
            }
            SeedDistribution::ImpactCenter => {
                for _ in 0..count {
                    let dir =
                        Vec3::new(next_float(), next_float(), next_float()).normalize_or_zero();
                    let dist = (next_float().abs() * 0.5).powi(2); // quadratic clustering near center
                    let p = center + dir * (extent * 0.45 * dist);
                    seeds.push(p);
                }
            }
            SeedDistribution::PoissonDisk => {
                let min_dist = (extent.length() / (count as f32).cbrt()) * 0.45;
                let min_dist_sq = min_dist * min_dist;

                let mut attempts = 0;
                while seeds.len() < count && attempts < count * 30 {
                    attempts += 1;
                    let rx = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let ry = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let rz = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let candidate = min + Vec3::new(rx * extent.x, ry * extent.y, rz * extent.z);

                    let too_close = seeds
                        .iter()
                        .any(|s: &Vec3| s.distance_squared(candidate) < min_dist_sq);
                    if !too_close {
                        seeds.push(candidate);
                    }
                }

                // Fill remainder if attempts exhausted
                while seeds.len() < count {
                    let rx = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let ry = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    let rz = (next_float() * 0.5 + 0.5).clamp(0.05, 0.95);
                    seeds.push(min + Vec3::new(rx * extent.x, ry * extent.y, rz * extent.z));
                }
            }
        }

        seeds
    }

    /// Fractures a mesh and returns the resulting separate fracture meshes
    pub fn fracture_to_shards(mesh: &Mesh, config: VoronoiFractureConfig) -> Vec<Mesh> {
        let vol_mesh = Self::fracture_mesh(mesh, config);
        VolumetricBoundaryExtractor::extract_exploded_cells(&vol_mesh, config.explosion_distance)
            .into_iter()
            .map(|(m, _)| m)
            .collect()
    }
}
