//! Non-Destructive Digital Sculpting Layers & Morph Blend Engine.
//!
//! Provides a professional Mudbox / ZBrush-style layer stack for 3D sculpting.
//! Allows artists to sculpt details (facial wrinkles, scales, micro-relief, cloth folds)
//! on independent layers with real-time opacity control, blend modes, mute/solo toggles,
//! and non-destructive baking/flattening.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

/// Blend modes for non-destructive sculpt layer composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SculptLayerBlendMode {
    /// Linearly adds displacement deltas scaled by layer opacity: p + sum(d * opacity).
    #[default]
    Additive,
    /// Inverts the displacement deltas, carving inward: p - sum(d * opacity).
    Subtractive,
    /// Multiplicative amplification of surface relief.
    Multiply,
    /// Overwrites underlying displacements by interpolating toward this layer.
    Replace,
}

/// A single non-destructive sculpting layer storing per-vertex differential displacements.
#[derive(Debug, Clone)]
pub struct SculptLayer {
    /// Unique identifier for this layer.
    pub id: u64,
    /// Human-readable label (e.g., "Pores", "Secondary Folds", "Expression Smile").
    pub name: String,
    /// Layer contribution intensity, typically in 0.0..=1.0 (can be overdriven or negative).
    pub opacity: f32,
    /// When true, this layer is bypassed during evaluation without deleting its deltas.
    pub is_muted: bool,
    /// When true, only soloed layers are evaluated.
    pub is_solo: bool,
    /// Composition blend equation.
    pub blend_mode: SculptLayerBlendMode,
    /// Map of base mesh vertex key to local 3D displacement vector.
    pub deltas: HashMap<VertexKey, Vec3>,
}

impl SculptLayer {
    /// Creates a new empty sculpt layer with the given ID and name.
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            opacity: 1.0,
            is_muted: false,
            is_solo: false,
            blend_mode: SculptLayerBlendMode::Additive,
            deltas: HashMap::new(),
        }
    }

    /// Records or updates a vertex displacement delta vector.
    pub fn set_delta(&mut self, key: VertexKey, delta: Vec3) {
        if delta.length_squared() > 1e-12 {
            self.deltas.insert(key, delta);
        } else {
            self.deltas.remove(&key);
        }
    }

    /// Retrieves the displacement delta for a given vertex key.
    pub fn get_delta(&self, key: VertexKey) -> Vec3 {
        self.deltas.get(&key).copied().unwrap_or(Vec3::ZERO)
    }

    /// Accumulates an additional displacement onto this layer (e.g. from a brush stroke).
    pub fn add_delta(&mut self, key: VertexKey, additional: Vec3) {
        let existing = self.get_delta(key);
        self.set_delta(key, existing + additional);
    }

    /// Clears all displacement data on this layer while preserving its settings.
    pub fn clear(&mut self) {
        self.deltas.clear();
    }
}

/// Stack of sculpting layers managing hierarchy, composition, and mesh baking.
#[derive(Debug, Clone, Default)]
pub struct SculptLayerStack {
    layers: Vec<SculptLayer>,
    next_id: u64,
    active_id: Option<u64>,
}

impl SculptLayerStack {
    /// Creates an empty sculpt layer stack.
    pub fn new() -> Self {
        Self {
            layers: Vec::new(),
            next_id: 1,
            active_id: None,
        }
    }

    /// Adds a new layer to the top of the stack and makes it active.
    pub fn add_layer(&mut self, name: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let layer = SculptLayer::new(id, name);
        self.layers.push(layer);
        self.active_id = Some(id);
        id
    }

    /// Removes a layer by ID. If active, selects adjacent layer.
    pub fn remove_layer(&mut self, id: u64) -> bool {
        if let Some(pos) = self.layers.iter().position(|l| l.id == id) {
            self.layers.remove(pos);
            if self.active_id == Some(id) {
                self.active_id = self.layers.last().map(|l| l.id);
            }
            true
        } else {
            false
        }
    }

    /// Returns the number of layers in the stack.
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Returns true if the layer stack is empty.
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// Returns an immutable slice of all layers in bottom-to-top evaluation order.
    pub fn layers(&self) -> &[SculptLayer] {
        &self.layers
    }

    /// Returns a mutable slice of all layers.
    pub fn layers_mut(&mut self) -> &mut [SculptLayer] {
        &mut self.layers
    }

    /// Retrieves the ID of the currently active sculpt layer.
    #[must_use]
    pub fn active_layer_id(&self) -> Option<u64> {
        self.active_id
    }

    /// Sets the active layer for incoming brush strokes.
    pub fn set_active_layer_id(&mut self, id: u64) -> bool {
        if self.layers.iter().any(|l| l.id == id) {
            self.active_id = Some(id);
            true
        } else {
            false
        }
    }

    /// Returns a reference to the active layer if one exists.
    #[must_use]
    pub fn active_layer(&self) -> Option<&SculptLayer> {
        self.active_id
            .and_then(|id| self.layers.iter().find(|l| l.id == id))
    }

    /// Returns a mutable reference to the active layer.
    #[must_use]
    pub fn active_layer_mut(&mut self) -> Option<&mut SculptLayer> {
        if let Some(id) = self.active_id {
            self.layers.iter_mut().find(|l| l.id == id)
        } else {
            None
        }
    }

    /// Evaluates the net accumulated displacement vector for a vertex across all active layers.
    pub fn evaluate_displacement(&self, key: VertexKey) -> Vec3 {
        let has_any_solo = self.layers.iter().any(|l| l.is_solo);
        let mut total = Vec3::ZERO;

        for layer in &self.layers {
            // Check mute and solo conditions
            if layer.is_muted {
                continue;
            }
            if has_any_solo && !layer.is_solo {
                continue;
            }

            let delta = layer.get_delta(key);
            if delta.length_squared() < 1e-12 {
                continue;
            }

            let eff_opacity = layer.opacity;
            match layer.blend_mode {
                SculptLayerBlendMode::Additive => {
                    total += delta * eff_opacity;
                }
                SculptLayerBlendMode::Subtractive => {
                    total -= delta * eff_opacity;
                }
                SculptLayerBlendMode::Multiply => {
                    let factor = 1.0 + delta.length() * eff_opacity;
                    total *= factor;
                }
                SculptLayerBlendMode::Replace => {
                    total = total.lerp(delta, eff_opacity.clamp(0.0, 1.0));
                }
            }
        }

        total
    }

    /// Evaluates and applies all sculpt layers onto `target_mesh` using positions from `base_mesh`.
    pub fn apply_to_mesh(&self, base_mesh: &Mesh, target_mesh: &mut Mesh) {
        for (key, vertex) in &mut target_mesh.vertices {
            if let Some(base_v) = base_mesh.vertices.get(key) {
                let disp = self.evaluate_displacement(key);
                vertex.position = base_v.position + disp;
            }
        }
        target_mesh.update_normals();
    }

    /// Merges an active layer down onto the layer directly beneath it.
    pub fn merge_down(&mut self, id: u64) -> bool {
        let idx = match self.layers.iter().position(|l| l.id == id) {
            Some(i) if i > 0 => i,
            _ => return false,
        };

        let upper = self.layers.remove(idx);
        let lower = &mut self.layers[idx - 1];

        for (&key, &delta) in &upper.deltas {
            let eff_delta = delta * upper.opacity;
            lower.add_delta(key, eff_delta);
        }

        self.active_id = Some(lower.id);
        true
    }

    /// Flattens all layers into a single base layer, consolidating all sculpting deltas.
    pub fn flatten_all(&mut self, consolidated_name: &str) {
        if self.layers.is_empty() {
            return;
        }

        // Collect all unique vertex keys across all layers
        let mut all_keys = Vec::new();
        for layer in &self.layers {
            for &k in layer.deltas.keys() {
                if !all_keys.contains(&k) {
                    all_keys.push(k);
                }
            }
        }

        let mut consolidated_deltas = HashMap::new();
        for &k in &all_keys {
            let total = self.evaluate_displacement(k);
            if total.length_squared() > 1e-12 {
                consolidated_deltas.insert(k, total);
            }
        }

        self.layers.clear();
        let new_id = self.next_id;
        self.next_id += 1;
        let mut single_layer = SculptLayer::new(new_id, consolidated_name);
        single_layer.deltas = consolidated_deltas;
        self.layers.push(single_layer);
        self.active_id = Some(new_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    use glam::vec3;

    #[test]
    fn test_sculpt_layer_stack_lifecycle() {
        let base = Primitives::create_cube(2.0);
        let vk = base.vertices.keys().next().unwrap();

        let mut stack = SculptLayerStack::new();
        assert!(stack.is_empty());

        let _l1 = stack.add_layer("Base Anatomy");
        let l2 = stack.add_layer("Secondary Wrinkles");
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.active_layer_id(), Some(l2));

        if let Some(active) = stack.active_layer_mut() {
            active.set_delta(vk, vec3(0.0, 1.0, 0.0));
        }

        let disp = stack.evaluate_displacement(vk);
        assert!((disp.y - 1.0).abs() < 1e-6);

        // Opacity scaling test
        stack.layers_mut()[1].opacity = 0.5;
        let disp_half = stack.evaluate_displacement(vk);
        assert!((disp_half.y - 0.5).abs() < 1e-6);

        // Mute test
        stack.layers_mut()[1].is_muted = true;
        let disp_muted = stack.evaluate_displacement(vk);
        assert_eq!(disp_muted, Vec3::ZERO);

        stack.layers_mut()[1].is_muted = false;

        // Add delta to layer 1
        stack.layers_mut()[0].set_delta(vk, vec3(1.0, 0.0, 0.0));
        let combined = stack.evaluate_displacement(vk);
        assert!((combined.x - 1.0).abs() < 1e-6);
        assert!((combined.y - 0.5).abs() < 1e-6);

        // Merge down
        assert!(stack.merge_down(l2));
        assert_eq!(stack.len(), 1);
        let merged_disp = stack.evaluate_displacement(vk);
        assert!((merged_disp.x - 1.0).abs() < 1e-6);
        assert!((merged_disp.y - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_sculpt_layer_apply_to_mesh() {
        let base = Primitives::create_cube(2.0);
        let mut target = base.clone();
        let mut stack = SculptLayerStack::new();
        stack.add_layer("Detail");

        let first_key = base.vertices.keys().next().unwrap();
        let orig_pos = base.vertices[first_key].position;

        stack
            .active_layer_mut()
            .unwrap()
            .set_delta(first_key, vec3(0.0, 0.5, 0.0));
        stack.apply_to_mesh(&base, &mut target);

        assert!((target.vertices[first_key].position.y - (orig_pos.y + 0.5)).abs() < 1e-6);
    }

    #[test]
    fn test_flatten_all_sculpt_layers() {
        let base = Primitives::create_cube(2.0);
        let mut keys = base.vertices.keys();
        let vk1 = keys.next().unwrap();
        let vk2 = keys.next().unwrap();

        let mut stack = SculptLayerStack::new();
        let _l1 = stack.add_layer("Layer 1");
        let _l2 = stack.add_layer("Layer 2");

        stack.layers_mut()[0].set_delta(vk1, vec3(0.0, 1.0, 0.0));
        stack.layers_mut()[1].set_delta(vk2, vec3(0.0, 2.0, 0.0));

        stack.flatten_all("Consolidated Sculpt");
        assert_eq!(stack.len(), 1);
        assert_eq!(stack.layers()[0].name, "Consolidated Sculpt");

        let d1 = stack.evaluate_displacement(vk1);
        let d2 = stack.evaluate_displacement(vk2);
        assert!((d1.y - 1.0).abs() < 1e-6);
        assert!((d2.y - 2.0).abs() < 1e-6);
    }
}
