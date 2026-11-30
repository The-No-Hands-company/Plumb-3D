//! Surface Dynamics (v2.16.0).
//!
//! Physics-inspired mesh deformation without a full simulation loop:
//! - **gravity_sag**: displace vertices along `axis` proportional to their
//!   distance from the top, simulating gravitational droop.
//! - **surface_tension_smooth**: iterative energy-minimising smooth that
//!   preserves volume better than plain Laplacian (Taubin-style two-pass).
//! - **bulge**: push vertices outward along their normals scaled by proximity
//!   to `center` — inflates a region like pressurised air.
//! - **wrinkle_displace**: add high-frequency noise along vertex normals,
//!   scaled by a simple LCG for deterministic results.
//! - **relax_to_sphere**: smoothly attract each vertex toward the unit sphere
//!   centred at `origin`, useful for restoring spherical reference form.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::stroke::Axis3D;

// ─── LCG PRNG (same as stroke_jitter.rs) ────────────────────────────────────

fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    (*state >> 9 | 0x3F800000) as f32 - 1.0
}

// ─── Axis helper ─────────────────────────────────────────────────────────────

fn axis_comp(v: Vec3, axis: Axis3D) -> f32 {
    match axis { Axis3D::X => v.x, Axis3D::Y => v.y, Axis3D::Z => v.z }
}

fn axis_vec(axis: Axis3D) -> Vec3 {
    match axis { Axis3D::X => Vec3::X, Axis3D::Y => Vec3::Y, Axis3D::Z => Vec3::Z }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Displace vertices downward along `axis` proportional to how far they are
    /// from the mesh's maximum extent along that axis. Models gravitational sag.
    pub fn gravity_sag(&mut self, strength: f32, axis: Axis3D) {
        let ax = axis_vec(axis);
        // Find max and min along axis.
        let max_h = self.vertices.values().map(|v| axis_comp(v.position, axis))
            .fold(f32::MIN, f32::max);
        let min_h = self.vertices.values().map(|v| axis_comp(v.position, axis))
            .fold(f32::MAX, f32::min);
        let span = (max_h - min_h).max(1e-9);

        for v in self.vertices.values_mut() {
            let h = axis_comp(v.position, axis);
            // Vertices closer to the bottom sag more.
            let t = (max_h - h) / span; // 0 at top, 1 at bottom
            let mask_resist = v.sculpt_mask;
            v.position -= ax * (t * t * strength) * (1.0 - mask_resist);
        }
        self.update_normals();
    }

    /// Two-pass Taubin smooth that preserves volume better than Laplacian alone.
    /// `lambda` shrinks (> 0), `mu` expands (< 0). Typical: lambda=0.6, mu=-0.64.
    pub fn surface_tension_smooth(&mut self, iterations: u32, lambda: f32, mu: f32) {
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        let neighbour_avg = |mesh: &Mesh, vk: VertexKey| -> Option<Vec3> {
            let v = mesh.vertices.get(vk)?;
            let hes = v.half_edges.clone();
            let mut sum = Vec3::ZERO;
            let mut count = 0;
            for hek in &hes {
                if let Some(he) = mesh.half_edges.get(*hek) {
                    if let Some(nb) = mesh.vertices.get(he.target) {
                        sum += nb.position;
                        count += 1;
                    }
                }
            }
            if count == 0 { return None; }
            let avg = sum / count as f32;
            let pos = v.position;
            Some(avg - pos)
        };

        for _ in 0..iterations {
            // Shrink pass (lambda).
            let deltas_lam: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| Some((vk, neighbour_avg(self, vk)?)))
                .collect();
            for (vk, d) in &deltas_lam {
                if let Some(v) = self.vertices.get_mut(*vk) {
                    let mask_resist = v.sculpt_mask;
                    v.position += *d * lambda * (1.0 - mask_resist);
                }
            }
            // Expand pass (mu).
            let deltas_mu: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| Some((vk, neighbour_avg(self, vk)?)))
                .collect();
            for (vk, d) in &deltas_mu {
                if let Some(v) = self.vertices.get_mut(*vk) {
                    let mask_resist = v.sculpt_mask;
                    v.position += *d * mu * (1.0 - mask_resist);
                }
            }
        }
        self.update_normals();
    }

    /// Push vertices outward along their normals, with falloff from `center`.
    /// Vertices within `radius` of `center` are displaced by up to `strength`.
    pub fn bulge(&mut self, center: Vec3, radius: f32, strength: f32) {
        let r2 = radius * radius;
        for v in self.vertices.values_mut() {
            let d2 = (v.position - center).length_squared();
            if d2 >= r2 { continue; }
            let t = 1.0 - (d2 / r2).sqrt();
            let mask_resist = v.sculpt_mask;
            v.position += v.normal * (t * strength) * (1.0 - mask_resist);
        }
        self.update_normals();
    }

    /// Add high-frequency noise displacement along vertex normals.
    /// `amplitude` controls the peak displacement; `seed` seeds the LCG.
    pub fn wrinkle_displace(&mut self, amplitude: f32, seed: u32) {
        let mut rng = seed;
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in keys {
            let noise = lcg(&mut rng) * 2.0 - 1.0; // [-1, 1]
            if let Some(v) = self.vertices.get_mut(vk) {
                let mask_resist = v.sculpt_mask;
                v.position += v.normal * (noise * amplitude) * (1.0 - mask_resist);
            }
        }
        self.update_normals();
    }

    /// Attract each vertex toward the sphere of radius `target_radius` centred at
    /// `origin`. `strength` ∈ [0, 1] controls how far along the attraction is applied.
    pub fn relax_to_sphere(&mut self, origin: Vec3, target_radius: f32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        for v in self.vertices.values_mut() {
            let dir = v.position - origin;
            let len = dir.length();
            if len < 1e-9 { continue; }
            let target = origin + dir / len * target_radius;
            let mask_resist = v.sculpt_mask;
            v.position += (target - v.position) * strength * (1.0 - mask_resist);
        }
        self.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_gravity_sag_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.gravity_sag(0.5, Axis3D::Y);
        let moved = mesh.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(moved);
    }

    #[test]
    fn test_surface_tension_smooth_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.surface_tension_smooth(2, 0.6, -0.64);
        // Mesh should still have all vertices.
        assert!(mesh.vertices.len() > 0);
    }

    #[test]
    fn test_bulge_moves_nearby_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let center = Vec3::ZERO;
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.bulge(center, 2.0, 0.5);
        let moved = mesh.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(moved);
    }

    #[test]
    fn test_wrinkle_displace_changes_mesh() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.wrinkle_displace(0.1, 42);
        let moved = mesh.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-5);
        assert!(moved);
    }

    #[test]
    fn test_relax_to_sphere_converges() {
        let mut mesh = Primitives::create_uv_sphere(2.0, 6, 6);
        // Relax toward radius 1.0.
        for _ in 0..10 {
            mesh.relax_to_sphere(Vec3::ZERO, 1.0, 0.1);
        }
        for v in mesh.vertices.values() {
            let r = (v.position - Vec3::ZERO).length();
            assert!(r < 2.0 + 1e-3); // should be moving toward 1.0, never growing
        }
    }
}
