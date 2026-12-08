//! Continuous topological & geometric invariant verification (`Mesh::verify_invariants`).

use crate::mesh::{EdgeKey, FaceKey, HalfEdgeKey, Mesh, VertexKey};
use thiserror::Error;

/// Specific topological or geometric invariant violation detected on a `Mesh`.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TopologyViolation {
    #[error("Non-finite coordinate on vertex {vertex:?}")]
    NonFiniteVertex { vertex: VertexKey },
    #[error("Half-edge {half_edge:?} references missing vertex or next/prev handle")]
    DanglingHalfEdge { half_edge: HalfEdgeKey },
    #[error("Broken next/prev bijection at half-edge {half_edge:?}")]
    BrokenCycle { half_edge: HalfEdgeKey },
    #[error("Twin symmetry or endpoint mismatch between {half_edge:?} and {twin:?}")]
    TwinMismatch {
        half_edge: HalfEdgeKey,
        twin: HalfEdgeKey,
    },
    #[error("Edge {edge:?} references missing or mismatched half-edge")]
    EdgeHalfEdgeMismatch { edge: EdgeKey },
    #[error("Face {face:?} has a degenerate or non-terminating loop")]
    DegenerateFaceLoop { face: FaceKey },
}

impl Mesh {
    /// Verifies half-edge bijection, twin symmetry, finite vertex coordinates, and face-loop
    /// termination across the entire mesh.
    pub fn verify_invariants(&self) -> Result<(), TopologyViolation> {
        for (vk, v) in &self.vertices {
            if !v.position.is_finite() || !v.normal.is_finite() {
                return Err(TopologyViolation::NonFiniteVertex { vertex: vk });
            }
        }

        for (hek, he) in &self.half_edges {
            if !self.vertices.contains_key(he.origin) || !self.vertices.contains_key(he.target) {
                return Err(TopologyViolation::DanglingHalfEdge { half_edge: hek });
            }
            let Some(next_he) = self.half_edges.get(he.next) else {
                return Err(TopologyViolation::DanglingHalfEdge { half_edge: hek });
            };
            if next_he.prev != hek {
                return Err(TopologyViolation::BrokenCycle { half_edge: hek });
            }
            if let Some(twin_he) = self.half_edges.get(he.twin) {
                if twin_he.twin != hek
                    || twin_he.origin != he.target
                    || twin_he.target != he.origin
                {
                    return Err(TopologyViolation::TwinMismatch {
                        half_edge: hek,
                        twin: he.twin,
                    });
                }
            }
        }

        for (ek, edge) in &self.edges {
            let Some(he) = self.half_edges.get(edge.half_edge) else {
                return Err(TopologyViolation::EdgeHalfEdgeMismatch { edge: ek });
            };
            if he.edge != ek {
                return Err(TopologyViolation::EdgeHalfEdgeMismatch { edge: ek });
            }
        }

        let max_steps = self.half_edges.len().max(4);
        for (fk, face) in &self.faces {
            let mut curr = face.half_edge;
            let start = curr;
            let mut count = 0usize;
            loop {
                let Some(he) = self.half_edges.get(curr) else {
                    return Err(TopologyViolation::DegenerateFaceLoop { face: fk });
                };
                count += 1;
                curr = he.next;
                if curr == start {
                    break;
                }
                if count > max_steps {
                    return Err(TopologyViolation::DegenerateFaceLoop { face: fk });
                }
            }
            if count < 3 {
                return Err(TopologyViolation::DegenerateFaceLoop { face: fk });
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Primitives;
    use core_math::Vec3;

    #[test]
    fn test_verify_invariants_when_standard_primitives_should_pass() {
        assert!(Primitives::create_cube(1.0).verify_invariants().is_ok());
        assert!(Primitives::create_uv_sphere(1.0, 12, 8)
            .verify_invariants()
            .is_ok());
        assert!(Primitives::create_plane(2.0, 2.0, 2, 2)
            .verify_invariants()
            .is_ok());
    }

    #[test]
    fn test_verify_invariants_when_nan_vertex_should_return_non_finite_error() {
        let mut cube = Primitives::create_cube(1.0);
        let first_vk = cube.vertices.keys().next().expect("vertex");
        cube.vertices[first_vk].position = Vec3::new(f32::NAN, 0.0, 0.0);
        assert_eq!(
            cube.verify_invariants(),
            Err(TopologyViolation::NonFiniteVertex { vertex: first_vk })
        );
    }
}
