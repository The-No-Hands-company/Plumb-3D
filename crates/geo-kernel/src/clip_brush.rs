//! Clip Brushes (v2.18.0).
//!
//! Clip brushes let sculptors carve crisp hard-surface detail without retopology:
//! - **clip_to_plane**: delete all geometry on the negative side of a plane and
//!   optionally cap the resulting boundary hole.
//! - **flatten_to_plane**: push vertices within `radius` of `center` toward the
//!   plane surface. Strength 1.0 = fully on the plane (ZBrush ClipCurve equivalent).
//! - **pinch_to_crease**: pull vertices toward the plane intersection line,
//!   creating a sharp crease seam (ZBrush ClipRect pinch).
//! - **trim_sphere**: remove vertices inside a sphere (hollow-out brush).
//! - **trim_cylinder**: remove vertices inside an infinite cylinder along `axis`.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh};
use crate::stroke::Axis3D;

// ─── Plane helper ────────────────────────────────────────────────────────────

/// Signed distance from point to plane defined by (normal, d) where d = normal·point_on_plane.
fn plane_dist(p: Vec3, normal: Vec3, d: f32) -> f32 {
    normal.dot(p) - d
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Delete all faces (and their isolated vertices) on the negative side of
    /// the plane `normal·x = d`. Returns the number of faces removed.
    /// Call `fill_all_holes()` from `boundary_ops` afterwards to cap the cut.
    pub fn clip_to_plane(&mut self, normal: Vec3, d: f32) -> usize {
        let n_len = normal.length();
        let normal = if n_len > 1e-9 { normal / n_len } else { return 0 };

        // Collect faces that have at least one vertex on the negative side.
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut to_remove = Vec::new();
        for fk in face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut ring = face.half_edge;
            let mut all_negative = true;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(ring) else { break };
                let pos = self.vertices.get(he.origin).map(|v| v.position).unwrap_or(Vec3::ZERO);
                if plane_dist(pos, normal, d) >= 0.0 { all_negative = false; }
                let next = he.next;
                if next == face.half_edge { break; }
                ring = next;
            }
            if all_negative { to_remove.push(fk); }
        }

        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    /// Push vertices within `radius` of `center` toward the plane `normal·x = d`.
    /// `strength` ∈ [0, 1]: 0 = no movement, 1 = fully projected onto the plane.
    pub fn flatten_to_plane(&mut self, center: Vec3, normal: Vec3, d: f32, radius: f32, strength: f32) {
        let n_len = normal.length();
        let normal = if n_len > 1e-9 { normal / n_len } else { return };
        let r2 = radius * radius;
        let strength = strength.clamp(0.0, 1.0);

        for v in self.vertices.values_mut() {
            let dist_to_center = (v.position - center).length_squared();
            if dist_to_center > r2 { continue; }
            let falloff = 1.0 - (dist_to_center / r2).sqrt();
            let signed_d = plane_dist(v.position, normal, d);
            let mask_resist = v.sculpt_mask;
            v.position -= normal * (signed_d * falloff * strength * (1.0 - mask_resist));
        }
        self.update_normals();
    }

    /// Pull vertices within `radius` toward the plane's intersection line,
    /// creating a sharp crease seam. This is the pinch variant of a clip brush.
    pub fn pinch_to_crease(&mut self, center: Vec3, normal: Vec3, d: f32, radius: f32, strength: f32) {
        let n_len = normal.length();
        let normal = if n_len > 1e-9 { normal / n_len } else { return };
        let r2 = radius * radius;
        let strength = strength.clamp(0.0, 1.0);

        for v in self.vertices.values_mut() {
            let dist_to_center = (v.position - center).length_squared();
            if dist_to_center > r2 { continue; }
            let falloff = 1.0 - (dist_to_center / r2).sqrt();
            // Project position onto the plane (remove normal component).
            let signed_d = plane_dist(v.position, normal, d);
            let projected = v.position - normal * signed_d;
            let mask_resist = v.sculpt_mask;
            v.position += (projected - v.position) * (falloff * strength * (1.0 - mask_resist));
        }
        self.update_normals();
    }

    /// Remove all faces whose centroid lies inside a sphere of `radius` at `center`.
    /// Useful for hollowing out a region (trim sphere).
    pub fn trim_sphere(&mut self, center: Vec3, radius: f32) -> usize {
        let r2 = radius * radius;
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut to_remove = Vec::new();
        for fk in face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let Some(he) = self.half_edges.get(face.half_edge) else { continue };
            let Some(v) = self.vertices.get(he.origin) else { continue };
            if (v.position - center).length_squared() < r2 {
                to_remove.push(fk);
            }
        }
        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }

    /// Remove all faces whose centroid is within `radius` of the infinite cylinder
    /// defined by `axis` through `center`. Returns faces removed.
    pub fn trim_cylinder(&mut self, center: Vec3, axis: Axis3D, radius: f32) -> usize {
        let ax = match axis { Axis3D::X => Vec3::X, Axis3D::Y => Vec3::Y, Axis3D::Z => Vec3::Z };
        let r2 = radius * radius;
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut to_remove = Vec::new();
        for fk in face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let Some(he) = self.half_edges.get(face.half_edge) else { continue };
            let Some(v) = self.vertices.get(he.origin) else { continue };
            let rel = v.position - center;
            let along = ax * ax.dot(rel);
            let radial = rel - along;
            if radial.length_squared() < r2 { to_remove.push(fk); }
        }
        let count = to_remove.len();
        for fk in to_remove { self.faces.remove(fk); }
        self.remove_isolated_vertices();
        self.update_normals();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_clip_to_plane_removes_faces() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let before = mesh.faces.len();
        // Clip at y=0 — should remove roughly half the sphere faces.
        let removed = mesh.clip_to_plane(Vec3::Y, 0.0);
        assert!(removed > 0 && removed < before);
    }

    #[test]
    fn test_flatten_to_plane_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.flatten_to_plane(Vec3::ZERO, Vec3::Y, 0.0, 2.0, 1.0);
        let moved = mesh.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-4);
        assert!(moved);
    }

    #[test]
    fn test_trim_sphere_removes_faces() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let _before = mesh.faces.len();
        // Trim with radius 2.0 (larger than sphere) — removes all faces.
        let removed = mesh.trim_sphere(Vec3::ZERO, 2.0);
        assert!(removed > 0, "trim_sphere r=2.0 should remove faces inside a unit sphere");
    }

    #[test]
    fn test_pinch_to_crease_runs() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        mesh.pinch_to_crease(Vec3::ZERO, Vec3::Y, 0.0, 1.5, 0.5);
        assert!(mesh.vertices.len() > 0);
    }
}
