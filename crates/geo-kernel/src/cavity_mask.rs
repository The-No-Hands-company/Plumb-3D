//! Cavity and Convexity Auto-Mask (v2.10.0).
//!
//! Generates sculpt masks from local geometry: cavities (concave areas) get
//! high mask values so the brush leaves them untouched, convexities get high
//! values so only peaks are affected, and an ambient-occlusion approximation
//! highlights sheltered recesses.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

impl Mesh {
    /// Auto-mask cavities: sets `sculpt_mask` proportional to how concave
    /// each vertex is relative to its ring-1 neighbours.
    ///
    /// A vertex is "cavity" when its neighbours' average position lies above it
    /// (along its normal), i.e., the neighbourhood curves away. `strength`
    /// (0–1) scales the final mask value.
    pub fn mask_from_cavity(&mut self, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let keys: Vec<VertexKey> = self.vertices.keys().collect();

        let scores: Vec<(VertexKey, f32)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let pos = v.position;
                let normal = v.normal;
                let hes = v.half_edges.clone();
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
                // Positive dot: neighbour avg is above the vertex → concave = cavity.
                let dot = (avg - pos).dot(normal);
                // Remap: positive dot → higher cavity mask.
                let raw = (dot * 5.0).clamp(-1.0, 1.0) * 0.5 + 0.5;
                Some((vk, raw * strength))
            })
            .collect();

        for (vk, mask) in scores {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = mask;
            }
        }
    }

    /// Auto-mask convexities: sets `sculpt_mask` on peaks/ridges.
    /// Inverse of `mask_from_cavity`.
    pub fn mask_from_convexity(&mut self, strength: f32) {
        self.mask_from_cavity(strength);
        // Invert the mask.
        for v in self.vertices.values_mut() {
            v.sculpt_mask = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
        }
    }

    /// Ambient occlusion approximation: casts a small number of rays from each
    /// vertex along its hemisphere and counts how many hit the mesh (back-face
    /// intersection via dot product sign check). More blocked → higher mask.
    ///
    /// `samples` controls quality (8–32 is typical). `max_dist` is the ray length.
    pub fn mask_from_occlusion_approx(&mut self, samples: u32, max_dist: f32, strength: f32) {
        let samples = samples.clamp(4, 64);
        let strength = strength.clamp(0.0, 1.0);

        // Build a flat list of (face_centroid, face_normal) for fast queries.
        let faces: Vec<(Vec3, Vec3)> = self
            .faces
            .values()
            .filter_map(|f| {
                // Face centroid: average of face loop vertices.
                let mut he_key = f.half_edge;
                let mut pos_sum = Vec3::ZERO;
                let mut count = 0u32;
                for _ in 0..32 {
                    if let Some(he) = self.half_edges.get(he_key) {
                        if let Some(v) = self.vertices.get(he.origin) {
                            pos_sum += v.position;
                            count += 1;
                        }
                        let next = he.next;
                        if next == f.half_edge { break; }
                        he_key = next;
                    } else { break; }
                }
                if count == 0 { return None; }
                Some((pos_sum / count as f32, f.normal))
            })
            .collect();

        // Golden-angle hemisphere directions.
        let dirs: Vec<Vec3> = {
            let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
            (0..samples)
                .map(|i| {
                    let y = 1.0 - (i as f32 / (samples - 1).max(1) as f32);
                    let r = (1.0 - y * y).max(0.0).sqrt();
                    let theta = golden * i as f32;
                    Vec3::new(r * theta.cos(), y.abs(), r * theta.sin())
                })
                .collect()
        };

        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let scores: Vec<(VertexKey, f32)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let pos = v.position;
                let normal = v.normal;

                // Build local tangent frame.
                let tangent = {
                    let arb = if normal.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
                    normal.cross(arb).normalize()
                };
                let bitangent = normal.cross(tangent);

                let mut blocked = 0u32;
                for dir in &dirs {
                    // Rotate dir into local frame.
                    let world_dir = tangent * dir.x + normal * dir.y + bitangent * dir.z;
                    // Check against all face centroids.
                    for &(fc, fn_) in &faces {
                        let to_face = fc - pos;
                        let d = to_face.length();
                        if d < 1e-4 || d > max_dist { continue; }
                        // Simple check: face is in the ray's general direction and faces toward the ray.
                        if world_dir.dot(to_face.normalize()) > 0.7 && (-world_dir).dot(fn_) > 0.0 {
                            blocked += 1;
                            break;
                        }
                    }
                }

                let ao = blocked as f32 / samples as f32;
                Some((vk, ao * strength))
            })
            .collect();

        for (vk, mask) in scores {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = mask;
            }
        }
    }

    /// Clamp and invert the sculpt mask: values > `threshold` become 1, rest 0.
    pub fn threshold_sculpt_mask(&mut self, threshold: f32) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = if v.sculpt_mask > threshold { 1.0 } else { 0.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cavity_mask_values_in_range() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        mesh.mask_from_cavity(1.0);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask), "mask out of range: {}", v.sculpt_mask);
        }
    }

    #[test]
    fn test_convexity_mask_is_inverse_of_cavity() {
        let mut mesh_a = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh_a.update_normals();
        let mut mesh_b = mesh_a.clone();

        mesh_a.mask_from_cavity(1.0);
        mesh_b.mask_from_convexity(1.0);

        for (va, vb) in mesh_a.vertices.values().zip(mesh_b.vertices.values()) {
            assert!(
                (va.sculpt_mask + vb.sculpt_mask - 1.0).abs() < 0.01,
                "not inverse: {} + {} != 1",
                va.sculpt_mask,
                vb.sculpt_mask
            );
        }
    }

    #[test]
    fn test_threshold_binarises_mask() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        mesh.mask_from_cavity(1.0);
        mesh.threshold_sculpt_mask(0.5);
        for v in mesh.vertices.values() {
            assert!(v.sculpt_mask == 0.0 || v.sculpt_mask == 1.0);
        }
    }

    #[test]
    fn test_occlusion_mask_values_in_range() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        mesh.mask_from_occlusion_approx(8, 2.0, 1.0);
        for v in mesh.vertices.values() {
            assert!((0.0..=1.0).contains(&v.sculpt_mask));
        }
    }
}
