//! Parting Line Silhouette Extraction Engine
//!
//! Identifies the mold separation boundary where surface normals transition across
//! the draw direction: (n1 . d_pull) * (n2 . d_pull) <= 0.
//! Stitches silhouette edges into closed 3D parting loops.

use core_math::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use super::config::MoldToolingConfig;
use crate::mesh::{EdgeKey, Mesh, VertexKey};

/// A continuous 3D loop of vertices forming a mold parting boundary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartingLoop {
    /// Ordered 3D points along the loop
    pub points: Vec<Vec3>,
    /// Participating edge keys in the mesh
    pub edge_keys: Vec<EdgeKey>,
    /// Total perimeter length in meters
    pub perimeter_length: f32,
    /// Whether the loop forms a closed cycle
    pub is_closed: bool,
}

/// Comprehensive parting line extraction result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartingLineReport {
    /// Extracted parting loops
    pub loops: Vec<PartingLoop>,
    /// Total silhouette edges identified
    pub total_silhouette_edges: usize,
    /// Total combined perimeter length of all parting lines
    pub total_perimeter_length: f32,
    /// Pull direction vector used for silhouette projection
    pub pull_direction: Vec3,
}

/// Extract silhouette parting lines from a 3D part along the mold pull direction
pub fn extract_parting_lines(mesh: &Mesh, config: &MoldToolingConfig) -> PartingLineReport {
    let pull_dir = if config.pull_direction.length_squared() > 1e-6 {
        config.pull_direction.normalize()
    } else {
        Vec3::Z
    };

    // 1. Identify all silhouette edges:
    // An interior edge is a parting edge if its two adjacent faces face in opposite pull directions
    let mut silhouette_edges = Vec::new();
    let mut edge_endpoints: HashMap<EdgeKey, (VertexKey, VertexKey)> = HashMap::new();
    let mut adj: HashMap<VertexKey, Vec<(VertexKey, EdgeKey)>> = HashMap::new();

    for (e_key, edge) in &mesh.edges {
        let he_a = match mesh.half_edges.get(edge.half_edge) {
            Some(h) => h,
            None => continue,
        };
        let he_b = match mesh.half_edges.get(he_a.twin) {
            Some(h) => h,
            None => continue,
        };

        let face_a_opt = he_a.face;
        let face_b_opt = he_b.face;

        let is_silhouette = match (face_a_opt, face_b_opt) {
            (Some(fa_key), Some(fb_key)) => {
                let norm_a = compute_face_normal(mesh, fa_key);
                let norm_b = compute_face_normal(mesh, fb_key);
                let dot_a = norm_a.dot(pull_dir);
                let dot_b = norm_b.dot(pull_dir);

                // Silhouette horizon: one face points towards pull dir, other points away
                (dot_a >= 0.0 && dot_b < 0.0) || (dot_a < 0.0 && dot_b >= 0.0)
            }
            (Some(fa_key), None) => {
                // Open boundary edge - natural parting boundary if perpendicular
                let norm_a = compute_face_normal(mesh, fa_key);
                norm_a.dot(pull_dir).abs() < 0.95
            }
            _ => false,
        };

        if is_silhouette {
            silhouette_edges.push(e_key);
            let v0 = he_a.origin;
            let v1 = he_a.target;
            edge_endpoints.insert(e_key, (v0, v1));
            adj.entry(v0).or_default().push((v1, e_key));
            adj.entry(v1).or_default().push((v0, e_key));
        }
    }

    // 2. Chain silhouette edges into continuous ordered loops
    let mut visited_edges = HashSet::new();
    let mut parting_loops = Vec::new();
    let mut total_perimeter = 0.0f32;

    for &e_key in &silhouette_edges {
        if visited_edges.contains(&e_key) {
            continue;
        }

        let (start_v0, start_v1) = match edge_endpoints.get(&e_key) {
            Some(&p) => p,
            None => continue,
        };

        let mut loop_pts = Vec::new();
        let mut loop_edges = Vec::new();
        let mut loop_length = 0.0f32;

        visited_edges.insert(e_key);
        loop_edges.push(e_key);

        if let Some(v0) = mesh.vertices.get(start_v0) {
            loop_pts.push(v0.position);
        }
        if let Some(v1) = mesh.vertices.get(start_v1) {
            loop_pts.push(v1.position);
            if let Some(v0) = mesh.vertices.get(start_v0) {
                loop_length += (v1.position - v0.position).length();
            }
        }

        // Trace forward from start_v1
        let mut curr_v = start_v1;
        let mut is_closed = false;

        loop {
            let next_cand = adj
                .get(&curr_v)
                .and_then(|neighbors| neighbors.iter().find(|(_, ek)| !visited_edges.contains(ek)));

            if let Some(&(next_v, next_ek)) = next_cand {
                visited_edges.insert(next_ek);
                loop_edges.push(next_ek);

                if let Some(nv) = mesh.vertices.get(next_v) {
                    if let Some(&last_p) = loop_pts.last() {
                        loop_length += (nv.position - last_p).length();
                    }
                    if next_v == start_v0 {
                        is_closed = true;
                        break;
                    }
                    loop_pts.push(nv.position);
                }
                curr_v = next_v;

                if loop_edges.len() > silhouette_edges.len() {
                    break;
                }
            } else {
                break;
            }
        }

        total_perimeter += loop_length;
        parting_loops.push(PartingLoop {
            points: loop_pts,
            edge_keys: loop_edges,
            perimeter_length: loop_length,
            is_closed,
        });
    }

    PartingLineReport {
        total_silhouette_edges: silhouette_edges.len(),
        total_perimeter_length: total_perimeter,
        loops: parting_loops,
        pull_direction: pull_dir,
    }
}

fn compute_face_normal(mesh: &Mesh, f_key: crate::mesh::FaceKey) -> Vec3 {
    let face = match mesh.faces.get(f_key) {
        Some(f) => f,
        None => return Vec3::Z,
    };
    let mut pts = Vec::new();
    let mut curr = face.half_edge;
    let mut count = 0;
    while let Some(he) = mesh.half_edges.get(curr) {
        if let Some(v) = mesh.vertices.get(he.origin) {
            pts.push(v.position);
        }
        curr = he.next;
        count += 1;
        if curr == face.half_edge || count > 32 {
            break;
        }
    }
    if pts.len() < 3 {
        return Vec3::Z;
    }
    let p0 = pts[0];
    let mut norm = Vec3::ZERO;
    for i in 1..pts.len() - 1 {
        norm += (pts[i] - p0).cross(pts[i + 1] - p0);
    }
    if norm.length_squared() > 1e-8 {
        norm.normalize()
    } else {
        Vec3::Z
    }
}
