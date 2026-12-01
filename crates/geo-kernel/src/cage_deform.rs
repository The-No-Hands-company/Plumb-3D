//! Cage Deformer (v2.27.0).
//!
//! Bind a high-resolution mesh to a coarse control cage. When the cage is
//! deformed, the high-res mesh follows automatically via mean-value-like
//! barycentric coordinates computed at bind time.
//!
//! # Algorithm
//! For each high-res vertex, we find the nearest cage triangle, project the
//! vertex onto it, and store (triangle index, barycentric UV, height above
//! the triangle along its normal). At deform time we reconstruct the new
//! position from the deformed cage triangle + stored offset.
//!
//! # Usage
//! ```ignore
//! let mut binding = CageBinding::bind(&high_mesh, &cage_mesh);
//! // … deform cage_mesh …
//! binding.apply(&mut high_mesh, &cage_mesh);
//! ```

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Binding record per vertex ────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct VertexBinding {
    vertex: VertexKey,
    cage_face: FaceKey,
    bary: [f32; 3],
    height: f32,
}

// ─── Public types ─────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct CageBinding {
    bindings: Vec<VertexBinding>,
    /// How much the cage deformation influences the high-res mesh [0,1].
    pub strength: f32,
}

impl CageBinding {
    /// Bind every vertex of `high_mesh` to the nearest triangle of `cage`.
    pub fn bind(high_mesh: &Mesh, cage: &Mesh) -> Self {
        let faces: Vec<FaceKey> = cage.faces.keys().collect();
        let mut bindings = Vec::with_capacity(high_mesh.vertices.len());

        for (vk, v) in &high_mesh.vertices {
            let p = v.position;
            let mut best_dist = f32::MAX;
            let mut best_fk = FaceKey::default();
            let mut best_bary = [1.0_f32 / 3.0; 3];
            let mut best_height = 0.0_f32;

            for &fk in &faces {
                let Some((tri, face_normal)) = cage_triangle(cage, fk) else { continue };
                let (bary, proj) = barycentric_project(tri, p);
                let d = (p - proj).length();
                if d < best_dist {
                    best_dist = d;
                    best_fk = fk;
                    best_bary = bary;
                    let height_signed = (p - proj).dot(face_normal);
                    best_height = height_signed;
                }
            }
            bindings.push(VertexBinding {
                vertex: vk, cage_face: best_fk,
                bary: best_bary, height: best_height,
            });
        }
        Self { bindings, strength: 1.0 }
    }

    /// Apply cage deformation to `high_mesh` using the current cage state.
    pub fn apply(&self, high_mesh: &mut Mesh, cage: &Mesh) {
        if self.strength < 1e-9 { return; }

        for b in &self.bindings {
            let Some((tri, normal)) = cage_triangle(cage, b.cage_face) else { continue };
            let new_pos = tri[0] * b.bary[0] + tri[1] * b.bary[1] + tri[2] * b.bary[2]
                + normal * b.height;
            if let Some(v) = high_mesh.vertices.get_mut(b.vertex) {
                if self.strength >= 1.0 - 1e-9 {
                    v.position = new_pos;
                } else {
                    v.position = v.position + (new_pos - v.position) * self.strength;
                }
            }
        }
        high_mesh.update_normals();
    }

    pub fn bound_vertex_count(&self) -> usize { self.bindings.len() }

    /// Recompute binding from scratch (call after cage topology changes).
    pub fn rebind(&mut self, high_mesh: &Mesh, cage: &Mesh) {
        *self = CageBinding::bind(high_mesh, cage);
        self.strength = self.strength.clamp(0.0, 1.0);
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn cage_triangle(cage: &Mesh, fk: FaceKey) -> Option<([Vec3; 3], Vec3)> {
    let face = cage.faces.get(fk)?;
    let mut verts = Vec::new();
    let mut hek = face.half_edge;
    for _ in 0..32 {
        let he = cage.half_edges.get(hek)?;
        if let Some(v) = cage.vertices.get(he.origin) { verts.push(v.position); }
        let next = he.next;
        if next == face.half_edge { break; }
        hek = next;
    }
    if verts.len() < 3 { return None; }
    let ab = verts[1] - verts[0];
    let ac = verts[2] - verts[0];
    let n = ab.cross(ac);
    let nl = n.length();
    let normal = if nl > 1e-9 { n / nl } else { Vec3::Y };
    Some(([verts[0], verts[1], verts[2]], normal))
}

/// Returns (barycentric coords [u,v,w], projected point) for point `p`
/// projected onto the plane of triangle (a,b,c).
fn barycentric_project(tri: [Vec3; 3], p: Vec3) -> ([f32; 3], Vec3) {
    let [a, b, c] = tri;
    let ab = b - a; let ac = c - a; let ap = p - a;
    let d00 = ab.dot(ab);
    let d01 = ab.dot(ac);
    let d11 = ac.dot(ac);
    let d20 = ap.dot(ab);
    let d21 = ap.dot(ac);
    let denom = d00 * d11 - d01 * d01;
    let (v, w) = if denom.abs() > 1e-12 {
        ((d11 * d20 - d01 * d21) / denom, (d00 * d21 - d01 * d20) / denom)
    } else { (1.0 / 3.0, 1.0 / 3.0) };
    let v = v.clamp(0.0, 1.0);
    let w = w.clamp(0.0, 1.0);
    let u = (1.0 - v - w).clamp(0.0, 1.0);
    let total = u + v + w;
    let (u, v, w) = if total > 1e-9 { (u / total, v / total, w / total) } else { (1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0) };
    let proj = a * u + b * v + c * w;
    ([u, v, w], proj)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cage_bind_covers_all_vertices() {
        let high = Primitives::create_uv_sphere(0.9, 8, 8);
        let cage = Primitives::create_uv_sphere(1.0, 4, 4);
        let binding = CageBinding::bind(&high, &cage);
        assert_eq!(binding.bound_vertex_count(), high.vertices.len(),
            "every high-res vertex should have a cage binding");
    }

    #[test]
    fn test_cage_apply_zero_strength_no_change() {
        let mut high = Primitives::create_cube(0.5);
        high.update_normals();
        let cage = Primitives::create_cube(1.0);
        let mut binding = CageBinding::bind(&high, &cage);
        binding.strength = 0.0;
        let orig: Vec<Vec3> = high.vertices.values().map(|v| v.position).collect();
        binding.apply(&mut high, &cage);
        let new: Vec<Vec3> = high.vertices.values().map(|v| v.position).collect();
        let max_move = orig.iter().zip(new.iter())
            .map(|(a, b)| (*a - *b).length()).fold(0.0_f32, f32::max);
        assert!(max_move < 1e-6, "zero strength should not move vertices");
    }

    #[test]
    fn test_barycentric_centroid_is_one_third() {
        let tri = [Vec3::ZERO, Vec3::X, Vec3::new(0.5, 1.0, 0.0)];
        let centroid = (tri[0] + tri[1] + tri[2]) / 3.0;
        let (bary, proj) = barycentric_project(tri, centroid);
        assert!((bary[0] - 1.0 / 3.0).abs() < 1e-5);
        assert!((bary[1] - 1.0 / 3.0).abs() < 1e-5);
        assert!((bary[2] - 1.0 / 3.0).abs() < 1e-5);
        assert!((proj - centroid).length() < 1e-5);
    }

    #[test]
    fn test_rebind_preserves_count() {
        let high = Primitives::create_cube(0.5);
        let cage = Primitives::create_cube(1.0);
        let mut binding = CageBinding::bind(&high, &cage);
        let first_count = binding.bound_vertex_count();
        binding.rebind(&high, &cage);
        assert_eq!(binding.bound_vertex_count(), first_count,
            "rebind should produce the same number of bindings");
    }
}
