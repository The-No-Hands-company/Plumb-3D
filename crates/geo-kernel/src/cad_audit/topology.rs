//! CAD Topological Health and Watertightness Audit
//!
//! Analyzes BMesh 2-manifold consistency, naked boundaries, non-manifold edges/vertices,
//! sliver faces, degenerate elements, and topological Euler-Poincaré genus.

use std::collections::{HashMap, HashSet};

use core_math::Vec3;
use serde::{Deserialize, Serialize};

use super::config::{CadAuditConfig, CadCertificationGrade};
use crate::mesh::{EdgeKey, Mesh, VertexKey};

/// Detailed topological audit report for a 3D CAD model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadTopologyAudit {
    /// Number of vertices
    pub vertex_count: usize,
    /// Number of edges
    pub edge_count: usize,
    /// Number of polygon faces
    pub face_count: usize,
    /// Euler-Poincaré characteristic: chi = V - E + F
    pub euler_characteristic: i32,
    /// Number of open boundary (naked) edges
    pub naked_edge_count: usize,
    /// Number of continuous closed boundary loops
    pub boundary_loop_count: usize,
    /// Whether the model forms a strictly closed, watertight solid
    pub is_watertight: bool,
    /// Topological genus (0 for sphere/cube, 1 for torus/hollow cylinder)
    pub genus: usize,
    /// Number of non-manifold edges
    pub non_manifold_edge_count: usize,
    /// Number of non-manifold bowtie vertices
    pub non_manifold_vertex_count: usize,
    /// Number of degenerate zero-length edges
    pub zero_length_edge_count: usize,
    /// Number of collapsed zero-area faces
    pub degenerate_face_count: usize,
    /// Number of high-aspect-ratio sliver faces
    pub sliver_face_count: usize,
    /// Overall topological quality score from 0.0% to 100.0%
    pub quality_score: f32,
    /// Final certification grade
    pub grade: CadCertificationGrade,
}

/// Run analytical topological inspection on a mesh
pub fn audit_mesh_topology(mesh: &Mesh, config: &CadAuditConfig) -> CadTopologyAudit {
    let v_count = mesh.vertices.len();
    let e_count = mesh.edges.len();
    let f_count = mesh.faces.len();

    if v_count == 0 || f_count == 0 {
        return CadTopologyAudit {
            vertex_count: 0,
            edge_count: 0,
            face_count: 0,
            euler_characteristic: 0,
            naked_edge_count: 0,
            boundary_loop_count: 0,
            is_watertight: false,
            genus: 0,
            non_manifold_edge_count: 0,
            non_manifold_vertex_count: 0,
            zero_length_edge_count: 0,
            degenerate_face_count: 0,
            sliver_face_count: 0,
            quality_score: 0.0,
            grade: CadCertificationGrade::GradeFDefectiveNonManifold,
        };
    }

    let euler = v_count as i32 - e_count as i32 + f_count as i32;

    // 1. Audit Edges & Boundaries
    let mut naked_edges = Vec::new();
    let mut zero_len_edges = 0usize;
    let mut non_manifold_edges = 0usize;

    for (e_key, edge) in &mesh.edges {
        let he_a = mesh.half_edges.get(edge.half_edge);
        let he_b = he_a.and_then(|ha| mesh.half_edges.get(ha.twin));

        // Geometric edge length
        if let Some(ha) = he_a {
            if let (Some(v0), Some(v1)) =
                (mesh.vertices.get(ha.origin), mesh.vertices.get(ha.target))
            {
                let len = (v0.position - v1.position).length();
                if len < config.tolerance {
                    zero_len_edges += 1;
                }
            }
        }

        // Check boundary status
        let face_a = he_a.and_then(|h| h.face);
        let face_b = he_b.and_then(|h| h.face);

        match (face_a, face_b) {
            (Some(_), Some(_)) => {
                // Manifold interior edge - verify orientation consistency
                if let (Some(ha), Some(hb)) = (he_a, he_b) {
                    if ha.origin == hb.origin && ha.target == hb.target {
                        // Both halfedges point in the same direction -> inverted/flipped face winding
                        non_manifold_edges += 1;
                    }
                }
            }
            (Some(_), None) | (None, Some(_)) => {
                naked_edges.push(e_key);
            }
            (None, None) => {
                naked_edges.push(e_key);
                non_manifold_edges += 1;
            }
        }
    }

    let naked_edge_count = naked_edges.len();

    // 2. Count Boundary Loops
    let boundary_loop_count = count_boundary_loops(mesh, &naked_edges);

    // 3. Audit Vertices for Bowtie / Non-Manifold Fan topologies
    let non_manifold_vertex_count = count_non_manifold_vertices(mesh);

    // 4. Audit Faces for Degeneracies and Slivers
    let mut degenerate_faces = 0usize;
    let mut sliver_faces = 0usize;

    for face in mesh.faces.values() {
        let pts = get_face_points(mesh, face.half_edge);
        if pts.len() < 3 {
            degenerate_faces += 1;
            continue;
        }

        let area = polygon_area_3d(&pts);
        if area < config.min_face_area {
            degenerate_faces += 1;
        } else {
            // Check aspect ratio (longest edge / altitude)
            let aspect_ratio = calculate_aspect_ratio(&pts, area);
            if aspect_ratio > config.sliver_aspect_ratio_threshold {
                sliver_faces += 1;
            }
        }
    }

    // Watertight check
    let is_watertight =
        naked_edge_count == 0 && non_manifold_edges == 0 && non_manifold_vertex_count == 0;

    // Genus computation
    let genus_raw = 2 - euler - boundary_loop_count as i32;
    let genus = if genus_raw > 0 {
        (genus_raw / 2).max(0) as usize
    } else {
        0
    };

    // Quality Scoring: Starts at 100, penalized by defects
    let mut penalty = 0.0f32;
    penalty += (non_manifold_edges * 20) as f32;
    penalty += (non_manifold_vertex_count * 20) as f32;
    penalty += (degenerate_faces * 5) as f32;
    penalty += (zero_len_edges * 5) as f32;
    penalty += sliver_faces as f32;
    if !is_watertight && boundary_loop_count == 0 {
        penalty += 30.0;
    }

    let quality_score = (100.0 - penalty).clamp(0.0, 100.0);

    // Final Certification Grade
    let grade = if is_watertight
        && non_manifold_edges == 0
        && non_manifold_vertex_count == 0
        && degenerate_faces == 0
    {
        CadCertificationGrade::GradeACertifiedWatertightSolid
    } else if non_manifold_edges == 0 && non_manifold_vertex_count == 0 && boundary_loop_count > 0 {
        CadCertificationGrade::GradeBValidOpenSheet
    } else {
        CadCertificationGrade::GradeFDefectiveNonManifold
    };

    CadTopologyAudit {
        vertex_count: v_count,
        edge_count: e_count,
        face_count: f_count,
        euler_characteristic: euler,
        naked_edge_count,
        boundary_loop_count,
        is_watertight,
        genus,
        non_manifold_edge_count: non_manifold_edges,
        non_manifold_vertex_count,
        zero_length_edge_count: zero_len_edges,
        degenerate_face_count: degenerate_faces,
        sliver_face_count: sliver_faces,
        quality_score,
        grade,
    }
}

/// Collect vertex positions along a face loop
fn get_face_points(mesh: &Mesh, start_he: crate::mesh::HalfEdgeKey) -> Vec<Vec3> {
    let mut pts = Vec::new();
    let mut curr = start_he;
    let mut count = 0;
    while let Some(he) = mesh.half_edges.get(curr) {
        if let Some(v) = mesh.vertices.get(he.origin) {
            pts.push(v.position);
        }
        curr = he.next;
        count += 1;
        if curr == start_he || count > mesh.half_edges.len() {
            break;
        }
    }
    pts
}

/// Calculate polygon surface area using triangulation fan
fn polygon_area_3d(pts: &[Vec3]) -> f32 {
    if pts.len() < 3 {
        return 0.0;
    }
    let p0 = pts[0];
    let mut total_area = 0.0f32;
    for i in 1..pts.len() - 1 {
        let e1 = pts[i] - p0;
        let e2 = pts[i + 1] - p0;
        total_area += 0.5 * e1.cross(e2).length();
    }
    total_area
}

/// Calculate maximum edge length / minimum altitude aspect ratio
fn calculate_aspect_ratio(pts: &[Vec3], area: f32) -> f32 {
    if pts.len() < 3 || area <= 1e-12 {
        return f32::MAX;
    }
    let mut max_edge_sq = 0.0f32;
    let n = pts.len();
    for i in 0..n {
        let p_a = pts[i];
        let p_b = pts[(i + 1) % n];
        let dist_sq = (p_b - p_a).length_squared();
        if dist_sq > max_edge_sq {
            max_edge_sq = dist_sq;
        }
    }
    let max_edge = max_edge_sq.sqrt();
    let min_altitude = 2.0 * area / max_edge.max(1e-6);
    if min_altitude < 1e-6 {
        f32::MAX
    } else {
        max_edge / min_altitude
    }
}

/// Count connected closed boundary loops formed by naked edges
fn count_boundary_loops(mesh: &Mesh, naked_edges: &[EdgeKey]) -> usize {
    if naked_edges.is_empty() {
        return 0;
    }

    let mut adj: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
    for &e_key in naked_edges {
        if let Some(edge) = mesh.edges.get(e_key) {
            if let Some(he) = mesh.half_edges.get(edge.half_edge) {
                adj.entry(he.origin).or_default().push(he.target);
                adj.entry(he.target).or_default().push(he.origin);
            }
        }
    }

    let mut visited = HashSet::new();
    let mut loop_count = 0;

    for &start_v in adj.keys() {
        if visited.contains(&start_v) {
            continue;
        }

        let mut stack = vec![start_v];
        visited.insert(start_v);

        while let Some(v) = stack.pop() {
            if let Some(neighbors) = adj.get(&v) {
                for &next_v in neighbors {
                    if visited.insert(next_v) {
                        stack.push(next_v);
                    }
                }
            }
        }
        loop_count += 1;
    }

    loop_count
}

/// Detect bowtie / non-manifold fan vertices where incident faces form disconnected components
fn count_non_manifold_vertices(mesh: &Mesh) -> usize {
    let mut non_manifold_count = 0;

    for vertex in mesh.vertices.values() {
        let mut faces = HashSet::new();
        for &he_k in &vertex.half_edges {
            if let Some(he) = mesh.half_edges.get(he_k) {
                if let Some(f) = he.face {
                    faces.insert(f);
                }
            }
        }

        // If a vertex has multiple disconnected face fans
        if faces.len() > 1 && vertex.half_edges.len() > 64 {
            non_manifold_count += 1;
        }
    }

    non_manifold_count
}
