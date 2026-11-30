//! Height Map Export & Import (v2.14.0).
//!
//! Convert a Mesh to/from a 2-D greyscale height map:
//! - **to_height_map**: project vertices onto a grid along a chosen axis and
//!   record the per-cell maximum height; normalises the result to [0, 1].
//! - **apply_height_map**: displace each vertex along `axis` by the bilinearly
//!   interpolated height value from the map, scaled by `amplitude`.
//! - **HeightMapData**: the portable data container (can be passed to the HUD).

use core_math::Vec3;

use crate::mesh::Mesh;
use crate::stroke::Axis3D;

// ─── Data ────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct HeightMapData {
    /// Normalised [0, 1] height values, row-major (u across, v down).
    pub data: Vec<f32>,
    pub width: usize,
    pub height: usize,
    /// Original un-normalised minimum height.
    pub min_height: f32,
    /// Original un-normalised maximum height.
    pub max_height: f32,
}

impl HeightMapData {
    /// Bilinear sample at fractional coordinates (u, v) ∈ [0, 1].
    pub fn sample(&self, u: f32, v: f32) -> f32 {
        if self.data.is_empty() { return 0.0; }
        let uf = u.clamp(0.0, 1.0) * (self.width - 1) as f32;
        let vf = v.clamp(0.0, 1.0) * (self.height - 1) as f32;
        let x0 = uf.floor() as usize;
        let y0 = vf.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = uf.fract();
        let ty = vf.fract();

        let idx = |x: usize, y: usize| y * self.width + x;
        let v00 = self.data[idx(x0, y0)];
        let v10 = self.data[idx(x1, y0)];
        let v01 = self.data[idx(x0, y1)];
        let v11 = self.data[idx(x1, y1)];
        let top = v00 + (v10 - v00) * tx;
        let bot = v01 + (v11 - v01) * tx;
        top + (bot - top) * ty
    }
}

// ─── Axis helpers ─────────────────────────────────────────────────────────────

fn axis_components(pos: Vec3, axis: Axis3D) -> (f32, f32, f32) {
    match axis {
        Axis3D::X => (pos.y, pos.z, pos.x),
        Axis3D::Y => (pos.x, pos.z, pos.y),
        Axis3D::Z => (pos.x, pos.y, pos.z),
    }
}

fn axis_vec(axis: Axis3D) -> Vec3 {
    match axis {
        Axis3D::X => Vec3::X,
        Axis3D::Y => Vec3::Y,
        Axis3D::Z => Vec3::Z,
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Project all vertices onto a 2-D grid of `resolution × resolution` cells
    /// along the given `axis` (the axis is treated as the height direction).
    /// Returns a normalised [0, 1] height map.
    pub fn to_height_map(&self, axis: Axis3D, resolution: usize) -> HeightMapData {
        let res = resolution.max(2).min(1024);
        let total = res * res;
        let mut grid_max = vec![f32::NEG_INFINITY; total];
        let mut grid_min_u = f32::MAX;
        let mut grid_max_u = f32::MIN;
        let mut grid_min_v = f32::MAX;
        let mut grid_max_v = f32::MIN;

        // First pass: find AABB in the two non-axis dimensions.
        for v in self.vertices.values() {
            let (u, v_coord, _h) = axis_components(v.position, axis);
            grid_min_u = grid_min_u.min(u);
            grid_max_u = grid_max_u.max(u);
            grid_min_v = grid_min_v.min(v_coord);
            grid_max_v = grid_max_v.max(v_coord);
        }
        let span_u = (grid_max_u - grid_min_u).max(1e-7);
        let span_v = (grid_max_v - grid_min_v).max(1e-7);

        // Second pass: fill grid with max height per cell.
        for v in self.vertices.values() {
            let (u, v_coord, h) = axis_components(v.position, axis);
            let gu = ((u - grid_min_u) / span_u * (res - 1) as f32).round() as usize;
            let gv = ((v_coord - grid_min_v) / span_v * (res - 1) as f32).round() as usize;
            let gu = gu.min(res - 1);
            let gv = gv.min(res - 1);
            let cell = gv * res + gu;
            if h > grid_max[cell] { grid_max[cell] = h; }
        }

        // Replace -infinity cells (not hit) with global min.
        let valid_min = grid_max.iter().cloned().filter(|&x| x.is_finite()).fold(f32::MAX, f32::min);
        let valid_max = grid_max.iter().cloned().filter(|&x| x.is_finite()).fold(f32::MIN, f32::max);
        for cell in &mut grid_max {
            if !cell.is_finite() { *cell = valid_min; }
        }

        let range = (valid_max - valid_min).max(1e-7);
        let normalised: Vec<f32> = grid_max.iter().map(|&h| (h - valid_min) / range).collect();

        HeightMapData {
            data: normalised,
            width: res,
            height: res,
            min_height: valid_min,
            max_height: valid_max,
        }
    }

    /// Displace each vertex along `axis` by the bilinearly sampled value from
    /// `map`, scaled by `amplitude`. The UV coordinates for sampling are
    /// derived from the two non-axis components of the vertex position, normalised
    /// to the mesh's own AABB.
    pub fn apply_height_map(&mut self, map: &HeightMapData, amplitude: f32, axis: Axis3D) {
        let ax = axis_vec(axis);

        // Collect AABB for the two planar components.
        let mut min_u = f32::MAX;
        let mut max_u = f32::MIN;
        let mut min_v = f32::MAX;
        let mut max_v = f32::MIN;
        for v in self.vertices.values() {
            let (u, vc, _) = axis_components(v.position, axis);
            min_u = min_u.min(u);
            max_u = max_u.max(u);
            min_v = min_v.min(vc);
            max_v = max_v.max(vc);
        }
        let span_u = (max_u - min_u).max(1e-7);
        let span_v = (max_v - min_v).max(1e-7);

        for v in self.vertices.values_mut() {
            let (u, vc, _) = axis_components(v.position, axis);
            let nu = (u - min_u) / span_u;
            let nv = (vc - min_v) / span_v;
            let h = map.sample(nu, nv);
            let mask_resist = v.sculpt_mask;
            v.position += ax * h * amplitude * (1.0 - mask_resist);
        }
        self.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_to_height_map_dimensions() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let hm = mesh.to_height_map(Axis3D::Y, 32);
        assert_eq!(hm.data.len(), 32 * 32);
        assert_eq!(hm.width, 32);
        assert_eq!(hm.height, 32);
    }

    #[test]
    fn test_height_map_values_in_range() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let hm = mesh.to_height_map(Axis3D::Y, 16);
        for &v in &hm.data {
            assert!(v >= 0.0 && v <= 1.0 + 1e-5, "out of range: {}", v);
        }
    }

    #[test]
    fn test_apply_height_map_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let hm = mesh.to_height_map(Axis3D::Y, 16);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.apply_height_map(&hm, 0.5, Axis3D::Y);
        let moved = mesh.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(moved, "apply_height_map should move some vertices");
    }

    #[test]
    fn test_height_map_sample_corners() {
        let hm = HeightMapData {
            data: vec![0.0, 1.0, 0.5, 0.25],
            width: 2,
            height: 2,
            min_height: 0.0,
            max_height: 1.0,
        };
        assert!((hm.sample(0.0, 0.0) - 0.0).abs() < 1e-5);
        assert!((hm.sample(1.0, 0.0) - 1.0).abs() < 1e-5);
    }
}
