//! Crease Edge Tools (v2.7.0).
//!
//! Sets and clears `Vertex::crease_weight` values, which control sharpness
//! during Catmull-Clark subdivision. Provides auto-creasing by dihedral angle
//! and an interactive sculpt-style crease brush.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

impl Mesh {
    /// Sets `crease_weight` on all vertices near `hit_point` within `radius`.
    /// Positive `strength` sharpens; negative softens.
    pub fn apply_crease_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        falloff: BrushFalloff,
    ) -> usize {
        let r = radius.max(1e-4);
        let str = strength.clamp(-1.0, 1.0);

        let affected: Vec<(VertexKey, f32)> = self
            .vertices
            .iter()
            .filter_map(|(vk, v)| {
                let dist = (v.position - hit_point).length();
                if dist > r {
                    return None;
                }
                let t = dist / r;
                let m = 1.0 - t;
                let w = match falloff {
                    BrushFalloff::Smooth => m * m * (3.0 - 2.0 * m),
                    BrushFalloff::Linear => m,
                    BrushFalloff::Sharp => m * m * m,
                    BrushFalloff::Spherical => (1.0 - t * t).max(0.0).sqrt(),
                };
                let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                Some((vk, w * unmasked))
            })
            .collect();

        let count = affected.len();
        for (vk, w) in affected {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.crease_weight = (v.crease_weight + str * w).clamp(0.0, 1.0);
            }
        }
        count
    }

    /// Auto-creases edges whose dihedral angle exceeds `angle_degrees`.
    /// Sets `crease_weight = 1.0` on both endpoints of qualifying edges.
    pub fn auto_crease_by_angle(&mut self, angle_degrees: f32) {
        let cos_threshold = angle_degrees.to_radians().cos();

        // Collect (v_start, v_end) for every edge whose two faces diverge enough.
        // All immutable borrows resolved before the mutable write pass.
        let edge_keys: Vec<_> = self.edges.keys().collect();
        let mut to_crease: Vec<(VertexKey, VertexKey)> = Vec::new();

        for ek in edge_keys {
            let (_twin_key, face_a_opt, face_b_opt, v_start, v_end) = {
                let Some(edge) = self.edges.get(ek) else { continue };
                let Some(he) = self.half_edges.get(edge.half_edge) else { continue };
                let twin_key = he.twin;
                (twin_key, he.face, {
                    self.half_edges.get(twin_key).and_then(|tw| tw.face)
                }, he.origin, he.target)
            };

            let (Some(fak), Some(fbk)) = (face_a_opt, face_b_opt) else { continue };

            let na = self.faces.get(fak).map(|f| f.normal).unwrap_or(Vec3::Y);
            let nb = self.faces.get(fbk).map(|f| f.normal).unwrap_or(Vec3::Y);

            if na.dot(nb) < cos_threshold {
                to_crease.push((v_start, v_end));
            }
        }

        for (v_start, v_end) in to_crease {
            for vk in [v_start, v_end] {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.crease_weight = 1.0;
                }
            }
        }
    }

    /// Sets all vertex crease weights to 0.0.
    pub fn clear_all_creases(&mut self) {
        for v in self.vertices.values_mut() {
            v.crease_weight = 0.0;
        }
    }

    /// Returns `(min, max, mean)` crease weight across all vertices.
    pub fn crease_weight_stats(&self) -> (f32, f32, f32) {
        if self.vertices.is_empty() {
            return (0.0, 0.0, 0.0);
        }
        let mut min = f32::MAX;
        let mut max = f32::MIN;
        let mut sum = 0.0_f32;
        for v in self.vertices.values() {
            min = min.min(v.crease_weight);
            max = max.max(v.crease_weight);
            sum += v.crease_weight;
        }
        (min, max, sum / self.vertices.len() as f32)
    }
}

#[cfg(test)]
mod tests {
    use core_math::Vec3;
    use crate::primitives::Primitives;
    use crate::sculpt::BrushFalloff;

    #[test]
    fn test_crease_brush_increases_weight() {
        let mut mesh = Primitives::create_cube(2.0);
        let n = mesh.apply_crease_brush(Vec3::ZERO, 2.0, 1.0, BrushFalloff::Smooth);
        assert!(n > 0);
        let any_creased = mesh.vertices.values().any(|v| v.crease_weight > 0.01);
        assert!(any_creased);
    }

    #[test]
    fn test_clear_all_creases() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() {
            v.crease_weight = 1.0;
        }
        mesh.clear_all_creases();
        assert!(mesh.vertices.values().all(|v| v.crease_weight == 0.0));
    }

    #[test]
    fn test_crease_weight_stats_empty() {
        let mesh = crate::mesh::Mesh::default();
        let (mn, mx, mean) = mesh.crease_weight_stats();
        assert_eq!((mn, mx, mean), (0.0, 0.0, 0.0));
    }

    #[test]
    fn test_auto_crease_by_angle_on_cube() {
        let mut mesh = Primitives::create_cube(2.0);
        mesh.update_normals();
        // 60° threshold — cube has 90° edges so all edges should crease
        mesh.auto_crease_by_angle(60.0);
        let any_creased = mesh.vertices.values().any(|v| v.crease_weight > 0.5);
        assert!(any_creased);
    }
}
