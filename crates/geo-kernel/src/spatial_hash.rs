//! Spatial Hash (v2.17.0).
//!
//! A uniform-grid spatial hash over mesh vertex positions, enabling O(k) radius
//! queries instead of the O(n) full-mesh scan that causes lag on dense meshes.
//!
//! Usage pattern for brush evaluation:
//! ```ignore
//! let sh = SpatialHash::build(&mesh, brush_radius * 0.5);
//! let candidates = sh.query_radius(brush_center, brush_radius);
//! // process only `candidates` instead of all vertices
//! ```

use core_math::Vec3;
use std::collections::HashMap;

use crate::mesh::{Mesh, VertexKey};

// ─── Cell coordinate ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Cell(i32, i32, i32);

fn to_cell(p: Vec3, inv_cell: f32) -> Cell {
    Cell(
        (p.x * inv_cell).floor() as i32,
        (p.y * inv_cell).floor() as i32,
        (p.z * inv_cell).floor() as i32,
    )
}

// ─── SpatialHash ─────────────────────────────────────────────────────────────

/// Uniform-grid spatial hash built from a mesh's vertex positions.
#[derive(Clone)]
pub struct SpatialHash {
    inv_cell: f32,
    grid: HashMap<Cell, Vec<VertexKey>>,
}

impl SpatialHash {
    /// Build from all vertices in `mesh` with the given `cell_size`.
    /// A good default is `cell_size = brush_radius * 0.5`.
    pub fn build(mesh: &Mesh, cell_size: f32) -> Self {
        let cell_size = cell_size.max(1e-6);
        let inv_cell = 1.0 / cell_size;
        let mut grid: HashMap<Cell, Vec<VertexKey>> = HashMap::new();
        for (vk, v) in mesh.vertices.iter() {
            grid.entry(to_cell(v.position, inv_cell))
                .or_default()
                .push(vk);
        }
        Self { inv_cell, grid }
    }

    /// Return all vertex keys whose position is within `radius` of `center`.
    pub fn query_radius(&self, center: Vec3, radius: f32) -> Vec<VertexKey> {
        let steps = (radius * self.inv_cell).ceil() as i32 + 1;
        let base = to_cell(center, self.inv_cell);
        let mut result = Vec::new();
        for dx in -steps..=steps {
            for dy in -steps..=steps {
                for dz in -steps..=steps {
                    let cell = Cell(base.0 + dx, base.1 + dy, base.2 + dz);
                    if let Some(keys) = self.grid.get(&cell) {
                        result.extend(keys.iter().copied());
                    }
                }
            }
        }
        // Filter to exact sphere (the grid gives a bounding box).
        // We don't have vertex positions here — caller must re-filter.
        // For a pure-key result without positions, return the box candidates;
        // callers check distance themselves (still much cheaper than O(n)).
        result
    }

    /// Return the nearest vertex key to `point`, or `None` if the hash is empty.
    #[must_use]
    pub fn nearest(&self, mesh: &Mesh, point: Vec3, search_radius: f32) -> Option<VertexKey> {
        let candidates = self.query_radius(point, search_radius);
        candidates.into_iter().min_by(|&a, &b| {
            let da = mesh.vertices.get(a).map(|v| (v.position - point).length_squared()).unwrap_or(f32::MAX);
            let db = mesh.vertices.get(b).map(|v| (v.position - point).length_squared()).unwrap_or(f32::MAX);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// Total number of cells occupied.
    pub fn cell_count(&self) -> usize { self.grid.len() }

    /// Total number of vertex entries stored (equals vertex count if no duplicates).
    pub fn entry_count(&self) -> usize { self.grid.values().map(|v| v.len()).sum() }
}

// ─── Mesh extension ──────────────────────────────────────────────────────────

impl Mesh {
    /// Build a spatial hash from this mesh with the given cell size.
    pub fn spatial_hash(&self, cell_size: f32) -> SpatialHash {
        SpatialHash::build(self, cell_size)
    }

    /// Return vertex keys within `radius` of `center` using a freshly-built
    /// spatial hash. For repeated queries (e.g., across a stroke) prefer
    /// building the hash once with `spatial_hash()` and reusing it.
    pub fn vertices_in_radius(&self, center: Vec3, radius: f32) -> Vec<VertexKey> {
        let sh = SpatialHash::build(self, radius * 0.5);
        let r2 = radius * radius;
        sh.query_radius(center, radius)
            .into_iter()
            .filter(|&vk| {
                self.vertices.get(vk)
                    .map(|v| (v.position - center).length_squared() <= r2)
                    .unwrap_or(false)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_spatial_hash_build() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let sh = SpatialHash::build(&mesh, 0.3);
        assert_eq!(sh.entry_count(), mesh.vertices.len());
    }

    #[test]
    fn test_query_radius_finds_nearby() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let sh = SpatialHash::build(&mesh, 0.3);
        // Top of sphere is around (0, 1, 0).
        let center = Vec3::new(0.0, 1.0, 0.0);
        let found = sh.query_radius(center, 0.4);
        assert!(!found.is_empty(), "should find vertices near sphere top");
    }

    #[test]
    fn test_query_radius_excludes_far() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let sh = SpatialHash::build(&mesh, 0.3);
        // Far away from mesh.
        let found = sh.query_radius(Vec3::new(100.0, 100.0, 100.0), 0.1);
        assert!(found.is_empty(), "should find nothing 100 units away");
    }

    #[test]
    fn test_vertices_in_radius() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let verts = mesh.vertices_in_radius(Vec3::ZERO, 1.1);
        // All sphere vertices are within radius 1.1 of the origin.
        assert_eq!(verts.len(), mesh.vertices.len());
    }

    #[test]
    fn test_nearest() {
        let mesh = Primitives::create_cube(2.0);
        let sh = SpatialHash::build(&mesh, 0.5);
        // Cube vertices are at ±1 on each axis. Nearest to (1,1,1) should be close.
        let near = sh.nearest(&mesh, Vec3::new(1.0, 1.0, 1.0), 2.0);
        assert!(near.is_some());
    }
}
