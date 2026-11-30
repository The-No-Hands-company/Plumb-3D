//! UV Island Masking (v2.15.0).
//!
//! Set `sculpt_mask` based on a vertex's UV coordinates:
//! - **mask_by_uv_region**: mask vertices whose UV falls inside [u0,v0]×[u1,v1].
//! - **mask_outside_uv_region**: inverse of mask_by_uv_region.
//! - **mask_uv_stretch**: mask proportional to estimated UV stretch (distortion).
//! - **mask_uv_seams**: mask vertices that lie on UV seam edges.

use crate::mesh::{Mesh, VertexKey};

impl Mesh {
    /// Set `sculpt_mask = strength` for all vertices whose UV coordinate lies
    /// inside the rectangle [u0, u1] × [v0, v1]. Vertices outside are unchanged.
    pub fn mask_by_uv_region(
        &mut self,
        u0: f32, v0: f32,
        u1: f32, v1: f32,
        strength: f32,
    ) -> usize {
        let (ul, ur) = (u0.min(u1), u0.max(u1));
        let (vl, vr) = (v0.min(v1), v0.max(v1));
        let strength = strength.clamp(0.0, 1.0);
        let mut count = 0;
        for v in self.vertices.values_mut() {
            let u = v.uv.x;
            let vv = v.uv.y;
            if u >= ul && u <= ur && vv >= vl && vv <= vr {
                v.sculpt_mask = strength;
                count += 1;
            }
        }
        count
    }

    /// Set `sculpt_mask = strength` for all vertices whose UV lies OUTSIDE the
    /// rectangle [u0, u1] × [v0, v1]. Vertices inside are unchanged.
    pub fn mask_outside_uv_region(
        &mut self,
        u0: f32, v0: f32,
        u1: f32, v1: f32,
        strength: f32,
    ) -> usize {
        let (ul, ur) = (u0.min(u1), u0.max(u1));
        let (vl, vr) = (v0.min(v1), v0.max(v1));
        let strength = strength.clamp(0.0, 1.0);
        let mut count = 0;
        for v in self.vertices.values_mut() {
            let u = v.uv.x;
            let vv = v.uv.y;
            if u < ul || u > ur || vv < vl || vv > vr {
                v.sculpt_mask = strength;
                count += 1;
            }
        }
        count
    }

    /// Estimate UV stretch at each vertex (ratio of 3D edge length to UV edge
    /// length) and set `sculpt_mask` proportional to the stretch factor times
    /// `strength`. Regions with high UV distortion get stronger masks.
    pub fn mask_uv_stretch(&mut self, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        // Collect per-vertex max stretch ratio (immutable pass).
        let stretches: Vec<(VertexKey, f32)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let pos = v.position;
                let uv = v.uv;
                let hes = v.half_edges.clone();
                let mut max_stretch = 0.0_f32;
                for hek in hes {
                    let Some(he) = self.half_edges.get(hek) else { continue };
                    let Some(nb) = self.vertices.get(he.target) else { continue };
                    let d3d = (nb.position - pos).length();
                    let duv = {
                        let du = nb.uv.x - uv.x;
                        let dv = nb.uv.y - uv.y;
                        (du * du + dv * dv).sqrt()
                    };
                    if duv > 1e-9 {
                        max_stretch = max_stretch.max(d3d / duv);
                    }
                }
                Some((vk, max_stretch))
            })
            .collect();

        // Normalise and apply.
        let max_s = stretches.iter().map(|(_, s)| *s).fold(0.0_f32, f32::max);
        if max_s < 1e-9 { return; }
        for (vk, s) in stretches {
            let mask = (s / max_s) * strength;
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = mask.clamp(0.0, 1.0);
            }
        }
    }

    /// Set `sculpt_mask = strength` for vertices adjacent to UV seam edges
    /// (edges marked `is_seam`).
    pub fn mask_uv_seams(&mut self, strength: f32) -> usize {
        let strength = strength.clamp(0.0, 1.0);
        // Collect seam vertex keys (immutable pass).
        let seam_verts: std::collections::HashSet<VertexKey> = self
            .edges
            .values()
            .filter(|e| e.is_seam)
            .filter_map(|e| {
                let he = self.half_edges.get(e.half_edge)?;
                Some([he.origin, he.target])
            })
            .flatten()
            .collect();
        let count = seam_verts.len();
        for vk in seam_verts {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = strength;
            }
        }
        count
    }

    /// Clamp all `sculpt_mask` values to [0, 1] (safety normalise pass).
    pub fn clamp_sculpt_masks(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = v.sculpt_mask.clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::primitives::Primitives;

    #[test]
    fn test_mask_by_uv_region_hits_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        // Assign UV coords to cover [0,1]×[0,1].
        let count = mesh.vertices.len();
        for (i, v) in mesh.vertices.values_mut().enumerate() {
            v.uv = core_math::Vec2::new(i as f32 / count as f32, 0.3);
        }
        let masked = mesh.mask_by_uv_region(0.0, 0.0, 0.5, 1.0, 1.0);
        assert!(masked > 0 && masked < count);
    }

    #[test]
    fn test_mask_outside_uv_region_is_inverse() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let n = mesh.vertices.len() as f32;
        for (i, v) in mesh.vertices.values_mut().enumerate() {
            v.uv = core_math::Vec2::new(i as f32 / n, 0.5);
        }
        let inside = mesh.mask_by_uv_region(0.0, 0.0, 0.5, 1.0, 1.0);
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 0.0; }
        let outside = mesh.mask_outside_uv_region(0.0, 0.0, 0.5, 1.0, 1.0);
        assert_eq!(inside + outside, mesh.vertices.len());
    }

    #[test]
    fn test_clamp_sculpt_masks() {
        let mut mesh = Primitives::create_cube(2.0);
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 1.5; }
        mesh.clamp_sculpt_masks();
        for v in mesh.vertices.values() {
            assert!(v.sculpt_mask <= 1.0);
        }
    }

    #[test]
    fn test_mask_uv_stretch_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        // Assign non-uniform UV to ensure stretch > 0.
        let n = mesh.vertices.len() as f32;
        for (i, v) in mesh.vertices.values_mut().enumerate() {
            let f = i as f32 / n;
            v.uv = core_math::Vec2::new(f * 2.0, f); // stretched 2× in U
        }
        mesh.mask_uv_stretch(1.0);
        let any = mesh.vertices.values().any(|v| v.sculpt_mask > 0.0);
        assert!(any);
    }
}
