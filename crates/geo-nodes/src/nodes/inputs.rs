use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;

#[derive(Debug, Clone)]
pub struct ValueNode {
    pub value: f32,
}

impl Default for ValueNode {
    fn default() -> Self {
        Self { value: 1.0 }
    }
}

impl crate::nodes::traits::sealed::Sealed for ValueNode {}
impl GeoNodeOp for ValueNode {
    fn name(&self) -> &str {
        "Value"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Value", self.value)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Value", self.value)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs.first().map(|v| v.as_float()).unwrap_or(self.value);
        Ok(vec![SocketValue::Float(val)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[derive(Debug, Clone)]
pub struct VectorNode {
    pub value: Vec3,
}

impl Default for VectorNode {
    fn default() -> Self {
        Self { value: Vec3::ZERO }
    }
}

impl crate::nodes::traits::sealed::Sealed for VectorNode {}
impl GeoNodeOp for VectorNode {
    fn name(&self) -> &str {
        "Vector"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Vector", self.value)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Vector", self.value)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs.first().map(|v| v.as_vec3()).unwrap_or(self.value);
        Ok(vec![SocketValue::Vector3(val)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Outputs a per-vertex `Field` (`Vector3`) containing the mesh's vertex positions.
#[derive(Debug, Clone, Default)]
pub struct PositionNode;

impl crate::nodes::traits::sealed::Sealed for PositionNode {}
impl GeoNodeOp for PositionNode {
    fn name(&self) -> &str {
        "Position"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Position")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let vals: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_vector(
            "position",
            AttributeDomain::Point,
            vals,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Outputs a per-vertex `Field` (`Vector3`) containing the mesh's vertex normals.
#[derive(Debug, Clone, Default)]
pub struct NormalNode;

impl crate::nodes::traits::sealed::Sealed for NormalNode {}
impl GeoNodeOp for NormalNode {
    fn name(&self) -> &str {
        "Normal"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Normal")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let vals: Vec<Vec3> = mesh.vertices.values().map(|v| v.normal).collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_vector(
            "normal",
            AttributeDomain::Point,
            vals,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Outputs a per-vertex `Field` (`Float`) containing each vertex's index (`0..N`).
#[derive(Debug, Clone, Default)]
pub struct IndexNode;

impl crate::nodes::traits::sealed::Sealed for IndexNode {}
impl GeoNodeOp for IndexNode {
    fn name(&self) -> &str {
        "Index"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Index")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let vals: Vec<f32> = (0..mesh.vertices.len()).map(|i| i as f32).collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "index",
            AttributeDomain::Point,
            vals,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Outputs a per-face `Field` (`Float`) containing each face's surface area.
#[derive(Debug, Clone, Default)]
pub struct FaceAreaNode;

impl crate::nodes::traits::sealed::Sealed for FaceAreaNode {}
impl GeoNodeOp for FaceAreaNode {
    fn name(&self) -> &str {
        "Face Area"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Area")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let vals: Vec<f32> = mesh
            .faces
            .keys()
            .map(|fk| mesh.face_area(fk))
            .collect();
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "face_area",
            AttributeDomain::Face,
            vals,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Deterministic hashed Random Value node (`Float` scalar + per-point `Field` when geometry is supplied).
#[derive(Debug, Clone, Default)]
pub struct RandomValueNode;

fn hash_u32_to_unit_f32(seed: u32, id: u32) -> f32 {
    let mut x = seed ^ id.wrapping_mul(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

impl crate::nodes::traits::sealed::Sealed for RandomValueNode {}
impl GeoNodeOp for RandomValueNode {
    fn name(&self) -> &str {
        "Random Value"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Min", 0.0),
            NodeSocket::float("Max", 1.0),
            NodeSocket::int("ID", 0),
            NodeSocket::int("Seed", 42),
            NodeSocket::geometry("Geometry"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Value", 0.5),
            NodeSocket::field("Field"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let min_v = inputs.first().map(SocketValue::as_float).unwrap_or(0.0);
        let max_v = inputs.get(1).map(SocketValue::as_float).unwrap_or(1.0);
        let id = inputs.get(2).map(SocketValue::as_int).unwrap_or(0) as u32;
        let seed = inputs.get(3).map(SocketValue::as_int).unwrap_or(42) as u32;
        let scalar = min_v + (max_v - min_v) * hash_u32_to_unit_f32(seed, id);

        let field = if let Some(mesh) = inputs.get(4).and_then(SocketValue::as_geometry) {
            let vals: Vec<f32> = (0..mesh.vertices.len())
                .map(|i| min_v + (max_v - min_v) * hash_u32_to_unit_f32(seed, i as u32))
                .collect();
            AttributeContainer::new_float("random", AttributeDomain::Point, vals)
        } else {
            AttributeContainer::default()
        };

        Ok(vec![SocketValue::Float(scalar), SocketValue::Field(field)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Computes connected-component island index (`0, 1, 2, ...`) per vertex via BFS.
#[derive(Debug, Clone, Default)]
pub struct MeshIslandNode;

impl crate::nodes::traits::sealed::Sealed for MeshIslandNode {}
impl GeoNodeOp for MeshIslandNode {
    fn name(&self) -> &str {
        "Mesh Island"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Island Index"),
            NodeSocket::int("Island Count", 0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![
                SocketValue::Field(AttributeContainer::default()),
                SocketValue::Int(0),
            ]);
        };

        let mut adj: std::collections::HashMap<geo_kernel::VertexKey, Vec<geo_kernel::VertexKey>> =
            std::collections::HashMap::new();
        for he in mesh.half_edges.values() {
            adj.entry(he.origin).or_default().push(he.target);
        }

        let mut island_of: std::collections::HashMap<geo_kernel::VertexKey, usize> =
            std::collections::HashMap::with_capacity(mesh.vertices.len());
        let mut island_count = 0_usize;
        let mut queue = Vec::new();

        for vk in mesh.vertices.keys() {
            if island_of.contains_key(&vk) {
                continue;
            }
            let id = island_count;
            island_count += 1;
            island_of.insert(vk, id);
            queue.clear();
            queue.push(vk);
            let mut head = 0;
            while head < queue.len() {
                let cur = queue[head];
                head += 1;
                if let Some(nbrs) = adj.get(&cur) {
                    for &nbr in nbrs {
                        if let std::collections::hash_map::Entry::Vacant(e) = island_of.entry(nbr) {
                            e.insert(id);
                            queue.push(nbr);
                        }
                    }
                }
            }
        }

        let vals: Vec<f32> = mesh
            .vertices
            .keys()
            .map(|vk| island_of.get(&vk).copied().unwrap_or(0) as f32)
            .collect();

        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float(
                "island_index",
                AttributeDomain::Point,
                vals,
            )),
            SocketValue::Int(island_count as i64),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Provides deterministic scene time in seconds and frames for procedural animation graphs.
#[derive(Debug, Clone)]
pub struct SceneTimeNode {
    pub seconds: f32,
    pub fps: f32,
}

impl Default for SceneTimeNode {
    fn default() -> Self {
        Self {
            seconds: 0.0,
            fps: 24.0,
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for SceneTimeNode {}
impl GeoNodeOp for SceneTimeNode {
    fn name(&self) -> &str {
        "Scene Time"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Seconds", self.seconds),
            NodeSocket::float("FPS", self.fps),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Seconds", self.seconds),
            NodeSocket::float("Frame", self.seconds * self.fps),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let sec = inputs.first().map(|v| v.as_float()).unwrap_or(self.seconds);
        let fps = inputs
            .get(1)
            .map(|v| v.as_float())
            .unwrap_or(self.fps)
            .max(1.0);
        let safe_sec = if sec.is_finite() { sec } else { 0.0 };
        Ok(vec![
            SocketValue::Float(safe_sec),
            SocketValue::Float(safe_sec * fps),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Exposes an object's transform (`Location`, `Rotation`, `Scale`) and optional `Geometry`.
#[derive(Debug, Clone)]
pub struct ObjectInfoNode {
    pub location: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
    pub geometry: Option<geo_kernel::Mesh>,
}

impl Default for ObjectInfoNode {
    fn default() -> Self {
        Self {
            location: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            geometry: None,
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for ObjectInfoNode {}
impl GeoNodeOp for ObjectInfoNode {
    fn name(&self) -> &str {
        "Object Info"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Location", self.location),
            NodeSocket::vector("Rotation", self.rotation),
            NodeSocket::vector("Scale", self.scale),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Location", self.location),
            NodeSocket::vector("Rotation", self.rotation),
            NodeSocket::vector("Scale", self.scale),
            NodeSocket::geometry("Geometry"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let loc = inputs.first().map(|v| v.as_vec3()).unwrap_or(self.location);
        let rot = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(self.rotation);
        let scl = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(self.scale);
        Ok(vec![
            SocketValue::Vector3(loc),
            SocketValue::Vector3(rot),
            SocketValue::Vector3(scl),
            SocketValue::Geometry(self.geometry.clone()),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_value_node_when_seed_and_range_given_should_stay_in_bounds() {
        let node = RandomValueNode;
        let out = node
            .execute(&[
                SocketValue::Float(2.0),
                SocketValue::Float(5.0),
                SocketValue::Int(7),
                SocketValue::Int(99),
            ])
            .expect("random value execute");
        let val = out[0].as_float();
        assert!((2.0..=5.0).contains(&val));
    }

    #[test]
    fn test_scene_time_node_when_seconds_and_fps_given_should_compute_frame() {
        let out = SceneTimeNode::default()
            .execute(&[SocketValue::Float(2.5), SocketValue::Float(30.0)])
            .expect("scene time execute");
        assert!((out[0].as_float() - 2.5).abs() < 1e-6);
        assert!((out[1].as_float() - 75.0).abs() < 1e-6);
    }
}
