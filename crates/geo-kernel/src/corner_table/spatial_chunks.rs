//! Spatial Grid Chunking for `CornerTable` (`v1.193.0`).
//!
//! Partitions vertices and triangles into uniform 3D spatial cells with per-cell
//! AABBs so high-poly sculpt dabs (500k–20M+ polys) only touch and recompute normals
//! for chunks intersecting the brush sphere (`O(affected)` instead of `O(V + T)`).

use core_math::{Aabb, Vec3};

/// Uniform 3D spatial chunk grid over `CornerTable` vertices and triangles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CornerSpatialGrid {
    pub bounds_min: Vec3,
    pub cell_size: Vec3,
    pub dims: [usize; 3],
    pub vert_cells: Vec<Vec<u32>>,
    pub tri_cells: Vec<Vec<u32>>,
    pub cell_bounds: Vec<Aabb>,
}

impl CornerSpatialGrid {
    /// Builds a spatial chunk grid for `positions` and active triangles `v` / `active_triangles`.
    #[must_use]
    pub fn build(positions: &[Vec3], v: &[u32], active_triangles: &[bool]) -> Self {
        if positions.is_empty() {
            return Self::default();
        }
        let mut global = Aabb::EMPTY;
        for &p in positions {
            global.extend_point(p);
        }
        let ext = (global.max - global.min).max(Vec3::splat(1e-3));
        let side = ((positions.len() as f32 / 2048.0).cbrt().ceil() as usize).clamp(4, 24);
        let dims = [side, side, side];
        let total = dims[0] * dims[1] * dims[2];
        let cell_size = Vec3::new(
            ext.x / dims[0] as f32,
            ext.y / dims[1] as f32,
            ext.z / dims[2] as f32,
        )
        .max(Vec3::splat(1e-4));

        let mut vert_cells = vec![Vec::new(); total];
        let mut tri_cells = vec![Vec::new(); total];
        let mut cell_bounds = vec![Aabb::EMPTY; total];

        for (vi, &p) in positions.iter().enumerate() {
            let ci = cell_index_for(p, global.min, cell_size, dims);
            vert_cells[ci].push(vi as u32);
            cell_bounds[ci].extend_point(p);
        }

        let tri_count = v.len() / 3;
        for t in 0..tri_count {
            if !active_triangles.get(t).copied().unwrap_or(true) {
                continue;
            }
            let i0 = v[t * 3] as usize;
            let i1 = v[t * 3 + 1] as usize;
            let i2 = v[t * 3 + 2] as usize;
            if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                continue;
            }
            let centroid = (positions[i0] + positions[i1] + positions[i2]) * (1.0 / 3.0);
            let ci = cell_index_for(centroid, global.min, cell_size, dims);
            tri_cells[ci].push(t as u32);
            cell_bounds[ci].extend_point(positions[i0]);
            cell_bounds[ci].extend_point(positions[i1]);
            cell_bounds[ci].extend_point(positions[i2]);
        }

        Self {
            bounds_min: global.min,
            cell_size,
            dims,
            vert_cells,
            tri_cells,
            cell_bounds,
        }
    }

    /// Queries all vertex indices in spatial chunks whose AABB intersects the sphere `(center, radius)`.
    #[must_use]
    pub fn query_sphere_vertices(&self, center: Vec3, radius: f32) -> Vec<u32> {
        let mut out = Vec::with_capacity(2048);
        let r2 = radius * radius;
        for (ci, aabb) in self.cell_bounds.iter().enumerate() {
            if !self.vert_cells[ci].is_empty() && aabb_intersects_sphere(aabb, center, r2) {
                out.extend_from_slice(&self.vert_cells[ci]);
            }
        }
        out
    }

    /// Queries all triangle indices in spatial chunks whose AABB intersects the sphere `(center, radius)`.
    #[must_use]
    pub fn query_sphere_triangles(&self, center: Vec3, radius: f32) -> Vec<u32> {
        let mut out = Vec::with_capacity(4096);
        let r2 = radius * radius;
        for (ci, aabb) in self.cell_bounds.iter().enumerate() {
            if !self.tri_cells[ci].is_empty() && aabb_intersects_sphere(aabb, center, r2) {
                out.extend_from_slice(&self.tri_cells[ci]);
            }
        }
        out
    }

    /// Expands cell AABBs for a set of moved vertex positions so subsequent queries stay conservative.
    pub fn expand_for_sphere_move(&mut self, center: Vec3, radius: f32, pad: f32) {
        let r2 = radius * radius;
        let pad_v = Vec3::splat(pad.max(0.0));
        for aabb in &mut self.cell_bounds {
            if aabb.min.x <= aabb.max.x && aabb_intersects_sphere(aabb, center, r2) {
                aabb.min -= pad_v;
                aabb.max += pad_v;
            }
        }
    }

    /// Incrementally inserts newly subdivided vertices `[start_v..]` and triangles `[start_t..]`
    /// into existing spatial cells without rebuilding the entire grid.
    pub fn insert_new_range(
        &mut self,
        positions: &[Vec3],
        v: &[u32],
        active_triangles: &[bool],
        start_v: usize,
        start_t: usize,
    ) {
        if self.cell_bounds.is_empty() {
            return;
        }
        for (vi, &p) in positions.iter().enumerate().skip(start_v) {
            let ci = cell_index_for(p, self.bounds_min, self.cell_size, self.dims);
            self.vert_cells[ci].push(vi as u32);
            self.cell_bounds[ci].extend_point(p);
        }
        let tri_count = v.len() / 3;
        for t in start_t..tri_count {
            if !active_triangles.get(t).copied().unwrap_or(true) {
                continue;
            }
            let i0 = v[t * 3] as usize;
            let i1 = v[t * 3 + 1] as usize;
            let i2 = v[t * 3 + 2] as usize;
            if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                continue;
            }
            let centroid = (positions[i0] + positions[i1] + positions[i2]) * (1.0 / 3.0);
            let ci = cell_index_for(centroid, self.bounds_min, self.cell_size, self.dims);
            self.tri_cells[ci].push(t as u32);
            self.cell_bounds[ci].extend_point(positions[i0]);
            self.cell_bounds[ci].extend_point(positions[i1]);
            self.cell_bounds[ci].extend_point(positions[i2]);
        }
    }
}

#[inline]
fn cell_index_for(p: Vec3, min: Vec3, cell_size: Vec3, dims: [usize; 3]) -> usize {
    let rel = p - min;
    let ix = ((rel.x / cell_size.x).floor() as isize).clamp(0, dims[0] as isize - 1) as usize;
    let iy = ((rel.y / cell_size.y).floor() as isize).clamp(0, dims[1] as isize - 1) as usize;
    let iz = ((rel.z / cell_size.z).floor() as isize).clamp(0, dims[2] as isize - 1) as usize;
    (iz * dims[1] + iy) * dims[0] + ix
}

#[inline]
fn aabb_intersects_sphere(aabb: &Aabb, center: Vec3, radius_sq: f32) -> bool {
    if aabb.min.x > aabb.max.x {
        return false;
    }
    let clamped = center.clamp(aabb.min, aabb.max);
    clamped.distance_squared(center) <= radius_sq
}
