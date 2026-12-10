use crate::nodes::traits::GeoNodeOp;
use crate::types::*;

// ---------------------------------------------------------------------------
// 1. AccumulateFieldNode
// ---------------------------------------------------------------------------

/// Running prefix sum of a `Float` field, optionally grouped by a sort domain.
/// Each element `i` in the output equals `sum(input[0..=i])`.
#[derive(Debug, Clone, Default)]
pub struct AccumulateFieldNode;

impl crate::nodes::traits::sealed::Sealed for AccumulateFieldNode {}
impl GeoNodeOp for AccumulateFieldNode {
    fn name(&self) -> &str {
        "Accumulate Field"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Value")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Leading"),
            NodeSocket::field("Trailing"),
            NodeSocket::float("Total", 0.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let values: Vec<f32> = match inputs.first() {
            Some(SocketValue::Field(attr)) => {
                (0..attr.len()).filter_map(|i| attr.get_float(i)).collect()
            }
            Some(sv) => vec![sv.as_float()],
            None => return Ok(vec![
                SocketValue::Field(AttributeContainer::new_float("accumulate_leading", AttributeDomain::Point, Vec::new())),
                SocketValue::Field(AttributeContainer::new_float("accumulate_trailing", AttributeDomain::Point, Vec::new())),
                SocketValue::Float(0.0),
            ]),
        };

        let mut leading = Vec::with_capacity(values.len());
        let mut acc = 0.0_f32;
        for &v in &values {
            leading.push(acc);
            acc += v;
        }
        let total = acc;

        let mut trailing = Vec::with_capacity(values.len());
        let mut acc2 = 0.0_f32;
        for &v in &values {
            acc2 += v;
            trailing.push(acc2);
        }

        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float("accumulate_leading", AttributeDomain::Point, leading)),
            SocketValue::Field(AttributeContainer::new_float("accumulate_trailing", AttributeDomain::Point, trailing)),
            SocketValue::Float(total),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 2. EvaluateAtIndexNode
// ---------------------------------------------------------------------------

/// Samples a single float value from a `Field` at a given integer `Index`.
#[derive(Debug, Clone, Default)]
pub struct EvaluateAtIndexNode;

impl crate::nodes::traits::sealed::Sealed for EvaluateAtIndexNode {}
impl GeoNodeOp for EvaluateAtIndexNode {
    fn name(&self) -> &str {
        "Evaluate at Index"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Value"),
            NodeSocket::int("Index", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Value", 0.0)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let index = inputs.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let value = match inputs.first() {
            Some(SocketValue::Field(attr)) => attr.get_float(index).unwrap_or(0.0),
            Some(sv) => sv.as_float(),
            None => 0.0,
        };
        Ok(vec![SocketValue::Float(value)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 3. NamedAttributeNode
// ---------------------------------------------------------------------------

/// Reads a named vertex-group attribute from the input geometry and emits it as a `Field`.
/// Returns a zero field if the attribute does not exist on the mesh.
#[derive(Debug, Clone)]
pub struct NamedAttributeNode {
    pub attribute_name: String,
}

impl Default for NamedAttributeNode {
    fn default() -> Self {
        Self {
            attribute_name: "Attribute".into(),
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for NamedAttributeNode {}
impl GeoNodeOp for NamedAttributeNode {
    fn name(&self) -> &str {
        "Named Attribute"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Attribute"),
            NodeSocket::boolean("Exists", false),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![
                SocketValue::Field(AttributeContainer::new_float("named_attr", AttributeDomain::Vertex, Vec::new())),
                SocketValue::Boolean(false),
            ]);
        };

        if let Some(group) = mesh.get_vertex_group(&self.attribute_name) {
            let values: Vec<f32> = mesh.vertices.keys().map(|vk| group.get_weight(vk)).collect();
            Ok(vec![
                SocketValue::Field(AttributeContainer::new_float(&self.attribute_name, AttributeDomain::Vertex, values)),
                SocketValue::Boolean(true),
            ])
        } else {
            let zeros = vec![0.0_f32; mesh.vertices.len()];
            Ok(vec![
                SocketValue::Field(AttributeContainer::new_float(&self.attribute_name, AttributeDomain::Vertex, zeros)),
                SocketValue::Boolean(false),
            ])
        }
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 4. IntegerNode
// ---------------------------------------------------------------------------

/// Constant integer input node. Emits a fixed `Int` value downstream.
#[derive(Debug, Clone, Default)]
pub struct IntegerNode {
    pub value: i64,
}

impl IntegerNode {
    #[must_use]
    pub fn new(value: i64) -> Self {
        Self { value }
    }
}

impl crate::nodes::traits::sealed::Sealed for IntegerNode {}
impl GeoNodeOp for IntegerNode {
    fn name(&self) -> &str {
        "Integer"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::int("Value", self.value)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::int("Value", self.value)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs.first().map(|v| v.as_int()).unwrap_or(self.value);
        Ok(vec![SocketValue::Int(val)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 5. BooleanInputNode
// ---------------------------------------------------------------------------

/// Constant boolean input node. Emits a fixed `Boolean` value downstream.
#[derive(Debug, Clone, Default)]
pub struct BooleanInputNode {
    pub value: bool,
}

impl BooleanInputNode {
    #[must_use]
    pub fn new(value: bool) -> Self {
        Self { value }
    }
}

impl crate::nodes::traits::sealed::Sealed for BooleanInputNode {}
impl GeoNodeOp for BooleanInputNode {
    fn name(&self) -> &str {
        "Boolean"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::boolean("Value", self.value)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::boolean("Value", self.value)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs.first().map(|v| v.as_bool()).unwrap_or(self.value);
        Ok(vec![SocketValue::Boolean(val)])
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
    fn test_accumulate_field_when_values_given_should_prefix_sum() {
        let values = vec![1.0_f32, 2.0, 3.0, 4.0];
        let attr = AttributeContainer::new_float("test", AttributeDomain::Point, values);
        let out = AccumulateFieldNode
            .execute(&[SocketValue::Field(attr)])
            .expect("accumulate");
        // leading: [0, 1, 3, 6]
        let leading = out[0].as_field().expect("field");
        assert!((leading.get_float(0).unwrap() - 0.0).abs() < 1e-6);
        assert!((leading.get_float(1).unwrap() - 1.0).abs() < 1e-6);
        assert!((leading.get_float(2).unwrap() - 3.0).abs() < 1e-6);
        // trailing: [1, 3, 6, 10]
        let trailing = out[1].as_field().expect("field");
        assert!((trailing.get_float(3).unwrap() - 10.0).abs() < 1e-6);
        // total
        assert!((out[2].as_float() - 10.0).abs() < 1e-6);
    }

    #[test]
    fn test_evaluate_at_index_when_valid_index_should_return_value() {
        let values = vec![10.0_f32, 20.0, 30.0];
        let attr = AttributeContainer::new_float("test", AttributeDomain::Point, values);
        let out = EvaluateAtIndexNode
            .execute(&[SocketValue::Field(attr), SocketValue::Int(1)])
            .expect("eval at index");
        assert!((out[0].as_float() - 20.0).abs() < 1e-6);
    }

    #[test]
    fn test_named_attribute_when_group_exists_should_return_weights() {
        let mut mesh = Primitives::create_cube(1.0);
        let g = mesh.add_vertex_group("density");
        for vk in mesh.vertices.keys() {
            mesh.vertex_groups[g].set_weight(vk, 0.75);
        }
        let mut node = NamedAttributeNode::default();
        node.attribute_name = "density".into();
        let out = node
            .execute(&[SocketValue::Geometry(Some(mesh))])
            .expect("named attr");
        assert!(out[1].as_bool());
        let field = out[0].as_field().expect("field");
        assert!((field.get_float(0).unwrap() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn test_integer_node_when_default_should_pass_through_value() {
        let node = IntegerNode::new(42);
        let out = node
            .execute(&[SocketValue::Int(42)])
            .expect("integer node");
        assert_eq!(out[0].as_int(), 42);
    }

    #[test]
    fn test_boolean_input_node_when_true_should_output_true() {
        let node = BooleanInputNode::new(true);
        let out = node
            .execute(&[SocketValue::Boolean(true)])
            .expect("boolean input");
        assert!(out[0].as_bool());
    }
}
