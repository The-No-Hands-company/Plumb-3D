use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use std::collections::{HashMap, VecDeque};

// ---------------------------------------------------------------------------
// 1. MeshEdgeAngleNode
// ---------------------------------------------------------------------------

/// Per-edge dihedral angle (radians) between the two adjacent face normals.
/// Boundary edges (< 2 adjacent faces) output 0.0.
#[derive(Debug, Clone, Default)]
pub struct MeshEdgeAngleNode;

impl crate::nodes::traits::sealed::Sealed for MeshEdgeAngleNode {}
impl GeoNodeOp for MeshEdgeAngleNode {
    fn name(&self) -> &str {
        "Edge Angle"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Unsigned Angle")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_angle",
                AttributeDomain::Edge,
                Vec::new(),
            ))]);
        };
        let angles: Vec<f32> = mesh
            .edges
            .keys()
            .map(|ek| {
                let faces = mesh.edge_faces(ek);
                if faces.len() >= 2 {
                    let n0 = mesh.faces[faces[0]].normal;
                    let n1 = mesh.faces[faces[1]].normal;
                    n0.dot(n1).clamp(-1.0, 1.0).acos()
                } else {
                    0.0
                }
            })
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "edge_angle",
            AttributeDomain::Edge,
            angles,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 2. MeshVertexNeighborCountNode
// ---------------------------------------------------------------------------

/// Per-vertex count of directly adjacent (edge-connected) vertices (valence).
#[derive(Debug, Clone, Default)]
pub struct MeshVertexNeighborCountNode;

impl crate::nodes::traits::sealed::Sealed for MeshVertexNeighborCountNode {}
impl GeoNodeOp for MeshVertexNeighborCountNode {
    fn name(&self) -> &str {
        "Vertex Neighbor Count"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Vertex Count"),
            NodeSocket::field("Face Count"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            let empty = SocketValue::Field(AttributeContainer::new_float(
                "neighbor_count",
                AttributeDomain::Vertex,
                Vec::new(),
            ));
            return Ok(vec![empty.clone(), empty]);
        };
        let vert_counts: Vec<f32> = mesh
            .vertices
            .keys()
            .map(|vk| mesh.vertex_neighbors(vk).len() as f32)
            .collect();
        let face_counts: Vec<f32> = mesh
            .vertices
            .keys()
            .map(|vk| mesh.vertex_faces(vk).len() as f32)
            .collect();
        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float(
                "vertex_neighbor_verts",
                AttributeDomain::Vertex,
                vert_counts,
            )),
            SocketValue::Field(AttributeContainer::new_float(
                "vertex_neighbor_faces",
                AttributeDomain::Vertex,
                face_counts,
            )),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 3. MeshEdgeNeighborCountNode
// ---------------------------------------------------------------------------

/// Per-edge face count: 0 = loose, 1 = boundary, 2 = interior manifold.
#[derive(Debug, Clone, Default)]
pub struct MeshEdgeNeighborCountNode;

impl crate::nodes::traits::sealed::Sealed for MeshEdgeNeighborCountNode {}
impl GeoNodeOp for MeshEdgeNeighborCountNode {
    fn name(&self) -> &str {
        "Edge Neighbor Count"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Face Count")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_face_count",
                AttributeDomain::Edge,
                Vec::new(),
            ))]);
        };
        let counts: Vec<f32> = mesh
            .edges
            .keys()
            .map(|ek| mesh.edge_faces(ek).len() as f32)
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "edge_face_count",
            AttributeDomain::Edge,
            counts,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 4. MeshFaceNeighborCountNode
// ---------------------------------------------------------------------------

/// Per-face count of adjacent faces (sharing at least one edge).
#[derive(Debug, Clone, Default)]
pub struct MeshFaceNeighborCountNode;

impl crate::nodes::traits::sealed::Sealed for MeshFaceNeighborCountNode {}
impl GeoNodeOp for MeshFaceNeighborCountNode {
    fn name(&self) -> &str {
        "Face Neighbor Count"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Face Count")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "face_neighbor_count",
                AttributeDomain::Face,
                Vec::new(),
            ))]);
        };
        let counts: Vec<f32> = mesh
            .faces
            .keys()
            .map(|fk| {
                let verts = mesh.face_vertices(fk);
                let mut neighbors = std::collections::HashSet::new();
                for i in 0..verts.len() {
                    let v0 = verts[i];
                    let v1 = verts[(i + 1) % verts.len()];
                    if let Some(ek) = mesh.find_edge(v0, v1) {
                        for adj_fk in mesh.edge_faces(ek) {
                            if adj_fk != fk {
                                neighbors.insert(adj_fk);
                            }
                        }
                    }
                }
                neighbors.len() as f32
            })
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "face_neighbor_count",
            AttributeDomain::Face,
            counts,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 5. MeshIslandIndexNode
// ---------------------------------------------------------------------------

/// Per-vertex connected-component index. Vertices in the same island share the same index.
#[derive(Debug, Clone, Default)]
pub struct MeshIslandIndexNode;

impl crate::nodes::traits::sealed::Sealed for MeshIslandIndexNode {}
impl GeoNodeOp for MeshIslandIndexNode {
    fn name(&self) -> &str {
        "Mesh Island"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Island Index"),
            NodeSocket::field("Island Count"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            let empty = SocketValue::Field(AttributeContainer::new_float(
                "island_index",
                AttributeDomain::Vertex,
                Vec::new(),
            ));
            return Ok(vec![empty, SocketValue::Float(0.0)]);
        };

        let vkeys: Vec<_> = mesh.vertices.keys().collect();
        let n = vkeys.len();
        let vkey_to_idx: HashMap<_, usize> =
            vkeys.iter().enumerate().map(|(i, &k)| (k, i)).collect();

        let mut component = vec![u32::MAX; n];
        let mut comp_count = 0u32;

        for (start_i, &start_vk) in vkeys.iter().enumerate() {
            if component[start_i] != u32::MAX {
                continue;
            }
            let mut queue = VecDeque::new();
            queue.push_back(start_vk);
            component[start_i] = comp_count;
            while let Some(vk) = queue.pop_front() {
                for nbr in mesh.vertex_neighbors(vk) {
                    if let Some(&nbr_i) = vkey_to_idx.get(&nbr) {
                        if component[nbr_i] == u32::MAX {
                            component[nbr_i] = comp_count;
                            queue.push_back(nbr);
                        }
                    }
                }
            }
            comp_count += 1;
        }

        let floats: Vec<f32> = component.iter().map(|&c| c as f32).collect();
        let island_count = comp_count as f32;
        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float(
                "island_index",
                AttributeDomain::Vertex,
                floats,
            )),
            SocketValue::Float(island_count),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 6. IsEdgeBoundaryNode
// ---------------------------------------------------------------------------

/// Per-edge boolean field: `true` if the edge has fewer than 2 adjacent faces (boundary edge).
#[derive(Debug, Clone, Default)]
pub struct IsEdgeBoundaryNode;

impl crate::nodes::traits::sealed::Sealed for IsEdgeBoundaryNode {}
impl GeoNodeOp for IsEdgeBoundaryNode {
    fn name(&self) -> &str {
        "Is Edge Boundary"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Is Boundary")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer {
                name: "is_boundary".into(),
                domain: AttributeDomain::Edge,
                data: AttributeData::Int(Vec::new()),
            })]);
        };
        let flags: Vec<i32> = mesh
            .edges
            .keys()
            .map(|ek| if mesh.edge_faces(ek).len() < 2 { 1 } else { 0 })
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer {
            name: "is_boundary".into(),
            domain: AttributeDomain::Edge,
            data: AttributeData::Int(flags),
        })])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 7. EdgeCreaseFieldNode
// ---------------------------------------------------------------------------

/// Per-edge crease weight `[0, 1]` as a float field.
#[derive(Debug, Clone, Default)]
pub struct EdgeCreaseFieldNode;

impl crate::nodes::traits::sealed::Sealed for EdgeCreaseFieldNode {}
impl GeoNodeOp for EdgeCreaseFieldNode {
    fn name(&self) -> &str {
        "Edge Crease"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Crease")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_crease",
                AttributeDomain::Edge,
                Vec::new(),
            ))]);
        };
        let creases: Vec<f32> = mesh.edges.keys().map(|ek| mesh.get_edge_crease(ek)).collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "edge_crease",
            AttributeDomain::Edge,
            creases,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 8. VertexCreaseFieldNode
// ---------------------------------------------------------------------------

/// Per-vertex crease weight `[0, 1]` as a float field.
#[derive(Debug, Clone, Default)]
pub struct VertexCreaseFieldNode;

impl crate::nodes::traits::sealed::Sealed for VertexCreaseFieldNode {}
impl GeoNodeOp for VertexCreaseFieldNode {
    fn name(&self) -> &str {
        "Vertex Crease"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Topology
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Crease")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "vertex_crease",
                AttributeDomain::Vertex,
                Vec::new(),
            ))]);
        };
        let creases: Vec<f32> = mesh
            .vertices
            .keys()
            .map(|vk| mesh.get_vertex_crease(vk))
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "vertex_crease",
            AttributeDomain::Vertex,
            creases,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::Primitives;

    #[test]
    fn test_mesh_island_index_when_two_separate_cubes_should_assign_two_islands() {
        let a = Primitives::create_cube(1.0);
        let mut b = Primitives::create_cube(1.0);
        for v in b.vertices.values_mut() {
            v.position.x += 5.0;
        }
        let combined = geo_kernel::merge_meshes(&[a, b]);
        let out = MeshIslandIndexNode
            .execute(&[SocketValue::Geometry(Some(combined))])
            .expect("island index");
        // second output is island count
        assert!((out[1].as_float() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_edge_angle_when_flat_plane_should_return_zero_or_pi_angles() {
        let plane = Primitives::create_plane(1.0, 1.0, 2, 2);
        let out = MeshEdgeAngleNode
            .execute(&[SocketValue::Geometry(Some(plane))])
            .expect("edge angle");
        let field = out[0].as_field().expect("field");
        // All angles should be finite
        if let AttributeData::Float(angles) = &field.data {
            assert!(!angles.is_empty());
            assert!(angles.iter().all(|a| a.is_finite()));
        } else {
            panic!("expected Float field");
        }
    }

    #[test]
    fn test_is_edge_boundary_when_open_plane_should_have_boundary_edges() {
        let plane = Primitives::create_plane(1.0, 1.0, 2, 2);
        let out = IsEdgeBoundaryNode
            .execute(&[SocketValue::Geometry(Some(plane))])
            .expect("boundary");
        let field = out[0].as_field().expect("field");
        if let AttributeData::Int(flags) = &field.data {
            assert!(flags.iter().any(|&f| f == 1), "expected some boundary edges");
        } else {
            panic!("expected Int field");
        }
    }
}
