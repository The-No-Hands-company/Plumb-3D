//! Polypaint Curvature & Cavity Color Baker (v2.31.0).
//!
//! Evaluates discrete vertex curvature / cavity energy across 1-ring neighborhoods
//! and bakes a 3-stop gradient (Cavity -> Base -> Ridge) directly into vertex
//! polypaint `color` RGBA, respecting `sculpt_mask`.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

#[derive(Clone, Debug)]
pub struct PolypaintCurvatureSettings {
    /// Sensitivity multiplier for curvature-to-gradient mapping.
    pub contrast: f32,
    /// Color baked into concave crevices.
    pub cavity_color: [f32; 4],
    /// Neutral base clay color.
    pub base_color: [f32; 4],
    /// Highlight color baked onto convex ridges.
    pub ridge_color: [f32; 4],
}

impl Default for PolypaintCurvatureSettings {
    fn default() -> Self {
        Self {
            contrast: 2.5,
            cavity_color: [0.18, 0.12, 0.10, 1.0],
            base_color: [0.68, 0.62, 0.58, 1.0],
            ridge_color: [0.95, 0.90, 0.84, 1.0],
        }
    }
}

fn lerp_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

impl Mesh {
    /// Bakes discrete curvature (cavity/ridge) into vertex `color` RGBA.
    /// Returns the number of vertices painted.
    pub fn bake_polypaint_from_curvature(
        &mut self,
        settings: &PolypaintCurvatureSettings,
    ) -> usize {
        self.update_normals();
        if self.vertices.is_empty() {
            return 0;
        }

        let mut neighbors: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
        for (_, he) in &self.half_edges {
            neighbors.entry(he.origin).or_default().push(he.target);
        }

        let vkeys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut colors: Vec<(VertexKey, [f32; 4])> = Vec::with_capacity(vkeys.len());

        for vk in vkeys {
            let Some(v) = self.vertices.get(vk) else {
                continue;
            };
            let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if unmasked < 1e-4 {
                continue;
            }
            let Some(nbrs) = neighbors.get(&vk) else {
                continue;
            };
            if nbrs.is_empty() {
                continue;
            }

            let mut avg = Vec3::ZERO;
            let mut cnt = 0usize;
            for &nvk in nbrs {
                if let Some(nv) = self.vertices.get(nvk) {
                    avg += nv.position;
                    cnt += 1;
                }
            }
            if cnt == 0 {
                continue;
            }
            avg /= cnt as f32;

            // Positive = convex ridge, negative = concave cavity.
            let curv = (v.position - avg).dot(v.normal) * settings.contrast;
            let target_col = if curv >= 0.0 {
                lerp_rgba(settings.base_color, settings.ridge_color, curv)
            } else {
                lerp_rgba(settings.base_color, settings.cavity_color, -curv)
            };
            let blended = lerp_rgba(v.color, target_col, unmasked);
            colors.push((vk, blended));
        }

        let painted = colors.len();
        for (vk, col) in colors {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.color = col;
            }
        }
        painted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_polypaint_from_curvature_paints_cube() {
        let mut cube = Primitives::create_cube(2.0);
        let painted = cube.bake_polypaint_from_curvature(&PolypaintCurvatureSettings::default());
        assert_eq!(painted, 8);
        for (_, v) in &cube.vertices {
            assert!(v.color[0] > 0.68);
        }
    }
}
