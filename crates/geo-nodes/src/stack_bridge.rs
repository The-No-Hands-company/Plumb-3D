use crate::graph::GeoNodeGraph;
use crate::nodes::traits::sealed::Sealed;
use crate::nodes::{GeoNodeOp, GroupInputNode, GroupOutputNode};
use crate::types::{NodeCategory, NodeGraphError, NodeKey, NodeSocket, SocketValue};
use geo_kernel::modifiers::{Modifier, ModifierStack};
use geo_kernel::Mesh;
use std::any::Any;

/// Bridges any `geo_kernel::modifiers::Modifier` into a `GeoNodeOp` so linear
/// modifier stacks can be exposed and evaluated inside a branching `GeoNodeGraph`.
#[derive(Debug)]
pub struct ModifierAdapterNode {
    pub modifier: Box<dyn Modifier>,
}

impl Clone for ModifierAdapterNode {
    fn clone(&self) -> Self {
        Self {
            modifier: self.modifier.clone_box(),
        }
    }
}

impl ModifierAdapterNode {
    /// Wraps a `Modifier` trait object as a visual node operator.
    #[must_use]
    pub fn new(modifier: Box<dyn Modifier>) -> Self {
        Self { modifier }
    }
}

impl Sealed for ModifierAdapterNode {}

impl GeoNodeOp for ModifierAdapterNode {
    fn name(&self) -> &str {
        self.modifier.name()
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(input_mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        if !self.modifier.is_enabled() {
            return Ok(vec![SocketValue::Geometry(Some(input_mesh.clone()))]);
        }
        let result = self
            .modifier
            .apply(input_mesh)
            .map_err(|err| NodeGraphError::ExecutionError(err.to_string()))?;
        Ok(vec![SocketValue::Geometry(Some(result))])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

impl GeoNodeGraph {
    /// Converts a sequential `ModifierStack` into an equivalent visual `GeoNodeGraph`
    /// (`GroupInputNode -> ModifierAdapterNode* -> GroupOutputNode`).
    #[must_use]
    pub fn from_modifier_stack(stack: &ModifierStack, base_mesh: Option<&Mesh>) -> Self {
        let mut graph = Self::new();
        graph.nodes.clear();
        graph.links.clear();
        graph.output_node = None;

        let input_node = GroupInputNode {
            input_mesh: base_mesh.cloned(),
        };
        let mut prev_key: NodeKey = graph.add_node(Box::new(input_node), [-300.0, 0.0]);

        for (idx, modifier) in stack.modifiers().iter().enumerate() {
            let x = -80.0 + (idx as f32) * 220.0;
            let adapter = ModifierAdapterNode::new(modifier.clone_box());
            let node_key = graph.add_node(Box::new(adapter), [x, 0.0]);
            let _ = graph.link(prev_key, 0, node_key, 0);
            prev_key = node_key;
        }

        let out_x = -80.0 + (stack.modifiers().len() as f32) * 220.0;
        let out_key = graph.add_node(Box::new(GroupOutputNode), [out_x, 0.0]);
        graph.output_node = Some(out_key);
        let _ = graph.link(prev_key, 0, out_key, 0);

        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::modifiers::generate::bevel::BevelModifier;
    use geo_kernel::modifiers::topology::{MirrorAxis, MirrorModifier};
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_from_modifier_stack_when_modifiers_present_should_match_stack_evaluation() {
        let cube = Primitives::create_cube(2.0);
        let mut stack = ModifierStack::new();
        stack.add_modifier(Box::new(BevelModifier::new(0.1)));
        stack.add_modifier(Box::new(MirrorModifier::new(MirrorAxis::X)));

        let expected = stack.evaluate(&cube).expect("stack should evaluate").clone();

        let mut graph = GeoNodeGraph::from_modifier_stack(&stack, Some(&cube));
        let actual = graph
            .evaluate()
            .expect("node graph should evaluate")
            .expect("output mesh should exist");

        assert_eq!(actual.vertices.len(), expected.vertices.len());
        assert_eq!(actual.faces.len(), expected.faces.len());
        assert_eq!(graph.nodes.len(), 4);
    }
}
