//! Morph Target / Shape Key System.
//!
//! Implements ZBrush-style Morph Targets: snapshot the current mesh state,
//! sculpt freely, then blend or erase strokes back toward the stored baseline
//! for non-destructive shape blending and undo-free corrections.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

/// A single named sculpt morph target storing per-vertex baseline positions.
#[derive(Debug, Clone)]
pub struct SculptMorphTarget {
    pub id: u64,
    pub name: String,
    /// Blend contribution weight (0.0 = no effect, 1.0 = full target shape).
    pub weight: f32,
    /// Stored baseline vertex positions at the time of snapshot.
    pub positions: HashMap<VertexKey, Vec3>,
}

impl SculptMorphTarget {
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            weight: 0.0,
            positions: HashMap::new(),
        }
    }

    /// Records the current mesh vertex positions into this target's snapshot.
    pub fn snapshot(&mut self, mesh: &Mesh) {
        self.positions.clear();
        for (key, v) in &mesh.vertices {
            self.positions.insert(key, v.position);
        }
    }

    /// Returns the stored baseline position for a vertex, if any.
    #[must_use]
    pub fn baseline(&self, key: VertexKey) -> Option<Vec3> {
        self.positions.get(&key).copied()
    }
}

/// Stack of named sculpt morph targets with per-target blend weights.
#[derive(Debug, Clone, Default)]
pub struct SculptMorphTargetStack {
    targets: Vec<SculptMorphTarget>,
    next_id: u64,
    /// The active target used by the Morph erase brush.
    pub active_id: Option<u64>,
}

impl SculptMorphTargetStack {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new sculpt morph target by snapshotting the current mesh state.
    pub fn record(&mut self, name: &str, mesh: &Mesh) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut target = SculptMorphTarget::new(id, name);
        target.snapshot(mesh);
        self.targets.push(target);
        self.active_id = Some(id);
        id
    }

    pub fn len(&self) -> usize {
        self.targets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    pub fn targets(&self) -> &[SculptMorphTarget] {
        &self.targets
    }

    pub fn targets_mut(&mut self) -> &mut [SculptMorphTarget] {
        &mut self.targets
    }

    #[must_use]
    pub fn get_mut(&mut self, id: u64) -> Option<&mut SculptMorphTarget> {
        self.targets.iter_mut().find(|t| t.id == id)
    }

    #[must_use]
    pub fn active(&self) -> Option<&SculptMorphTarget> {
        self.active_id
            .and_then(|id| self.targets.iter().find(|t| t.id == id))
    }

    pub fn remove(&mut self, id: u64) -> bool {
        if let Some(pos) = self.targets.iter().position(|t| t.id == id) {
            self.targets.remove(pos);
            if self.active_id == Some(id) {
                self.active_id = self.targets.last().map(|t| t.id);
            }
            true
        } else {
            false
        }
    }

    /// Evaluates the net morph displacement for `key` relative to `current_pos` across weighted targets.
    pub fn evaluate_displacement(&self, key: VertexKey, current_pos: Vec3) -> Vec3 {
        let mut total = Vec3::ZERO;
        for target in &self.targets {
            if target.weight.abs() < 1e-6 {
                continue;
            }
            if let Some(baseline) = target.baseline(key) {
                total += (baseline - current_pos) * target.weight;
            }
        }
        total
    }

    /// Applies all weighted morph targets to the mesh.
    pub fn apply_to_mesh(&self, mesh: &mut Mesh) {
        let pairs: Vec<(VertexKey, Vec3)> = mesh
            .vertices
            .iter()
            .map(|(k, v)| (k, v.position))
            .collect();
        for (key, cur) in pairs {
            let disp = self.evaluate_displacement(key, cur);
            if disp.length_squared() > 1e-10 {
                if let Some(v) = mesh.vertices.get_mut(key) {
                    v.position += disp;
                }
            }
        }
        mesh.update_normals();
    }
}


impl Mesh {
    /// Morph Erase brush: pulls vertices within `radius` toward the sculpt morph target's baseline.
    /// Erases sculpt strokes in the brush area by blending back toward the stored snapshot.
    pub fn apply_morph_erase(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength: f32,
        target: &SculptMorphTarget,
    ) -> usize {
        let r = radius.max(1e-4);
        let str = strength.clamp(0.0, 1.0);
        let mut affected = Vec::new();

        for (vk, v) in &self.vertices {
            let dist = (v.position - hit_point).length();
            if dist > r {
                continue;
            }
            let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if unmasked < 1e-5 {
                continue;
            }
            let t = dist / r;
            let m = 1.0 - t;
            let falloff = m * m * (3.0 - 2.0 * m);
            affected.push((vk, falloff * unmasked));
        }

        let count = affected.len();
        for (vk, weight) in affected {
            if let Some(baseline) = target.baseline(vk) {
                if let Some(v) = self.vertices.get_mut(vk) {
                    let alpha = (str * weight).clamp(0.0, 1.0);
                    v.position = v.position.lerp(baseline, alpha);
                }
            }
        }

        if count > 0 {
            self.update_normals();
        }
        count
    }

    /// Blends the entire mesh toward a sculpt morph target by `factor` (0.0 = no change, 1.0 = full).
    pub fn blend_to_morph_target(&mut self, target: &SculptMorphTarget, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        let keys_and_baselines: Vec<(VertexKey, Vec3)> = self
            .vertices
            .keys()
            .filter_map(|k| target.positions.get(&k).map(|&b| (k, b)))
            .collect();
        for (key, baseline) in keys_and_baselines {
            if let Some(v) = self.vertices.get_mut(key) {
                v.position = v.position.lerp(baseline, f);
            }
        }
        self.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_sculpt_morph_target_snapshot_and_erase() {
        let mut mesh = Primitives::create_cube(2.0);
        let mut stack = SculptMorphTargetStack::new();
        let _id = stack.record("Base Shape", &mesh);

        let first_key = mesh.vertices.keys().next().unwrap();
        let orig_y = mesh.vertices[first_key].position.y;
        mesh.vertices.get_mut(first_key).unwrap().position.y += 1.5;

        let target = stack.active().unwrap();
        let affected =
            mesh.apply_morph_erase(mesh.vertices[first_key].position, 2.0, 1.0, target);
        assert!(affected > 0);
        assert!(mesh.vertices[first_key].position.y < orig_y + 1.5);
    }

    #[test]
    fn test_sculpt_morph_target_stack_weights() {
        let mesh = Primitives::create_cube(2.0);
        let mut stack = SculptMorphTargetStack::new();
        let id = stack.record("Target A", &mesh);
        stack.get_mut(id).unwrap().weight = 0.5;
        assert_eq!(stack.len(), 1);
        let t = stack.active().unwrap();
        assert!((t.weight - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_sculpt_morph_target_remove() {
        let mesh = Primitives::create_cube(2.0);
        let mut stack = SculptMorphTargetStack::new();
        let id1 = stack.record("T1", &mesh);
        let _id2 = stack.record("T2", &mesh);
        assert_eq!(stack.len(), 2);
        stack.remove(id1);
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn test_blend_to_sculpt_morph_target_full() {
        let mesh = Primitives::create_cube(2.0);
        let mut stack = SculptMorphTargetStack::new();
        let id = stack.record("Base", &mesh);
        let mut deformed = mesh.clone();
        let first_key = deformed.vertices.keys().next().unwrap();
        deformed.vertices.get_mut(first_key).unwrap().position.y += 2.0;
        let orig_y = mesh.vertices[first_key].position.y;
        let target = stack.get_mut(id).unwrap();
        target.snapshot(&mesh);
        deformed.blend_to_morph_target(target, 1.0);
        assert!((deformed.vertices[first_key].position.y - orig_y).abs() < 1e-5);
    }
}
