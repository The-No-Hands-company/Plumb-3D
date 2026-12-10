//! Deferred / Regional Normal Updates (v2.17.0).
//!
//! `update_normals()` recomputes every face and vertex normal in the mesh — O(n).
//! On a dense mesh (100k+ verts) this alone can take several milliseconds per
//! brush stroke, causing visible lag on low-end hardware.
//!
//! This module provides:
//! - **`update_normals_region(center, radius)`**: recompute only the faces (and
//!   their vertices) that fall within `radius` of `center`. Complexity is O(k)
//!   where k is the number of faces in the region.
//! - **`DeferredNormalsQueue`**: accumulate dirty regions across a stroke, then
//!   flush once at the end of the frame.

use core_math::Vec3;
use std::collections::HashSet;

use crate::mesh::{FaceKey, Mesh, VertexKey};

impl Mesh {
    /// Recompute normals only for faces whose centroid lies within `radius` of
    /// `center`, and for the vertices those faces touch. Use this inside brush
    /// stroke handlers in place of `update_normals()`.
    ///
    /// Returns the number of faces updated.
    pub fn update_normals_region(&mut self, center: Vec3, radius: f32) -> usize {
        let r2 = radius * radius;

        // Collect dirty face keys.
        let is_face_dirty = |&fk: &FaceKey| {
            let Some(face) = self.faces.get(fk) else { return false };
            // Use face stored normal's supporting position: first HE origin.
            let Some(he) = self.half_edges.get(face.half_edge) else { return false };
            let Some(v) = self.vertices.get(he.origin) else { return false };
            (v.position - center).length_squared() <= r2
        };
        let dirty_faces: Vec<FaceKey> = if self.faces.len() > 2_000 {
            use rayon::prelude::*;
            self.faces.keys().par_bridge().filter(is_face_dirty).collect()
        } else {
            self.faces.keys().filter(is_face_dirty).collect()
        };

        let count = dirty_faces.len();

        // Recompute those face normals.
        for &fk in &dirty_faces {
            let Some(face) = self.faces.get(fk) else { continue };
            let he0_key = face.half_edge;
            let Some(he0) = self.half_edges.get(he0_key) else { continue };
            let Some(v0) = self.vertices.get(he0.origin).map(|v| v.position) else { continue };
            let Some(v1) = self.vertices.get(he0.target).map(|v| v.position) else { continue };
            let next_key = he0.next;
            let Some(he1) = self.half_edges.get(next_key) else { continue };
            let Some(v2) = self.vertices.get(he1.target).map(|v| v.position) else { continue };
            let n = (v1 - v0).cross(v2 - v0);
            let len = n.length();
            let normal = if len > 1e-9 { n / len } else { Vec3::Y };
            if let Some(f) = self.faces.get_mut(fk) { f.normal = normal; }
        }

        // Collect dirty vertex keys touched by those faces.
        let mut dirty_verts: HashSet<VertexKey> = HashSet::new();
        for &fk in &dirty_faces {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                dirty_verts.insert(he.origin);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }

        // Recompute vertex normals for dirty vertices only.
        for vk in dirty_verts {
            let hes = self.vertices.get(vk).map(|v| v.half_edges.clone()).unwrap_or_default();
            let mut sum = Vec3::ZERO;
            for hek in &hes {
                let Some(he) = self.half_edges.get(*hek) else { continue };
                let Some(fk) = he.face else { continue };
                if let Some(f) = self.faces.get(fk) { sum += f.normal; }
            }
            let len = sum.length();
            if let Some(v) = self.vertices.get_mut(vk) {
                v.normal = if len > 1e-9 { sum / len } else { Vec3::Y };
            }
        }

        count
    }
}

// ─── DeferredNormalsQueue ─────────────────────────────────────────────────────

/// Accumulates dirty brush regions during a stroke. Call `flush` at the end of
/// the frame (or on stroke-end) to do a single batch regional update.
#[derive(Clone, Debug, Default)]
pub struct DeferredNormalsQueue {
    regions: Vec<(Vec3, f32)>,
}

impl DeferredNormalsQueue {
    pub fn new() -> Self { Self::default() }

    /// Mark a spherical region as needing normal updates.
    pub fn mark(&mut self, center: Vec3, radius: f32) {
        // Merge with an existing region if the centers are within one radius.
        for (c, r) in &mut self.regions {
            if (*c - center).length() < radius.max(*r) {
                *c = (*c + center) * 0.5;
                *r = r.max(radius);
                return;
            }
        }
        self.regions.push((center, radius));
    }

    /// Apply all queued updates to `mesh` and clear the queue. Returns total
    /// faces updated.
    pub fn flush(&mut self, mesh: &mut Mesh) -> usize {
        let total = self.regions.iter()
            .map(|&(c, r)| mesh.update_normals_region(c, r))
            .sum();
        self.regions.clear();
        total
    }

    /// True if there are pending updates.
    pub fn is_dirty(&self) -> bool { !self.regions.is_empty() }

    /// Drop all pending updates without applying them.
    pub fn clear(&mut self) { self.regions.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_update_normals_region_subset() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        // Update only the top of the sphere.
        let count = mesh.update_normals_region(Vec3::new(0.0, 1.0, 0.0), 0.5);
        assert!(count > 0 && count < mesh.faces.len(),
            "should update some but not all faces");
    }

    #[test]
    fn test_update_normals_region_full_cover() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        // Large radius covers all faces.
        let count = mesh.update_normals_region(Vec3::ZERO, 2.0);
        assert_eq!(count, mesh.faces.len());
    }

    #[test]
    fn test_deferred_queue_flush() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let mut queue = DeferredNormalsQueue::new();
        queue.mark(Vec3::new(0.0, 1.0, 0.0), 0.4);
        queue.mark(Vec3::new(0.0, -1.0, 0.0), 0.4);
        assert!(queue.is_dirty());
        let total = queue.flush(&mut mesh);
        assert!(total > 0);
        assert!(!queue.is_dirty());
    }

    #[test]
    fn test_deferred_queue_clear() {
        let mut queue = DeferredNormalsQueue::new();
        queue.mark(Vec3::ZERO, 1.0);
        queue.clear();
        assert!(!queue.is_dirty());
    }
}
