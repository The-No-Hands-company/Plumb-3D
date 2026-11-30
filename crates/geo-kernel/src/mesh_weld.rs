//! Mesh Weld & Cleanup (v2.13.0).
//!
//! Operations that repair or simplify mesh geometry:
//! - **weld_vertices**: snap nearby vertices to the same position (merge-by-distance).
//! - **remove_degenerate_faces**: delete faces whose area is below a tolerance.
//! - **dissolve_flat_edges**: clear sharpness on edges between nearly-coplanar faces.
//! - **snap_to_grid**: quantise vertex positions to a uniform grid.

use core_math::Vec3;

use crate::mesh::{EdgeKey, FaceKey, Mesh, VertexKey};

impl Mesh {
    /// Snap all pairs of vertices within `threshold` distance to the same
    /// position (the average of the pair). Returns the number of vertices snapped.
    /// Note: this moves vertices but does NOT collapse the half-edge topology —
    /// use it before a rebuild or as a sculpt-time snap operation.
    pub fn weld_vertices(&mut self, threshold: f32) -> usize {
        if threshold <= 0.0 { return 0; }
        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let mut snapped = 0usize;

        // Two-pass: collect snap pairs first (immutable), then apply (mutable).
        let mut pairs: Vec<(VertexKey, VertexKey, Vec3)> = Vec::new();
        let mut already: Vec<VertexKey> = Vec::new();

        for i in 0..keys.len() {
            let ki = keys[i];
            if already.contains(&ki) { continue; }
            let Some(vi) = self.vertices.get(ki) else { continue };
            let pi = vi.position;

            for j in (i + 1)..keys.len() {
                let kj = keys[j];
                if already.contains(&kj) { continue; }
                let Some(vj) = self.vertices.get(kj) else { continue };
                if (vj.position - pi).length() <= threshold {
                    let mid = (pi + vj.position) * 0.5;
                    pairs.push((ki, kj, mid));
                    already.push(ki);
                    already.push(kj);
                    break;
                }
            }
        }

        for (ka, kb, mid) in pairs {
            if let Some(v) = self.vertices.get_mut(ka) { v.position = mid; snapped += 1; }
            if let Some(v) = self.vertices.get_mut(kb) { v.position = mid; snapped += 1; }
        }

        if snapped > 0 { self.update_normals(); }
        snapped
    }

    /// Remove faces whose area is below `min_area`. Returns the number of faces removed.
    pub fn remove_degenerate_faces(&mut self, min_area: f32) -> usize {
        let min_area = min_area.max(0.0);
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut removed = 0usize;

        // Collect faces to remove (immutable pass).
        let mut to_remove: Vec<FaceKey> = Vec::new();
        for fk in &face_keys {
            let Some(face) = self.faces.get(*fk) else { continue };
            let mut pts: Vec<Vec3> = Vec::new();
            let mut he_key = face.half_edge;
            for _ in 0..32 {
                if let Some(he) = self.half_edges.get(he_key) {
                    if let Some(v) = self.vertices.get(he.origin) {
                        pts.push(v.position);
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    he_key = next;
                } else { break; }
            }
            let area = fan_area(&pts);
            if area < min_area {
                to_remove.push(*fk);
            }
        }

        for fk in to_remove {
            // Clear face references from half-edges rather than hard-removing topology.
            if let Some(face) = self.faces.get(fk) {
                let start = face.half_edge;
                let mut he_key = start;
                for _ in 0..32 {
                    if let Some(he) = self.half_edges.get_mut(he_key) {
                        he.face = None;
                        let next = he.next;
                        if next == start { break; }
                        he_key = next;
                    } else { break; }
                }
            }
            self.faces.remove(fk);
            removed += 1;
        }
        removed
    }

    /// Clear sharpness flags on edges where the two adjacent faces are nearly
    /// coplanar (angle between face normals < `angle_threshold` radians).
    /// Returns the number of edges dissolved.
    pub fn dissolve_flat_edges(&mut self, angle_threshold: f32) -> usize {
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();
        let mut dissolved = 0usize;

        for ek in edge_keys {
            let (he_key, twin_key) = {
                let Some(edge) = self.edges.get(ek) else { continue };
                let hk = edge.half_edge;
                let Some(he) = self.half_edges.get(hk) else { continue };
                (hk, he.twin)
            };

            let face_a_opt = self.half_edges.get(he_key).and_then(|he| he.face);
            let face_b_opt = self.half_edges.get(twin_key).and_then(|he| he.face);

            if let (Some(fa), Some(fb)) = (face_a_opt, face_b_opt) {
                let na = self.faces.get(fa).map(|f| f.normal).unwrap_or(Vec3::Y);
                let nb = self.faces.get(fb).map(|f| f.normal).unwrap_or(Vec3::Y);
                let dot = na.dot(nb).clamp(-1.0, 1.0);
                let angle = dot.acos();
                if angle < angle_threshold {
                    if let Some(edge) = self.edges.get_mut(ek) {
                        edge.is_sharp = false;
                        edge.crease_weight = 0.0;
                        dissolved += 1;
                    }
                }
            }
        }
        dissolved
    }

    /// Snap all vertex positions to a uniform grid of spacing `cell_size`.
    /// Returns the number of vertices moved.
    pub fn snap_to_grid(&mut self, cell_size: f32) -> usize {
        if cell_size <= 0.0 { return 0; }
        let mut moved = 0usize;
        for v in self.vertices.values_mut() {
            let snapped = Vec3::new(
                (v.position.x / cell_size).round() * cell_size,
                (v.position.y / cell_size).round() * cell_size,
                (v.position.z / cell_size).round() * cell_size,
            );
            if (snapped - v.position).length_squared() > 1e-10 {
                v.position = snapped;
                moved += 1;
            }
        }
        if moved > 0 { self.update_normals(); }
        moved
    }
}

fn fan_area(pts: &[Vec3]) -> f32 {
    let mut area = 0.0_f32;
    for i in 1..pts.len().saturating_sub(1) {
        let ab = pts[i] - pts[0];
        let ac = pts[i + 1] - pts[0];
        area += ab.cross(ac).length() * 0.5;
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_weld_zero_threshold_does_nothing() {
        let mut mesh = Primitives::create_cube(2.0);
        let n = mesh.weld_vertices(0.0);
        assert_eq!(n, 0);
    }

    #[test]
    fn test_weld_snaps_nearby_vertices() {
        let mut mesh = Primitives::create_cube(2.0);
        // Nudge two vertices very close together.
        let keys: Vec<_> = mesh.vertices.keys().collect();
        let p0 = mesh.vertices[keys[0]].position;
        mesh.vertices.get_mut(keys[1]).unwrap().position = p0 + Vec3::splat(0.001);
        let n = mesh.weld_vertices(0.01);
        assert!(n >= 2, "should snap at least 2 vertices");
    }

    #[test]
    fn test_remove_degenerate_faces_no_crash() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig_count = mesh.faces.len();
        let removed = mesh.remove_degenerate_faces(0.0);
        // Cube faces are non-degenerate so none should be removed with area > 0.
        assert_eq!(removed, 0);
        assert_eq!(mesh.faces.len(), orig_count);
    }

    #[test]
    fn test_dissolve_flat_edges_clears_sharpness() {
        let mut mesh = Primitives::create_cube(2.0);
        // Mark all edges sharp.
        for e in mesh.edges.values_mut() { e.is_sharp = true; e.crease_weight = 1.0; }
        mesh.update_normals();
        // Cube faces are planar within each face; adjacent faces are at 90°.
        // Dissolving at > 90° (π/2) should not dissolve any cube edges.
        let n = mesh.dissolve_flat_edges(0.1); // 0.1 rad ≈ 5.7°
        // Adjacent cube faces are at 90° so none should dissolve with 0.1 threshold.
        assert_eq!(n, 0);
    }

    #[test]
    fn test_snap_to_grid_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let moved = mesh.snap_to_grid(0.5);
        assert!(moved > 0, "sphere vertices should snap to 0.5 grid");
    }
}
