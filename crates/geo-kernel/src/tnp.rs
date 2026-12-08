//! L5 Topological Naming Problem (TNP) mitigation:
//! - Fixed-width hashed history provenance (`ProvenanceId`)
//! - First-class design-intent semantic selectors (`SemanticSelector`)
//! - Graceful ambiguous/missing resolution (`TnpLookupOutcome`)

use crate::mesh::{EdgeKey, FaceKey, Mesh};
use core_math::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Fixed-width 64-bit hashed topological lineage identifier (avoids unbounded string chains).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct ProvenanceId(pub u64);

/// Modeling opcode category stamped into hashed provenance lineage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProvenanceOpKind {
    Primitive = 1,
    Extrude = 2,
    Bevel = 3,
    Fillet = 4,
    Boolean = 5,
    LoopCut = 6,
    Subdivide = 7,
    Solidify = 8,
    Mirror = 9,
    Custom = 255,
}

impl ProvenanceId {
    /// Deterministically derives a child `ProvenanceId` from `(parent, op_kind, op_id, local_idx)`.
    #[must_use]
    pub fn derive(
        parent: Self,
        op_kind: ProvenanceOpKind,
        op_id: u64,
        local_index: u32,
    ) -> Self {
        // FNV-1a 64-bit mixing
        let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ parent.0;
        let mix = |acc: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *acc ^= b as u64;
                *acc = acc.wrapping_mul(0x0100_0000_01b3);
            }
        };
        mix(&mut h, &[op_kind as u8]);
        mix(&mut h, &op_id.to_le_bytes());
        mix(&mut h, &local_index.to_le_bytes());
        Self(h)
    }
}

/// Graceful resolution outcome when looking up an upstream topological reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TnpLookupOutcome<K> {
    Resolved(K),
    Ambiguous(Vec<K>),
    Missing,
}

/// Maps live `Mesh` face/edge keys to fixed-width `ProvenanceId` lineage tags.
#[derive(Debug, Clone, Default)]
pub struct ProvenanceTable {
    pub face_to_id: HashMap<FaceKey, ProvenanceId>,
    pub edge_to_id: HashMap<EdgeKey, ProvenanceId>,
}

impl ProvenanceTable {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stamps initial deterministic `ProvenanceId`s for every face and edge of a primitive `mesh`.
    #[must_use]
    pub fn seed_from_mesh(mesh: &Mesh, op_id: u64) -> Self {
        let mut table = Self {
            face_to_id: HashMap::with_capacity(mesh.faces.len()),
            edge_to_id: HashMap::with_capacity(mesh.edges.len()),
        };
        for (idx, fk) in mesh.faces.keys().enumerate() {
            let pid = ProvenanceId::derive(
                ProvenanceId(0),
                ProvenanceOpKind::Primitive,
                op_id,
                idx as u32,
            );
            table.face_to_id.insert(fk, pid);
        }
        for (idx, ek) in mesh.edges.keys().enumerate() {
            let pid = ProvenanceId::derive(
                ProvenanceId(0),
                ProvenanceOpKind::Primitive,
                op_id.wrapping_add(1),
                idx as u32,
            );
            table.edge_to_id.insert(ek, pid);
        }
        table
    }

    /// Resolves a `ProvenanceId` back to live `FaceKey`s without silently picking an arbitrary one
    /// when split into multiple faces.
    #[must_use]
    pub fn resolve_face(&self, target: ProvenanceId) -> TnpLookupOutcome<FaceKey> {
        let matches: Vec<FaceKey> = self
            .face_to_id
            .iter()
            .filter_map(|(&fk, &pid)| if pid == target { Some(fk) } else { None })
            .collect();
        match matches.len() {
            0 => TnpLookupOutcome::Missing,
            1 => TnpLookupOutcome::Resolved(matches[0]),
            _ => TnpLookupOutcome::Ambiguous(matches),
        }
    }

    /// Resolves a `ProvenanceId` back to live `EdgeKey`s.
    #[must_use]
    pub fn resolve_edge(&self, target: ProvenanceId) -> TnpLookupOutcome<EdgeKey> {
        let matches: Vec<EdgeKey> = self
            .edge_to_id
            .iter()
            .filter_map(|(&ek, &pid)| if pid == target { Some(ek) } else { None })
            .collect();
        match matches.len() {
            0 => TnpLookupOutcome::Missing,
            1 => TnpLookupOutcome::Resolved(matches[0]),
            _ => TnpLookupOutcome::Ambiguous(matches),
        }
    }
}

/// Cardinal world axis for semantic queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticAxis {
    X,
    Y,
    Z,
}

impl SemanticAxis {
    #[must_use]
    pub fn component(self, v: Vec3) -> f32 {
        match self {
            Self::X => v.x,
            Self::Y => v.y,
            Self::Z => v.z,
        }
    }
}

/// Design-intent selector resilient to upstream renumbering (CadQuery-inspired).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SemanticSelector {
    HighestFace(SemanticAxis),
    LowestFace(SemanticAxis),
    FacesByNormal { dir: [f32; 3], max_angle_deg: f32 },
    FacesByMaterial(u32),
    SharpEdges { min_angle_deg: f32 },
    ShortEdges { max_length: f32 },
    BoundaryEdges,
}

impl SemanticSelector {
    /// Evaluates face targets on `mesh` according to semantic design intent.
    #[must_use]
    pub fn evaluate_faces(&self, mesh: &Mesh) -> Vec<FaceKey> {
        match self {
            Self::HighestFace(axis) => {
                let best = mesh
                    .faces
                    .keys()
                    .map(|fk| (fk, axis.component(mesh.face_centroid(fk))))
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                best.map(|(fk, _)| vec![fk]).unwrap_or_default()
            }
            Self::LowestFace(axis) => {
                let best = mesh
                    .faces
                    .keys()
                    .map(|fk| (fk, axis.component(mesh.face_centroid(fk))))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                best.map(|(fk, _)| vec![fk]).unwrap_or_default()
            }
            Self::FacesByNormal { dir, max_angle_deg } => {
                let target_dir = Vec3::from_array(*dir).normalize_or_zero();
                if target_dir == Vec3::ZERO {
                    return Vec::new();
                }
                let cos_thresh = max_angle_deg.clamp(0.0, 180.0).to_radians().cos();
                mesh.faces
                    .iter()
                    .filter_map(|(fk, face)| {
                        let n = face.normal.normalize_or_zero();
                        if n.dot(target_dir) >= cos_thresh {
                            Some(fk)
                        } else {
                            None
                        }
                    })
                    .collect()
            }
            Self::FacesByMaterial(mat_id) => mesh
                .faces
                .iter()
                .filter_map(|(fk, face)| {
                    if face.material_id == *mat_id {
                        Some(fk)
                    } else {
                        None
                    }
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Evaluates edge targets on `mesh` according to semantic design intent.
    #[must_use]
    pub fn evaluate_edges(&self, mesh: &Mesh) -> Vec<EdgeKey> {
        match self {
            Self::BoundaryEdges => mesh.select_boundary_edges(),
            Self::ShortEdges { max_length } => {
                let max_sq = max_length.max(0.0).powi(2);
                mesh.edges
                    .iter()
                    .filter_map(|(ek, edge)| {
                        let he = mesh.half_edges.get(edge.half_edge)?;
                        let p0 = mesh.vertices.get(he.origin)?.position;
                        let p1 = mesh.vertices.get(he.target)?.position;
                        if (p1 - p0).length_squared() <= max_sq {
                            Some(ek)
                        } else {
                            None
                        }
                    })
                    .collect()
            }
            Self::SharpEdges { min_angle_deg } => {
                let cos_thresh = min_angle_deg.clamp(0.0, 180.0).to_radians().cos();
                mesh.edges
                    .iter()
                    .filter_map(|(ek, edge)| {
                        let he = mesh.half_edges.get(edge.half_edge)?;
                        let f1 = he.face.and_then(|fk| mesh.faces.get(fk))?;
                        let twin = mesh.half_edges.get(he.twin)?;
                        let f2 = twin.face.and_then(|fk| mesh.faces.get(fk))?;
                        let dot = f1.normal.normalize_or_zero().dot(f2.normal.normalize_or_zero());
                        if dot <= cos_thresh {
                            Some(ek)
                        } else {
                            None
                        }
                    })
                    .collect()
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Primitives;

    #[test]
    fn test_provenance_id_derive_when_same_inputs_should_be_deterministic() {
        let a = ProvenanceId::derive(ProvenanceId(10), ProvenanceOpKind::Bevel, 7, 3);
        let b = ProvenanceId::derive(ProvenanceId(10), ProvenanceOpKind::Bevel, 7, 3);
        let c = ProvenanceId::derive(ProvenanceId(10), ProvenanceOpKind::Bevel, 7, 4);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn test_semantic_selector_when_cube_should_find_top_face_and_sharp_edges() {
        let cube = Primitives::create_cube(2.0);
        let top = SemanticSelector::HighestFace(SemanticAxis::Y).evaluate_faces(&cube);
        assert_eq!(top.len(), 1);
        assert!((cube.face_centroid(top[0]).y - 1.0).abs() < 1e-4);

        let sharp = SemanticSelector::SharpEdges { min_angle_deg: 45.0 }.evaluate_edges(&cube);
        assert_eq!(sharp.len(), 12);
    }

    #[test]
    fn test_provenance_table_when_split_should_report_ambiguous_instead_of_guessing() {
        let cube = Primitives::create_cube(1.0);
        let mut table = ProvenanceTable::seed_from_mesh(&cube, 42);
        let mut iter = cube.faces.keys();
        let f0 = iter.next().expect("f0");
        let f1 = iter.next().expect("f1");
        let shared_pid = table.face_to_id[&f0];
        table.face_to_id.insert(f1, shared_pid);

        assert!(matches!(
            table.resolve_face(shared_pid),
            TnpLookupOutcome::Ambiguous(ref v) if v.len() == 2
        ));
    }
}
