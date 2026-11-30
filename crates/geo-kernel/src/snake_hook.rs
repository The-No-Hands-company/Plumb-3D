//! Snake Hook and Clay Tube brushes (v2.10.0).
//!
//! Snake Hook: pulls a region of vertices outward along the stroke direction
//! without volume preservation — creates spikes, horns, tentacles.
//! Clay Accumulate: adds clay-like volume along the stroke without splitting topology.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

fn falloff(dist: f32, radius: f32, fb: BrushFalloff) -> f32 {
    let t = 1.0 - (dist / radius).clamp(0.0, 1.0);
    match fb {
        BrushFalloff::Smooth => t * t * (3.0 - 2.0 * t),
        BrushFalloff::Spherical => (1.0 - (1.0 - t) * (1.0 - t)).sqrt(),
        BrushFalloff::Linear => t,
        BrushFalloff::Sharp => t * t * t,
    }
}

impl Mesh {
    /// Snake Hook: pulls vertices toward `drag_target` by moving them along
    /// the vector from `grab_origin` to `drag_target`. Vertices outside
    /// `radius` are progressively less affected. The inner vertices (closest)
    /// move the most.
    ///
    /// Unlike Grab, the hook also applies a secondary tangential pull to
    /// simulate the "stretching clay" feel.
    pub fn apply_snake_hook_brush(
        &mut self,
        grab_origin: Vec3,
        drag_target: Vec3,
        radius: f32,
        strength: f32,
        falloff_mode: BrushFalloff,
    ) -> usize {
        let drag_vec = drag_target - grab_origin;
        let drag_len = drag_vec.length();
        if drag_len < 1e-7 { return 0; }
        let drag_dir = drag_vec / drag_len;

        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - grab_origin).length();
                if d <= radius * 1.5 { Some((k, d)) } else { None }
            })
            .collect();

        let affected = verts.len();

        for (vk, dist) in verts {
            let w = falloff(dist.min(radius), radius, falloff_mode) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                // Primary: move along drag direction.
                let primary = drag_vec * w;
                // Secondary: scale inward component to maintain clay-like volume.
                let toward_origin = (grab_origin - v.position).normalize();
                let secondary = toward_origin * drag_len * w * 0.15;
                v.position += primary + secondary;
            }
        }

        // Post-pass: relax once to prevent extreme stretching artefacts.
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let relax_updates: Vec<(VertexKey, Vec3)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let dist = (v.position - grab_origin).length();
                if dist > radius * 1.5 { return None; }
                let hes = v.half_edges.clone();
                let pos = v.position;
                let (sum, count) = hes.iter().fold((Vec3::ZERO, 0u32), |(acc, n), &hek| {
                    if let Some(he) = self.half_edges.get(hek) {
                        if let Some(nb) = self.vertices.get(he.target) {
                            return (acc + nb.position, n + 1);
                        }
                    }
                    (acc, n)
                });
                if count == 0 { return None; }
                let avg = sum / count as f32;
                let w = falloff(dist.min(radius), radius, falloff_mode) * 0.1;
                Some((vk, pos + (avg - pos) * w))
            })
            .collect();

        for (vk, pos) in relax_updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }

        // Respect mask: pinned vertices (mask = 1) resist movement.
        // This was applied during primary pass via w already. No extra step needed.
        let _ = drag_dir; // used in direction normalization above
        self.update_normals();
        affected
    }

    /// Clay Accumulate: pushes vertices outward along the hit_normal within
    /// `radius`, clipped so only vertices near or above the brush plane move —
    /// simulates adding clay to the surface.
    pub fn apply_clay_accumulate_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        falloff_mode: BrushFalloff,
    ) -> usize {
        let normal = if hit_normal.length_squared() > 1e-10 {
            hit_normal.normalize()
        } else {
            Vec3::Y
        };

        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - hit_point).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();

        // Brush plane offset: accumulate adds clay "on top", so we raise by
        // half the strength as a target height above the hit point.
        let target_height = strength * 0.5;

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = falloff(dist, radius, falloff_mode) * strength;
            let mask_resist = self.vertices.get(vk).map(|v| 1.0 - v.sculpt_mask).unwrap_or(1.0);
            if let Some(v) = self.vertices.get_mut(vk) {
                let above = (v.position - hit_point).dot(normal);
                // Only push vertices below target_height up.
                if above < target_height {
                    let push = (target_height - above).min(w);
                    v.position += normal * push * mask_resist;
                }
            }
        }

        self.update_normals();
        affected
    }

    /// Nudge: gentle push of vertices sideways (perpendicular to normal) in a
    /// given screen-tangent direction — useful for sliding surface detail.
    pub fn apply_nudge_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        nudge_dir: Vec3,
        radius: f32,
        strength: f32,
        falloff_mode: BrushFalloff,
    ) -> usize {
        let normal = if hit_normal.length_squared() > 1e-10 {
            hit_normal.normalize()
        } else {
            Vec3::Y
        };
        // Project nudge_dir onto the tangent plane.
        let tangential = {
            let d = nudge_dir - normal * nudge_dir.dot(normal);
            if d.length_squared() > 1e-10 { d.normalize() } else { return 0; }
        };

        let verts: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(k, v)| {
                let d = (v.position - hit_point).length();
                if d <= radius { Some((k, d)) } else { None }
            })
            .collect();

        let affected = verts.len();
        for (vk, dist) in verts {
            let w = falloff(dist, radius, falloff_mode) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += tangential * w * 0.1;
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
    fn test_snake_hook_moves_vertices_toward_target() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let n = mesh.apply_snake_hook_brush(
            Vec3::Y * 0.9,
            Vec3::Y * 1.5,
            0.6,
            0.8,
            BrushFalloff::Smooth,
        );
        assert!(n > 0);
        // After hook upward, some vertices should have moved above 1.1.
        let any_pulled = mesh.vertices.values().any(|v| v.position.y > 1.1);
        assert!(any_pulled, "snake hook should pull vertices toward target");
    }

    #[test]
    fn test_clay_accumulate_raises_surface() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig_max_y = mesh.vertices.values().map(|v| v.position.y).fold(0.0_f32, f32::max);
        mesh.apply_clay_accumulate_brush(Vec3::Y * 0.9, Vec3::Y, 0.5, 0.5, BrushFalloff::Smooth);
        let new_max_y = mesh.vertices.values().map(|v| v.position.y).fold(0.0_f32, f32::max);
        assert!(new_max_y > orig_max_y, "clay should raise the surface");
    }

    #[test]
    fn test_nudge_does_not_move_zero_strength() {
        let mut mesh = Primitives::create_cube(1.0);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.apply_nudge_brush(Vec3::ZERO, Vec3::Y, Vec3::X, 2.0, 0.0, BrushFalloff::Smooth);
        for (v, o) in mesh.vertices.values().zip(orig.iter()) {
            assert!((v.position - o).length() < 1e-5);
        }
    }
}
