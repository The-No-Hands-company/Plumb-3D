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
}
