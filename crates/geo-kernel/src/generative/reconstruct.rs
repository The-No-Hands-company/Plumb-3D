//! Solid Surface Reconstruction & Organic Lattice Infill Generator.
//!
//! Extracts smooth, watertight 2-manifold boundary BMesh geometry from continuous
//! density fields $\boldsymbol{\rho}$ and generates organic load-path lattice struts.

use std::collections::{HashMap, HashSet};
use core_math::Vec3;
use crate::fea::TetMesh;
use crate::mesh::Mesh;
use super::config::LatticeConfig;

/// Boundary surface and organic lattice reconstruction engine.
pub struct GenerativeReconstructor;

impl GenerativeReconstructor {
    /// Reconstructs a clean, watertight surface mesh from optimized tetrahedral densities.
    pub fn reconstruct_solid_mesh(
        tet_mesh: &TetMesh,
        element_densities: &[f32],
        solid_threshold: f32,
        preserve_node_indices: &[usize],
        smooth_iterations: usize,
    ) -> Mesh {
        let preserve_set: HashSet<usize> = preserve_node_indices.iter().copied().collect();
        let num_elements = tet_mesh.elements.len();

        // 1. Classify solid vs void tetrahedra
        let mut is_solid = vec![false; num_elements];
        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            let rho = if e < element_densities.len() {
                element_densities[e]
            } else {
                1.0
            };
            let has_preserve = elem.nodes.iter().any(|n| preserve_set.contains(n));
            if rho >= solid_threshold || has_preserve {
                is_solid[e] = true;
            }
        }

        // If no elements met the threshold, fallback to retaining all
        if !is_solid.iter().any(|&s| s) {
            is_solid.fill(true);
        }

        // 2. Extract boundary triangle faces: faces shared by exactly ONE solid tetrahedron
        // A tetrahedron (n0, n1, n2, n3) has 4 triangular faces with outward winding:
        // f0: [n0, n2, n1]
        // f1: [n0, n1, n3]
        // f2: [n1, n2, n3]
        // f3: [n2, n0, n3]
        let mut face_occurrences: HashMap<[usize; 3], (usize, [usize; 3])> = HashMap::new();

        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            if !is_solid[e] {
                continue;
            }

            let [n0, n1, n2, n3] = elem.nodes;
            let faces = [
                [n0, n2, n1],
                [n0, n1, n3],
                [n1, n2, n3],
                [n2, n0, n3],
            ];

            for face in faces {
                let mut sorted = face;
                sorted.sort_unstable();
                let entry = face_occurrences.entry(sorted).or_insert((0, face));
                entry.0 += 1;
            }
        }

        // 3. Assemble surface BMesh
        let mut out_mesh = Mesh::new();
        let mut node_to_vk = HashMap::new();

        for (count, winding) in face_occurrences.values() {
            // Exactly 1 occurrence means it is an exterior boundary face
            if *count == 1 {
                let mut face_vks = Vec::with_capacity(3);
                for &node_idx in winding {
                    let vk = *node_to_vk.entry(node_idx).or_insert_with(|| {
                        let pos = tet_mesh.nodes[node_idx];
                        out_mesh.add_vertex(pos)
                    });
                    face_vks.push(vk);
                }

                if face_vks.len() == 3 && face_vks[0] != face_vks[1] && face_vks[1] != face_vks[2] {
                    let _ = out_mesh.add_face(&face_vks);
                }
            }
        }

        // 4. Optional Laplacian smoothing iterations to round faceted tetrahedral stepping
        if smooth_iterations > 0 {
            Self::laplacian_smooth(&mut out_mesh, smooth_iterations, 0.35);
        }

        out_mesh
    }

    /// Generates organic lattice struts within the transitional density zone.
    pub fn generate_lattice_mesh(
        tet_mesh: &TetMesh,
        element_densities: &[f32],
        lattice_cfg: &LatticeConfig,
    ) -> Mesh {
        let mut out_mesh = Mesh::new();
        let mut edges_seen = HashSet::new();
        let strut_r = (lattice_cfg.strut_thickness_mm * 0.5).max(0.2);

        for (e, elem) in tet_mesh.elements.iter().enumerate() {
            let rho = if e < element_densities.len() {
                element_densities[e]
            } else {
                0.0
            };

            // Lattice generated in transition region
            if rho >= lattice_cfg.void_threshold && rho <= lattice_cfg.solid_threshold {
                let nodes = elem.nodes;
                let elem_edges = [
                    (nodes[0], nodes[1]),
                    (nodes[1], nodes[2]),
                    (nodes[2], nodes[0]),
                    (nodes[0], nodes[3]),
                    (nodes[1], nodes[3]),
                    (nodes[2], nodes[3]),
                ];

                for (n_a, n_b) in elem_edges {
                    let (min_n, max_n) = if n_a < n_b { (n_a, n_b) } else { (n_b, n_a) };
                    if edges_seen.insert((min_n, max_n)) {
                        let p_a = tet_mesh.nodes[min_n];
                        let p_b = tet_mesh.nodes[max_n];
                        Self::append_strut_prism(&mut out_mesh, p_a, p_b, strut_r);
                    }
                }
            }
        }

        out_mesh
    }

    /// Helper: builds a 6-sided cylindrical / prism strut between two 3D points.
    fn append_strut_prism(mesh: &mut Mesh, start: Vec3, end: Vec3, radius: f32) {
        let dir = end - start;
        let len = dir.length();
        if len < 1e-4 {
            return;
        }

        let z_axis = dir / len;
        let arb = if z_axis.x.abs() < 0.8 { Vec3::X } else { Vec3::Y };
        let x_axis = z_axis.cross(arb).normalize();
        let y_axis = z_axis.cross(x_axis).normalize();

        const SEGMENTS: usize = 6;
        let mut ring_a = Vec::with_capacity(SEGMENTS);
        let mut ring_b = Vec::with_capacity(SEGMENTS);

        for i in 0..SEGMENTS {
            let angle = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
            let offset = x_axis * (angle.cos() * radius) + y_axis * (angle.sin() * radius);
            ring_a.push(mesh.add_vertex(start + offset));
            ring_b.push(mesh.add_vertex(end + offset));
        }

        for i in 0..SEGMENTS {
            let next = (i + 1) % SEGMENTS;
            let _ = mesh.add_face(&[ring_a[i], ring_a[next], ring_b[next], ring_b[i]]);
        }
    }

    /// Laplacian smoothing of surface mesh vertices.
    fn laplacian_smooth(mesh: &mut Mesh, iterations: usize, lambda: f32) {
        for _ in 0..iterations {
            let mut deltas = HashMap::new();

            for (vk, vert) in &mesh.vertices {
                let mut sum_neighbor_pos = Vec3::ZERO;
                let mut count = 0.0f32;

                for neighbor_vk in mesh.vertex_neighbors(vk) {
                    if let Some(nv) = mesh.vertices.get(neighbor_vk) {
                        sum_neighbor_pos += nv.position;
                        count += 1.0;
                    }
                }

                if count > 0.0 {
                    let avg = sum_neighbor_pos / count;
                    let delta = (avg - vert.position) * lambda;
                    deltas.insert(vk, delta);
                }
            }

            for (vk, delta) in deltas {
                if let Some(vert) = mesh.vertices.get_mut(vk) {
                    vert.position += delta;
                }
            }
        }
    }
}
