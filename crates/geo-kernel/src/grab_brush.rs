//! Grab Brush (v2.9.0).
//!
//! Moves a region of mesh vertices together as a rigid-like drag, with an
//! optional elastic pass that diffuses the displacement into neighbours for
//! a soft-body feel. This is the foundational sculpting primitive for
//! large-scale shape editing.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

fn apply_falloff(dist: f32, radius: f32, falloff: BrushFalloff) -> f32 {
    let t = 1.0 - (dist / radius).clamp(0.0, 1.0);
    match falloff {
        BrushFalloff::Smooth => t * t * (3.0 - 2.0 * t),
        BrushFalloff::Spherical => (1.0 - (1.0 - t) * (1.0 - t)).sqrt(),
        BrushFalloff::Linear => t,
        BrushFalloff::Sharp => t * t * t,
    }
}

impl Mesh {
    /// Grab: displaces all vertices within `radius` of `grab_origin` by `delta`
    /// scaled by their distance falloff. The pivot vertex (closest to origin)
    /// moves by the full `delta`; vertices at the edge of the radius do not move.
    pub fn apply_grab_brush(
        &mut self,
        grab_origin: Vec3,
        delta: Vec3,
        radius: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - grab_origin).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff);
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += delta * w;
            }
        }
        self.update_normals();
        affected
    }

    /// Elastic grab: same as grab, but after the primary displacement, runs
    /// one pass of Laplacian diffusion to blend the displacement into adjacent
    /// vertices outside the radius — producing a soft-body drag feel.
    pub fn apply_elastic_grab_brush(
        &mut self,
        grab_origin: Vec3,
        delta: Vec3,
        radius: f32,
        falloff: BrushFalloff,
        elastic_range: f32,
    ) -> usize {
        // First pass: standard grab within radius.
        let inner = self.apply_grab_brush(grab_origin, delta, radius, falloff);

        // Second pass: collect positions of inner vertices, diffuse displacement
        // into the elastic shell (radius..radius+elastic_range).
        let elastic_max = radius + elastic_range.max(0.001);

        let shell_keys: Vec<VertexKey> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - grab_origin).length();
                if d > radius && d <= elastic_max { Some(k) } else { None }
            })
            .collect();

        for vk in shell_keys {
            let (neigh_avg_disp, count) = {
                let v = match self.vertices.get(vk) { Some(v) => v, None => continue };
                let mut acc = Vec3::ZERO;
                let mut n = 0u32;
                for &hek in &v.half_edges {
                    if let Some(he) = self.half_edges.get(hek) {
                        // Check if the neighbour is an inner vertex (was moved).
                        let nb_pos = self.vertices.get(he.target).map(|nb| nb.position).unwrap_or(Vec3::ZERO);
                        let nb_orig = nb_pos; // positions already updated
                        let nd = (nb_orig - grab_origin).length();
                        if nd <= radius {
                            // Approximate: they moved by delta * falloff(nd)
                            let w = apply_falloff(nd, radius, falloff);
                            acc += delta * w;
                            n += 1;
                        }
                    }
                }
                (acc, n)
            };

            if count > 0 {
                let v_dist = {
                    let v = match self.vertices.get(vk) { Some(v) => v, None => continue };
                    (v.position - grab_origin).length()
                };
                let shell_t = 1.0 - (v_dist - radius) / elastic_range.max(0.001);
                let shell_t = shell_t.clamp(0.0, 1.0);
                let avg = neigh_avg_disp / count as f32;
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position += avg * shell_t * 0.5;
                }
            }
        }

        self.update_normals();
        inner
    }

    /// Twist grab: rotates the grab region around the grab_origin's normal,
    /// with the rotation angle scaled by falloff.
    pub fn apply_twist_grab_brush(
        &mut self,
        grab_origin: Vec3,
        axis: Vec3,
        angle: f32,
        radius: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let ax = if axis.length_squared() > 1e-10 { axis.normalize() } else { Vec3::Y };

        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - grab_origin).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = apply_falloff(dist, radius, falloff);
            let theta = angle * w;
            let (s, c) = theta.sin_cos();
            if let Some(v) = self.vertices.get_mut(vk) {
                let local = v.position - grab_origin;
                // Rodrigues rotation
                let rotated = local * c + ax.cross(local) * s + ax * ax.dot(local) * (1.0 - c);
                v.position = rotated + grab_origin;
            }
        }
        self.update_normals();
        affected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_grab_moves_vertices_in_radius() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let n = mesh.apply_grab_brush(Vec3::ZERO, Vec3::Y * 0.5, 2.0, BrushFalloff::Smooth);
        assert!(n > 0);
        let any_moved = mesh.vertices.values().any(|v| v.position.y > 0.4);
        assert!(any_moved, "grab should move vertices upward");
    }

    #[test]
    fn test_grab_does_not_move_distant_vertices() {
        let mut mesh = Primitives::create_cube(0.1); // tiny cube at origin
        // All vertices within radius=0.2; a vertex at (5,0,0) would be untouched.
        // Inject one far vertex by directly moving a vertex far away first.
        if let Some(vk) = mesh.vertices.keys().next() {
            mesh.vertices.get_mut(vk).unwrap().position = Vec3::new(5.0, 0.0, 0.0);
        }
        let n = mesh.apply_grab_brush(Vec3::ZERO, Vec3::Y, 0.2, BrushFalloff::Smooth);
        // The far vertex should not be counted.
        assert!(n < mesh.vertices.len());
    }

    #[test]
    fn test_twist_grab_rotates_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let orig_positions: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.apply_twist_grab_brush(Vec3::ZERO, Vec3::Y, 0.5, 2.0, BrushFalloff::Smooth);
        let any_moved = mesh
            .vertices
            .values()
            .zip(orig_positions.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(any_moved);
    }
}
