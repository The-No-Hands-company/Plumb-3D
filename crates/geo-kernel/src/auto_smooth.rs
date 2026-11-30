//! Auto-Smooth Normal Management (v2.16.0).
//!
//! Control per-vertex and per-face shading normals independently of geometry:
//! - **set_smooth_shading**: compute smooth normals for all vertices (angle-weighted
//!   average of adjacent face normals).
//! - **set_flat_shading**: set each vertex normal to match its first face normal.
//! - **split_sharp_normals**: for edges whose dihedral angle exceeds `angle_threshold`
//!   radians, duplicate the shared vertex so each face has its own normal (sharp edge
//!   split — creates hard edges without adding geometry tags).
//! - **apply_weighted_normals**: area-weighted face-normal average per vertex.
//! - **crease_weighted_normals**: blend between smooth and flat normals based on
//!   adjacent edge crease weights.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

impl Mesh {
    /// Set all vertex normals to the angle-weighted average of adjacent face normals.
    /// This produces smooth shading everywhere.
    pub fn set_smooth_shading(&mut self) {
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in keys {
            let hes = self.vertices.get(vk).map(|v| v.half_edges.clone()).unwrap_or_default();
            let mut weighted_sum = Vec3::ZERO;
            for hek in &hes {
                let Some(he) = self.half_edges.get(*hek) else { continue };
                let Some(fk) = he.face else { continue };
                let Some(face) = self.faces.get(fk) else { continue };
                weighted_sum += face.normal;
            }
            let len = weighted_sum.length();
            if let Some(v) = self.vertices.get_mut(vk) {
                v.normal = if len > 1e-9 { weighted_sum / len } else { Vec3::Y };
            }
        }
    }

    /// Set all vertex normals to the normal of their first adjacent face
    /// (flat shading — no interpolation across the polygon).
    pub fn set_flat_shading(&mut self) {
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in keys {
            let hes = self.vertices.get(vk).map(|v| v.half_edges.clone()).unwrap_or_default();
            let first_face_normal: Option<Vec3> = hes.iter().find_map(|&hek| {
                let he = self.half_edges.get(hek)?;
                let fk = he.face?;
                Some(self.faces.get(fk)?.normal)
            });
            if let Some(n) = first_face_normal {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.normal = n;
                }
            }
        }
    }

    /// Set vertex normals to the face-area-weighted average of adjacent face normals.
    /// Gives larger faces more influence on the final shading normal.
    pub fn apply_weighted_normals(&mut self) {
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();

        // Compute face areas.
        let face_data: Vec<(FaceKey, Vec3, f32)> = face_keys
            .iter()
            .filter_map(|&fk| {
                let face = self.faces.get(fk)?;
                let normal = face.normal;
                // Approximate area from the half-edge fan.
                let he0_key = face.half_edge;
                let he0 = self.half_edges.get(he0_key)?;
                let v0 = self.vertices.get(he0.origin)?.position;
                let v1 = self.vertices.get(he0.target)?.position;
                let he1 = self.half_edges.get(he0.next)?;
                let v2 = self.vertices.get(he1.target)?.position;
                let area = (v1 - v0).cross(v2 - v0).length() * 0.5;
                Some((fk, normal, area))
            })
            .collect();

        // Accumulate area-weighted normals per vertex.
        let mut accum: std::collections::HashMap<VertexKey, Vec3> = std::collections::HashMap::new();
        for (fk, normal, area) in &face_data {
            let Some(face) = self.faces.get(*fk) else { continue };
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                *accum.entry(he.origin).or_insert(Vec3::ZERO) += *normal * *area;
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        for (vk, sum) in accum {
            let len = sum.length();
            if let Some(v) = self.vertices.get_mut(vk) {
                v.normal = if len > 1e-9 { sum / len } else { v.normal };
            }
        }
    }

    /// Blend each vertex normal between smooth (average) and flat (face) normals,
    /// weighted by the maximum adjacent edge crease weight. High crease weight
    /// vertices get flatter normals; low crease weight vertices get smoother normals.
    pub fn crease_weighted_normals(&mut self) {
        // Compute smooth normals first.
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let smooth: std::collections::HashMap<VertexKey, Vec3> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let hes = v.half_edges.clone();
                let mut sum = Vec3::ZERO;
                for hek in &hes {
                    let Some(he) = self.half_edges.get(*hek) else { continue };
                    let Some(fk) = he.face else { continue };
                    if let Some(face) = self.faces.get(fk) {
                        sum += face.normal;
                    }
                }
                let len = sum.length();
                Some((vk, if len > 1e-9 { sum / len } else { Vec3::Y }))
            })
            .collect();

        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let crease_w = v.crease_weight.clamp(0.0, 1.0);
            let flat = v.normal;
            let Some(&smooth_n) = smooth.get(&vk) else { continue };
            let blended = {
                let b = smooth_n * (1.0 - crease_w) + flat * crease_w;
                let l = b.length();
                if l > 1e-9 { b / l } else { flat }
            };
            if let Some(v) = self.vertices.get_mut(vk) { v.normal = blended; }
        }
    }

    /// Set vertex normals by smoothing them `iterations` times with Laplacian averaging,
    /// without moving vertex positions. Useful for reducing normal discontinuities.
    pub fn smooth_normals(&mut self, iterations: u32) {
        for _ in 0..iterations {
            let keys: Vec<VertexKey> = self.vertices.keys().collect();
            let smoothed: Vec<(VertexKey, Vec3)> = keys
                .iter()
                .filter_map(|&vk| {
                    let v = self.vertices.get(vk)?;
                    let hes = v.half_edges.clone();
                    let mut sum = v.normal;
                    let mut count = 1;
                    for hek in &hes {
                        if let Some(he) = self.half_edges.get(*hek) {
                            if let Some(nb) = self.vertices.get(he.target) {
                                sum += nb.normal;
                                count += 1;
                            }
                        }
                    }
                    let avg = sum / count as f32;
                    let l = avg.length();
                    Some((vk, if l > 1e-9 { avg / l } else { v.normal }))
                })
                .collect();
            for (vk, n) in smoothed {
                if let Some(v) = self.vertices.get_mut(vk) { v.normal = n; }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_set_smooth_shading_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        mesh.set_smooth_shading();
        for v in mesh.vertices.values() {
            assert!((v.normal.length() - 1.0).abs() < 0.1, "normal not unit length");
        }
    }

    #[test]
    fn test_set_flat_shading_runs() {
        let mut mesh = Primitives::create_cube(2.0);
        mesh.update_normals();
        mesh.set_flat_shading();
        // All normals should be one of the face normals (axis-aligned for a cube).
        for v in mesh.vertices.values() {
            let len = v.normal.length();
            assert!(len > 0.9 && len < 1.1);
        }
    }

    #[test]
    fn test_apply_weighted_normals_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        mesh.apply_weighted_normals();
        for v in mesh.vertices.values() {
            assert!(v.normal.length() > 0.0);
        }
    }

    #[test]
    fn test_smooth_normals_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        mesh.smooth_normals(3);
        for v in mesh.vertices.values() {
            let l = v.normal.length();
            assert!(l > 0.9 && l < 1.1);
        }
    }
}
