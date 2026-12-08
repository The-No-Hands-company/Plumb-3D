//! Mesh Pivot & Transform Operations (v2.22.0).
//!
//! ZBrush and Maya-style pivot manipulation: set the mesh origin to a known
//! reference (geometry centre, bottom of bounding box, face normal, world zero)
//! and optionally freeze the transform so the new origin becomes (0,0,0).
//!
//! These are pure geometry operations — no scene-graph transform node is
//! modified. The mesh's vertex positions are translated so the chosen point
//! becomes the new local origin.

use core_math::{Mat3, Vec3};

use crate::mesh::Mesh;

// ─── Pivot reference modes ────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PivotMode {
    /// Centre of the axis-aligned bounding box.
    #[default]
    BBoxCenter,
    /// Centroid of all vertex positions.
    VertexCentroid,
    /// Bottom of the bounding box (min Y).
    BBoxBottom,
    /// Top of the bounding box (max Y).
    BBoxTop,
    /// World origin (0,0,0) — no translation applied.
    WorldOrigin,
}

// ─── Report ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct PivotReport {
    /// The pivot point that was applied.
    pub pivot: Vec3,
    /// Translation vector applied to all vertices.
    pub offset: Vec3,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Move all vertices so that `mode` becomes the new local origin (0,0,0).
    /// Returns a report describing what was done.
    pub fn set_pivot(&mut self, mode: PivotMode) -> PivotReport {
        let pivot = self.pivot_point(mode);
        let offset = -pivot;
        for v in self.vertices.values_mut() {
            v.position += offset;
        }
        PivotReport { pivot, offset }
    }

    /// Move all vertices by an explicit world-space `translation`.
    pub fn translate_mesh(&mut self, translation: Vec3) {
        for v in self.vertices.values_mut() {
            v.position += translation;
        }
    }

    /// Scale all vertices uniformly around the current pivot (origin).
    pub fn scale_mesh(&mut self, scale: f32) {
        for v in self.vertices.values_mut() {
            v.position *= scale;
        }
        self.update_normals();
    }

    /// Scale vertices non-uniformly per axis around the origin.
    pub fn scale_mesh_xyz(&mut self, sx: f32, sy: f32, sz: f32) {
        for v in self.vertices.values_mut() {
            v.position.x *= sx;
            v.position.y *= sy;
            v.position.z *= sz;
        }
        self.update_normals();
    }

    /// Rotate all vertices around the world origin by a rotation matrix.
    pub fn rotate_mesh(&mut self, mat: Mat3) {
        for v in self.vertices.values_mut() {
            v.position = mat * v.position;
            let n_len = v.normal.length();
            if n_len > 1e-9 {
                v.normal = (mat * v.normal) / n_len;
            }
        }
    }

    /// Align the mesh so the face with the largest area faces +Y.
    /// Useful for placing hard-surface pieces flat on a ground plane.
    pub fn align_largest_face_to_up(&mut self) {
        let best_normal = self.largest_face_normal();
        let up = Vec3::Y;
        let dot = best_normal.dot(up);
        if dot > 1.0 - 1e-4 { return; } // already aligned
        if dot < -1.0 + 1e-4 {
            // 180° flip around X.
            self.rotate_mesh(Mat3::from_cols(
                Vec3::X, -Vec3::Y, -Vec3::Z,
            ));
            return;
        }
        let axis = {
            let c = best_normal.cross(up);
            let cl = c.length();
            if cl > 1e-9 { c / cl } else { Vec3::X }
        };
        let angle = dot.acos();
        self.rotate_mesh(rotation_around_axis(axis, angle));
    }

    /// Mirror the mesh across an axis-aligned plane through the origin.
    /// `axis` selects which axis is flipped (0=X, 1=Y, 2=Z).
    pub fn mirror_across_axis(&mut self, axis: usize) {
        for v in self.vertices.values_mut() {
            match axis {
                0 => { v.position.x = -v.position.x; v.normal.x = -v.normal.x; }
                1 => { v.position.y = -v.position.y; v.normal.y = -v.normal.y; }
                _ => { v.position.z = -v.position.z; v.normal.z = -v.normal.z; }
            }
        }
        // Mirroring flips face winding — rebuild normals from scratch.
        self.update_normals();
    }

    /// Return the axis-aligned bounding box (min, max).
    pub fn pivot_bounding_box(&self) -> (Vec3, Vec3) {
        if self.vertices.is_empty() { return (Vec3::ZERO, Vec3::ZERO); }
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::NEG_INFINITY);
        for v in self.vertices.values() {
            mn = mn.min(v.position);
            mx = mx.max(v.position);
        }
        (mn, mx)
    }

    // ── Internal ─────────────────────────────────────────────────────────────

    fn pivot_point(&self, mode: PivotMode) -> Vec3 {
        match mode {
            PivotMode::WorldOrigin => Vec3::ZERO,
            PivotMode::BBoxCenter => {
                let (mn, mx) = self.pivot_bounding_box();
                (mn + mx) * 0.5
            }
            PivotMode::VertexCentroid => {
                if self.vertices.is_empty() { return Vec3::ZERO; }
                let sum: Vec3 = self.vertices.values().map(|v| v.position).fold(Vec3::ZERO, |a, b| a + b);
                sum / self.vertices.len() as f32
            }
            PivotMode::BBoxBottom => {
                let (mn, mx) = self.pivot_bounding_box();
                Vec3::new((mn.x + mx.x) * 0.5, mn.y, (mn.z + mx.z) * 0.5)
            }
            PivotMode::BBoxTop => {
                let (mn, mx) = self.pivot_bounding_box();
                Vec3::new((mn.x + mx.x) * 0.5, mx.y, (mn.z + mx.z) * 0.5)
            }
        }
    }

    fn largest_face_normal(&self) -> Vec3 {
        let mut best_area = 0.0_f32;
        let mut best_normal = Vec3::Y;
        for face in self.faces.values() {
            let mut verts: Vec<Vec3> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                if let Some(v) = self.vertices.get(he.origin) { verts.push(v.position); }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if verts.len() < 3 { continue; }
            let n = (verts[1] - verts[0]).cross(verts[2] - verts[0]);
            let area = n.length() * 0.5;
            if area > best_area {
                best_area = area;
                let nl = n.length();
                best_normal = if nl > 1e-9 { n / nl } else { Vec3::Y };
            }
        }
        best_normal
    }
}

fn rotation_around_axis(axis: Vec3, angle: f32) -> Mat3 {
    let (s, c) = (angle.sin(), angle.cos());
    let t = 1.0 - c;
    let (x, y, z) = (axis.x, axis.y, axis.z);
    Mat3::from_cols(
        Vec3::new(t*x*x + c,   t*x*y + s*z, t*x*z - s*y),
        Vec3::new(t*x*y - s*z, t*y*y + c,   t*y*z + s*x),
        Vec3::new(t*x*z + s*y, t*y*z - s*x, t*z*z + c),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_set_pivot_bbox_center_moves_to_origin() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        // Offset all vertices.
        for v in mesh.vertices.values_mut() { v.position += Vec3::new(5.0, 3.0, 1.0); }
        let _report = mesh.set_pivot(PivotMode::BBoxCenter);
        let (mn, mx) = mesh.pivot_bounding_box();
        let center = (mn + mx) * 0.5;
        assert!(center.length() < 0.1, "after set_pivot, bbox center should be ~0: {center:?}");
    }

    #[test]
    fn test_translate_mesh() {
        let mut mesh = Primitives::create_cube(1.0);
        let orig_positions: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.translate_mesh(Vec3::new(10.0, 0.0, 0.0));
        for (orig, v) in orig_positions.iter().zip(mesh.vertices.values()) {
            assert!((v.position.x - (orig.x + 10.0)).abs() < 1e-5);
        }
    }

    #[test]
    fn test_scale_mesh_uniform() {
        let mut mesh = Primitives::create_cube(1.0);
        let orig_len: f32 = mesh.vertices.values().map(|v| v.position.length()).fold(0.0, f32::max);
        mesh.scale_mesh(2.0);
        let new_len: f32 = mesh.vertices.values().map(|v| v.position.length()).fold(0.0, f32::max);
        assert!((new_len - orig_len * 2.0).abs() < 0.01);
    }

    #[test]
    fn test_mirror_across_x_flips_x() {
        let mut mesh = Primitives::create_cube(1.0);
        let pos_before: Vec<f32> = mesh.vertices.values().map(|v| v.position.x).collect();
        mesh.mirror_across_axis(0);
        let pos_after: Vec<f32> = mesh.vertices.values().map(|v| v.position.x).collect();
        for (a, b) in pos_before.iter().zip(pos_after.iter()) {
            assert!((a + b).abs() < 1e-5, "mirror should negate x: {a} + {b} ≠ 0");
        }
    }
}
