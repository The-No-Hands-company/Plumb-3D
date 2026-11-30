//! Mesh Analytics (v2.11.0).
//!
//! Computes a comprehensive MeshAnalyticsReport from a Mesh without modifying
//! it. Useful for the sculpt analytics HUD and for validation tooling.

use core_math::Vec3;

use crate::mesh::Mesh;

// ─── Report ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct MeshAnalyticsReport {
    pub vertex_count: usize,
    pub edge_count: usize,
    pub face_count: usize,
    pub half_edge_count: usize,
    /// Euler characteristic: V - E + F (2 for a closed manifold sphere).
    pub euler_characteristic: i64,
    /// Approximate surface area (sum of triangle areas via fan triangulation).
    pub surface_area: f32,
    /// Approximate signed volume (divergence theorem over triangulated faces).
    pub volume: f32,
    /// Axis-aligned bounding box min.
    pub bbox_min: Vec3,
    /// Axis-aligned bounding box max.
    pub bbox_max: Vec3,
    /// Mean edge length.
    pub mean_edge_length: f32,
    /// Minimum edge length.
    pub min_edge_length: f32,
    /// Maximum edge length.
    pub max_edge_length: f32,
    /// Fraction of faces that are non-planar quads or higher (aspect ratio > 4).
    pub high_aspect_ratio_fraction: f32,
    /// Number of non-manifold edges (valence != 2 for closed mesh).
    pub non_manifold_edge_count: usize,
    /// Average vertex valence (number of neighbours).
    pub mean_valence: f32,
}

impl MeshAnalyticsReport {
    pub fn bbox_size(&self) -> Vec3 {
        self.bbox_max - self.bbox_min
    }

    pub fn bbox_center(&self) -> Vec3 {
        (self.bbox_min + self.bbox_max) * 0.5
    }
}

// ─── Analysis ────────────────────────────────────────────────────────────────

pub fn analyze_mesh(mesh: &Mesh) -> MeshAnalyticsReport {
    let vertex_count = mesh.vertices.len();
    let edge_count = mesh.edges.len();
    let face_count = mesh.faces.len();
    let half_edge_count = mesh.half_edges.len();
    let euler = vertex_count as i64 - edge_count as i64 + face_count as i64;

    // Bounding box.
    let (bbox_min, bbox_max) = {
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::MIN);
        for v in mesh.vertices.values() {
            mn.x = mn.x.min(v.position.x);
            mn.y = mn.y.min(v.position.y);
            mn.z = mn.z.min(v.position.z);
            mx.x = mx.x.max(v.position.x);
            mx.y = mx.y.max(v.position.y);
            mx.z = mx.z.max(v.position.z);
        }
        (mn, mx)
    };

    // Edge statistics.
    let mut edge_lengths: Vec<f32> = mesh
        .edges
        .values()
        .filter_map(|edge| {
            let he = mesh.half_edges.get(edge.half_edge)?;
            let a = mesh.vertices.get(he.origin)?.position;
            let b = mesh.vertices.get(he.target)?.position;
            Some((b - a).length())
        })
        .collect();

    let (mean_edge_length, min_edge_length, max_edge_length) = if edge_lengths.is_empty() {
        (0.0, 0.0, 0.0)
    } else {
        let sum: f32 = edge_lengths.iter().sum();
        edge_lengths.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        (
            sum / edge_lengths.len() as f32,
            edge_lengths[0],
            edge_lengths[edge_lengths.len() - 1],
        )
    };

    // Surface area and volume via face triangulation.
    let (surface_area, volume) = {
        let mut area = 0.0_f32;
        let mut vol = 0.0_f32;
        for face in mesh.faces.values() {
            let mut pts: Vec<Vec3> = Vec::new();
            let mut he_key = face.half_edge;
            for _ in 0..64 {
                if let Some(he) = mesh.half_edges.get(he_key) {
                    if let Some(v) = mesh.vertices.get(he.origin) {
                        pts.push(v.position);
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    he_key = next;
                } else { break; }
            }
            for i in 1..pts.len().saturating_sub(1) {
                let ab = pts[i] - pts[0];
                let ac = pts[i + 1] - pts[0];
                let cross = ab.cross(ac);
                area += cross.length() * 0.5;
                vol += pts[0].dot(cross) / 6.0;
            }
        }
        (area, vol.abs())
    };

    // Aspect ratio: compare longest to shortest edge of each face.
    let mut high_aspect = 0usize;
    for face in mesh.faces.values() {
        let mut edges_in_face: Vec<f32> = Vec::new();
        let mut he_key = face.half_edge;
        for _ in 0..64 {
            if let Some(he) = mesh.half_edges.get(he_key) {
                if let (Some(a), Some(b)) = (
                    mesh.vertices.get(he.origin),
                    mesh.vertices.get(he.target),
                ) {
                    edges_in_face.push((b.position - a.position).length());
                }
                let next = he.next;
                if next == face.half_edge { break; }
                he_key = next;
            } else { break; }
        }
        if edges_in_face.len() >= 2 {
            let mn = edges_in_face.iter().cloned().fold(f32::MAX, f32::min);
            let mx = edges_in_face.iter().cloned().fold(f32::MIN, f32::max);
            if mn > 1e-7 && mx / mn > 4.0 {
                high_aspect += 1;
            }
        }
    }
    let high_aspect_ratio_fraction = if face_count > 0 {
        high_aspect as f32 / face_count as f32
    } else {
        0.0
    };

    // Non-manifold edges: an edge is non-manifold if it has != 2 half-edges (open edges have 1).
    let non_manifold_edge_count = mesh
        .edges
        .values()
        .filter(|edge| {
            let Some(he) = mesh.half_edges.get(edge.half_edge) else { return true };
            // A boundary edge's twin still exists in our structure but may have no face.
            let twin_has_face = mesh.half_edges.get(he.twin).map(|tw| tw.face.is_some()).unwrap_or(false);
            let this_has_face = he.face.is_some();
            !this_has_face && !twin_has_face
        })
        .count();

    // Mean valence.
    let mean_valence = if vertex_count > 0 {
        mesh.vertices.values().map(|v| v.half_edges.len() as f32).sum::<f32>() / vertex_count as f32
    } else {
        0.0
    };

    MeshAnalyticsReport {
        vertex_count,
        edge_count,
        face_count,
        half_edge_count,
        euler_characteristic: euler,
        surface_area,
        volume,
        bbox_min,
        bbox_max,
        mean_edge_length,
        min_edge_length,
        max_edge_length,
        high_aspect_ratio_fraction,
        non_manifold_edge_count,
        mean_valence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_cube_analytics_basic() {
        let mesh = Primitives::create_cube(2.0);
        let r = analyze_mesh(&mesh);
        assert_eq!(r.vertex_count, 8);
        assert_eq!(r.face_count, 6);
        assert!(r.surface_area > 20.0 && r.surface_area < 26.0, "cube area: {}", r.surface_area);
        assert!(r.volume > 5.0 && r.volume < 10.0, "cube volume: {}", r.volume);
    }

    #[test]
    fn test_sphere_analytics_euler() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let r = analyze_mesh(&mesh);
        // Sphere (closed manifold) has Euler characteristic 2.
        assert_eq!(r.euler_characteristic, 2, "sphere Euler: {}", r.euler_characteristic);
    }

    #[test]
    fn test_bounding_box_contains_all_vertices() {
        let mesh = Primitives::create_cube(2.0);
        let r = analyze_mesh(&mesh);
        for v in mesh.vertices.values() {
            assert!(v.position.x >= r.bbox_min.x - 1e-4);
            assert!(v.position.y >= r.bbox_min.y - 1e-4);
            assert!(v.position.z >= r.bbox_min.z - 1e-4);
            assert!(v.position.x <= r.bbox_max.x + 1e-4);
            assert!(v.position.y <= r.bbox_max.y + 1e-4);
            assert!(v.position.z <= r.bbox_max.z + 1e-4);
        }
    }

    #[test]
    fn test_mean_valence_positive() {
        let mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let r = analyze_mesh(&mesh);
        assert!(r.mean_valence > 0.0);
    }
}
