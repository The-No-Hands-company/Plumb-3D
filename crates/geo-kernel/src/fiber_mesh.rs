//! Fiber Mesh (v2.25.0).
//!
//! ZBrush FiberMesh equivalent: grow hair/fiber strands from mesh face centres
//! outward along face normals. Each strand is a chain of quad segments whose
//! width, length, curl, gravity, and taper can be controlled globally or per
//! face (using the face's sculpt mask as a density mask).
//!
//! The result is a *new* `Mesh` made entirely of quads representing the strand
//! ribbons — it does not modify the source mesh. The returned mesh can be
//! inserted into the scene graph as a child node.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct FiberMeshSettings {
    /// Mean strand length. Actual length is `length * density_at_face`.
    pub length: f32,
    /// Strand width at the root (tapers to 0 at tip when `taper` = 1.0).
    pub width: f32,
    /// Taper factor: 0 = constant width, 1 = fully tapered to point.
    pub taper: f32,
    /// Number of quad segments per strand.
    pub segments: u32,
    /// Gravity pull (world -Y direction), applied per segment.
    pub gravity: f32,
    /// Curl amplitude per segment (radians). 0 = straight.
    pub curl: f32,
    /// Only grow fibers from faces whose average vertex sculpt_mask < this threshold.
    pub mask_threshold: f32,
    /// Density: 0–1 multiplier on fiber count (sample every Nth face).
    pub density: f32,
}

impl Default for FiberMeshSettings {
    fn default() -> Self {
        Self {
            length: 0.4, width: 0.02, taper: 0.8, segments: 6,
            gravity: 0.1, curl: 0.05, mask_threshold: 0.5, density: 1.0,
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Generate a fiber mesh from this mesh's face normals. Returns a new Mesh.
    pub fn generate_fiber_mesh(&self, settings: &FiberMeshSettings) -> Mesh {
        let mut result = Mesh::new();
        let segs = settings.segments.max(1) as usize;
        let density_step = (1.0 / settings.density.max(0.01)) as usize;
        let mut face_idx = 0usize;

        for fk in self.faces.keys() {
            face_idx += 1;
            if !face_idx.is_multiple_of(density_step) { continue; }

            let Some((origin, normal, avg_mask)) = face_centroid_normal(self, fk) else { continue };
            if avg_mask >= settings.mask_threshold { continue; }
            let n_len = normal.length();
            if n_len < 1e-9 { continue; }
            let n = normal / n_len;

            grow_strand(&mut result, origin, n, settings, segs);
        }
        result.update_normals();
        result
    }

    /// Grow a single test strand at a given position/normal (useful for previews).
    pub fn grow_fiber_strand_at(&self, origin: Vec3, normal: Vec3,
                                  settings: &FiberMeshSettings) -> Mesh
    {
        let mut result = Mesh::new();
        let n_len = normal.length();
        if n_len < 1e-9 { return result; }
        let n = normal / n_len;
        let segs = settings.segments.max(1) as usize;
        grow_strand(&mut result, origin, n, settings, segs);
        result.update_normals();
        result
    }
}

// ─── Internal ─────────────────────────────────────────────────────────────────

fn face_centroid_normal(mesh: &Mesh, fk: crate::mesh::FaceKey) -> Option<(Vec3, Vec3, f32)> {
    let face = mesh.faces.get(fk)?;
    let mut positions: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut masks: Vec<f32> = Vec::new();
    let mut hek = face.half_edge;
    for _ in 0..32 {
        let he = mesh.half_edges.get(hek)?;
        if let Some(v) = mesh.vertices.get(he.origin) {
            positions.push(v.position);
            normals.push(v.normal);
            masks.push(v.sculpt_mask);
        }
        let next = he.next;
        if next == face.half_edge { break; }
        hek = next;
    }
    if positions.is_empty() { return None; }
    let n = positions.len() as f32;
    let centroid = positions.iter().fold(Vec3::ZERO, |a, &b| a + b) / n;
    let avg_norm = normals.iter().fold(Vec3::ZERO, |a, &b| a + b) / n;
    let avg_mask = masks.iter().sum::<f32>() / n;
    Some((centroid, avg_norm, avg_mask))
}

fn grow_strand(mesh: &mut Mesh, root: Vec3, normal: Vec3, s: &FiberMeshSettings, segs: usize) {
    // Build a right vector perpendicular to normal.
    let world_up = if normal.dot(Vec3::Y).abs() < 0.9 { Vec3::Y } else { Vec3::Z };
    let right_base = {
        let r = normal.cross(world_up);
        let l = r.length();
        if l > 1e-9 { r / l } else { Vec3::X }
    };

    let seg_len = s.length / segs as f32;
    let gravity_per_seg = Vec3::new(0.0, -s.gravity * seg_len, 0.0);

    // Sample the strand spine positions.
    let mut spine: Vec<Vec3> = Vec::with_capacity(segs + 1);
    spine.push(root);
    let mut dir = normal;
    for i in 0..segs {
        // Apply gravity deflection.
        let g_mix = i as f32 / segs as f32;
        dir += gravity_per_seg * g_mix;
        let d_len = dir.length();
        dir = if d_len > 1e-9 { dir / d_len } else { normal };
        // Apply curl (rotate dir around normal).
        let curl_angle = s.curl * (i as f32);
        let (sc, cc) = (curl_angle.sin(), curl_angle.cos());
        let right = {
            let r = dir.cross(normal);
            let l = r.length();
            if l > 1e-9 { r / l } else { right_base }
        };
        dir = dir * cc + right * sc;
        let d_len2 = dir.length();
        dir = if d_len2 > 1e-9 { dir / d_len2 } else { normal };
        if let Some(&prev) = spine.last() {
            spine.push(prev + dir * seg_len);
        }
    }

    // Build quad ribbon along spine (two parallel edge strips).
    let mut left_vks: Vec<VertexKey> = Vec::with_capacity(segs + 1);
    let mut right_vks: Vec<VertexKey> = Vec::with_capacity(segs + 1);
    for (i, &pos) in spine.iter().enumerate() {
        let t = i as f32 / segs as f32;
        let w = s.width * (1.0 - t * s.taper) * 0.5;
        left_vks.push(mesh.add_vertex(pos - right_base * w));
        right_vks.push(mesh.add_vertex(pos + right_base * w));
    }

    // Stitch quads between consecutive pairs.
    for i in 0..segs {
        let _ = mesh.add_face(&[left_vks[i], right_vks[i], right_vks[i + 1], left_vks[i + 1]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_fiber_mesh_produces_quads() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let settings = FiberMeshSettings { density: 0.1, segments: 3, ..Default::default() };
        let fibers = mesh.generate_fiber_mesh(&settings);
        assert!(fibers.faces.len() > 0, "fiber mesh should have faces");
        assert!(fibers.vertices.len() > 0, "fiber mesh should have vertices");
    }

    #[test]
    fn test_fiber_mesh_mask_zero_skips_all() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        // Mask all vertices so fibers are suppressed.
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 1.0; }
        let settings = FiberMeshSettings { mask_threshold: 0.5, ..Default::default() };
        let fibers = mesh.generate_fiber_mesh(&settings);
        assert_eq!(fibers.faces.len(), 0, "fully masked mesh should produce no fibers");
    }

    #[test]
    fn test_grow_fiber_strand_at_has_correct_segment_count() {
        let mesh = Primitives::create_cube(1.0);
        let settings = FiberMeshSettings { segments: 5, density: 1.0, ..Default::default() };
        let strand = mesh.grow_fiber_strand_at(Vec3::ZERO, Vec3::Y, &settings);
        // 5 segments → 5 quads.
        assert_eq!(strand.faces.len(), 5, "5 segments → 5 quads, got {}", strand.faces.len());
    }
}
