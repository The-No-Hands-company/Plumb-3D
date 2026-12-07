use crate::nodes::traits::{sealed, GeoNodeOp};
use crate::types::*;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// 1. SetPositionNode
// ---------------------------------------------------------------------------

/// Sets or offsets vertex positions on a mesh, optionally using a `Field` attribute.
///
/// Sockets:
/// - `Geometry`: Input mesh
/// - `Position` (Vector3 or Field): Replacement position when `Use Position` is enabled
/// - `Offset` (Vector3 or Field): Per-vertex or uniform offset added to positions
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetPositionNode {
    pub use_position_override: bool,
}

impl SetPositionNode {
    #[must_use]
    pub fn new(use_position_override: bool) -> Self {
        Self {
            use_position_override,
        }
    }
}

impl sealed::Sealed for SetPositionNode {}
impl GeoNodeOp for SetPositionNode {
    fn name(&self) -> &str {
        "Set Position"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::vector("Position", Vec3::ZERO),
            NodeSocket::vector("Offset", Vec3::ZERO),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let mut out_mesh = mesh.clone();
        let pos_input = inputs.get(1);
        let offset_input = inputs.get(2);

        let pos_field = pos_input.and_then(|v| v.as_field());
        let offset_field = offset_input.and_then(|v| v.as_field());
        let uniform_pos = pos_input.map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let uniform_offset = offset_input.map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);

        for (idx, (_, vert)) in out_mesh.vertices.iter_mut().enumerate() {
            let base = if let Some(field) = pos_field {
                field.get_vector(idx).unwrap_or(vert.position)
            } else if self.use_position_override {
                uniform_pos
            } else {
                vert.position
            };

            let delta = if let Some(field) = offset_field {
                field.get_vector(idx).unwrap_or(Vec3::ZERO)
            } else {
                uniform_offset
            };

            let next = base + delta;
            if next.is_finite() {
                vert.position = next;
            }
        }

        Ok(vec![SocketValue::Geometry(Some(out_mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 2. FlipFacesNode
// ---------------------------------------------------------------------------

/// Reverses face winding and flips face normals on all faces of a mesh.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlipFacesNode;

impl sealed::Sealed for FlipFacesNode {}
impl GeoNodeOp for FlipFacesNode {
    fn name(&self) -> &str {
        "Flip Faces"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };

        let mut out_mesh = mesh.clone();
        let all_faces: Vec<_> = out_mesh.faces.keys().collect();
        out_mesh
            .flip_face_normals(&all_faces)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;

        Ok(vec![SocketValue::Geometry(Some(out_mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 3. MergeByDistanceNode
// ---------------------------------------------------------------------------

/// Welds vertices within `Distance` meters using the spatial-hash weld operator.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MergeByDistanceNode;

impl sealed::Sealed for MergeByDistanceNode {}
impl GeoNodeOp for MergeByDistanceNode {
    fn name(&self) -> &str {
        "Merge by Distance"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Distance", 0.001),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let dist = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.001).max(0.0);
        let welded = mesh
            .weld_vertices_by_distance(dist)
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(welded))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 4. TriangulateNode
// ---------------------------------------------------------------------------

/// Converts all quads and N-gons in a mesh into triangles.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TriangulateNode;

impl sealed::Sealed for TriangulateNode {}
impl GeoNodeOp for TriangulateNode {
    fn name(&self) -> &str {
        "Triangulate"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let mut out_mesh = mesh.clone();
        let all_faces: Vec<_> = out_mesh.faces.keys().collect();
        out_mesh
            .triangulate_faces(
                &all_faces,
                geo_kernel::QuadMethod::Beauty,
                geo_kernel::NgonMethod::EarClipping,
                4,
            )
            .map_err(|e| NodeGraphError::ExecutionError(e.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(out_mesh))])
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
    fn test_set_position_node_when_offset_given_should_translate_vertices() {
        let cube = Primitives::create_cube(1.0);
        let orig_sum: Vec3 = cube.vertices.values().map(|v| v.position).sum();
        let node = SetPositionNode::default();
        let out = node
            .execute(&[
                SocketValue::Geometry(Some(cube.clone())),
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::new(0.0, 2.0, 0.0)),
            ])
            .expect("set position execute");
        let res = out[0].as_geometry().expect("geometry output");
        let new_sum: Vec3 = res.vertices.values().map(|v| v.position).sum();
        let expected_delta = Vec3::new(0.0, 2.0 * cube.vertices.len() as f32, 0.0);
        assert!(((new_sum - orig_sum) - expected_delta).length() < 1e-4);
    }

    #[test]
    fn test_flip_faces_node_when_executed_should_invert_face_normals() {
        let cube = Primitives::create_cube(1.0);
        let first_key = cube.faces.keys().next().expect("cube has faces");
        let orig_normal = cube.faces[first_key].normal;

        let node = FlipFacesNode;
        let out = node
            .execute(&[SocketValue::Geometry(Some(cube))])
            .expect("flip faces execute");
        let res = out[0].as_geometry().expect("geometry output");
        let flipped_normal = res.faces[first_key].normal;
        assert!((orig_normal + flipped_normal).length() < 1e-4);
    }
}
