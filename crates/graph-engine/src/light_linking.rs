//! Light Linking & Light Groups — selective illumination and named group AOVs.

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

/// A named light group that bundles lights into a logical illumination set.
/// Each group can emit to a dedicated AOV channel (render pass) for compositing.
#[derive(Debug, Clone, Default)]
pub struct LightGroup {
    pub name: String,
    pub lights: HashSet<NodeId>,
    pub receivers: HashSet<NodeId>,
    pub exclusive: bool,
    pub aov_enabled: bool,
    pub aov_channel_name: String,
    pub enabled: bool,
}

impl LightGroup {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let aov_channel_name = format!("LG_{}", name);
        Self {
            name,
            lights: HashSet::new(),
            receivers: HashSet::new(),
            exclusive: false,
            aov_enabled: false,
            aov_channel_name,
            enabled: true,
        }
    }

    pub fn add_light(&mut self, light: NodeId) {
        self.lights.insert(light);
    }

    pub fn remove_light(&mut self, light: NodeId) {
        self.lights.remove(&light);
    }

    pub fn add_receiver(&mut self, mesh: NodeId) {
        self.receivers.insert(mesh);
    }

    pub fn remove_receiver(&mut self, mesh: NodeId) {
        self.receivers.remove(&mesh);
    }

    /// Returns `true` if `light` is in this group and allowed to illuminate `mesh`.
    #[must_use]
    pub fn is_linked(&self, light: NodeId, mesh: NodeId) -> bool {
        if !self.enabled || !self.lights.contains(&light) {
            return false;
        }
        if self.receivers.is_empty() {
            return true;
        }
        let contains = self.receivers.contains(&mesh);
        if self.exclusive { !contains } else { contains }
    }
}

/// Registry of named light groups for a scene.
#[derive(Debug, Clone, Default)]
pub struct LightGroupRegistry {
    pub groups: Vec<LightGroup>,
}

impl LightGroupRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, group: LightGroup) -> usize {
        let idx = self.groups.len();
        self.groups.push(group);
        idx
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.groups.len() {
            self.groups.remove(index);
        }
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&LightGroup> {
        self.groups.get(index)
    }

    #[must_use]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut LightGroup> {
        self.groups.get_mut(index)
    }

    #[must_use]
    pub fn get_by_name(&self, name: &str) -> Option<&LightGroup> {
        self.groups.iter().find(|g| g.name == name)
    }

    /// Returns all enabled groups that contain `light`, preserving order.
    #[must_use]
    pub fn groups_for_light(&self, light: NodeId) -> Vec<&LightGroup> {
        self.groups
            .iter()
            .filter(|g| g.enabled && g.lights.contains(&light))
            .collect()
    }

    /// Returns all AOV channel names for groups that have AOV enabled.
    #[must_use]
    pub fn aov_channels(&self) -> Vec<&str> {
        self.groups
            .iter()
            .filter(|g| g.enabled && g.aov_enabled)
            .map(|g| g.aov_channel_name.as_str())
            .collect()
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

    #[test]
    fn test_light_group_when_light_in_group_should_link_receivers() {
        let mut scene = SceneGraph::new();
        let light = scene.add_node(SceneNode::new_transform("Sun", core_math::Transform::IDENTITY));
        let mesh = scene.add_node(SceneNode::new_transform("Cube", core_math::Transform::IDENTITY));
        let other = scene.add_node(SceneNode::new_transform("Other", core_math::Transform::IDENTITY));

        let mut group = LightGroup::new("Key");
        group.add_light(light);
        group.add_receiver(mesh);

        assert!(group.is_linked(light, mesh));
        assert!(!group.is_linked(light, other));
        assert!(!group.is_linked(other, mesh));
    }

    #[test]
    fn test_light_group_registry_aov_channels_should_return_enabled_groups() {
        let mut registry = LightGroupRegistry::new();
        let mut g = LightGroup::new("Fill");
        g.aov_enabled = true;
        registry.add(g);
        let channels = registry.aov_channels();
        assert_eq!(channels, vec!["LG_Fill"]);
    }
}
