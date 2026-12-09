//! Light Linking & Light Groups (`LightLinkingTable`) for selective illumination.

use crate::NodeId;
use std::collections::{HashMap, HashSet};

/// Maps each light `NodeId` to an inclusive or exclusive set of receiver mesh `NodeId`s.
#[derive(Debug, Clone, Default)]
pub struct LightLinkingTable {
    pub rules: HashMap<NodeId, LightLinkRule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightLinkRule {
    pub inclusive: bool,
    pub receivers: HashSet<NodeId>,
}

impl LightLinkingTable {
    pub fn set_rule(&mut self, light_id: NodeId, inclusive: bool, receivers: HashSet<NodeId>) {
        self.rules.insert(
            light_id,
            LightLinkRule {
                inclusive,
                receivers,
            },
        );
    }

    /// Returns `true` if `light_id` is allowed to illuminate `mesh_id`.
    #[must_use]
    pub fn is_linked(&self, light_id: NodeId, mesh_id: NodeId) -> bool {
        let Some(rule) = self.rules.get(&light_id) else {
            return true;
        };
        let contains = rule.receivers.contains(&mesh_id);
        if rule.inclusive {
            contains
        } else {
            !contains
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SceneGraph, SceneNode};

    #[test]
    fn test_light_linking_when_inclusive_should_only_light_listed_meshes() {
        let mut scene = SceneGraph::new();
        let l = scene.add_node(SceneNode::new_transform("L", core_math::Transform::IDENTITY));
        let m1 = scene.add_node(SceneNode::new_transform("M1", core_math::Transform::IDENTITY));
        let m2 = scene.add_node(SceneNode::new_transform("M2", core_math::Transform::IDENTITY));
        let mut table = LightLinkingTable::default();
        table.set_rule(l, true, HashSet::from([m1]));
        assert!(table.is_linked(l, m1));
        assert!(!table.is_linked(l, m2));
    }
}
