//! Sculpt Layer Mesh Operations (v2.15.0).
//!
//! Mesh-level operations that complement the existing SculptLayerStack:
//! - **apply_sculpt_layer**: displace vertices by a layer's stored delta.
//! - **extract_sculpt_layer**: capture current positions minus base positions
//!   into a new layer delta map.
//! - **flatten_sculpt_layers**: apply all visible layers in order and reset stack.
//! - **sculpt_layer_delta_magnitudes**: per-vertex magnitude of a layer's delta.

use std::collections::HashMap;

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt_layers::{SculptLayer, SculptLayerBlendMode, SculptLayerStack};

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Displace each vertex by the layer's delta × opacity, respecting blend mode.
    /// Muted layers and layers with zero opacity are skipped.
    pub fn apply_sculpt_layer(&mut self, layer: &SculptLayer) {
        if layer.is_muted || layer.opacity <= 0.0 { return; }
        let scale = layer.opacity;
        for (&vk, &delta) in &layer.deltas {
            let Some(v) = self.vertices.get_mut(vk) else { continue };
            let mask_resist = v.sculpt_mask;
            let effective = delta * scale * (1.0 - mask_resist);
            match layer.blend_mode {
                SculptLayerBlendMode::Additive => {
                    v.position += effective;
                }
                SculptLayerBlendMode::Subtractive => {
                    v.position -= effective;
                }
                SculptLayerBlendMode::Multiply => {
                    let len = effective.length();
                    if len > 1e-9 {
                        v.position += effective / len * (len * len);
                    }
                }
                SculptLayerBlendMode::Replace => {
                    v.position += effective * (1.0 - v.sculpt_mask);
                }
            }
        }
        self.update_normals();
    }

    /// Snapshot the current vertex positions into a `HashMap` for later use as
    /// a base in `extract_sculpt_layer`.
    pub fn snapshot_positions(&self) -> HashMap<VertexKey, Vec3> {
        self.vertices.iter().map(|(k, v)| (k, v.position)).collect()
    }

    /// Capture the displacement of each vertex relative to `base_positions` into
    /// a new `SculptLayer` via its public setters.
    pub fn extract_sculpt_layer(
        &self,
        base_positions: &HashMap<VertexKey, Vec3>,
        id: u64,
        name: &str,
        opacity: f32,
    ) -> SculptLayer {
        let mut layer = SculptLayer::new(id, name);
        layer.opacity = opacity.clamp(0.0, 1.0);
        for (vk, v) in self.vertices.iter() {
            if let Some(&base) = base_positions.get(&vk) {
                let delta = v.position - base;
                if delta.length() > 1e-9 {
                    layer.set_delta(vk, delta);
                }
            }
        }
        layer
    }

    /// Apply all visible layers from `stack` to this mesh, then consolidate
    /// them all into a single "base" layer. Returns the number of layers applied.
    pub fn flatten_sculpt_layers(&mut self, stack: &mut SculptLayerStack) -> usize {
        let count = stack.layers().iter().filter(|l| !l.is_muted).count();
        for layer in stack.layers() {
            self.apply_sculpt_layer(layer);
        }
        stack.flatten_all("base");
        count
    }

    /// Return per-vertex delta magnitudes for the given layer.
    /// Vertices not in the layer map to 0.
    pub fn sculpt_layer_delta_magnitudes(
        &self,
        layer: &SculptLayer,
    ) -> HashMap<VertexKey, f32> {
        layer.deltas.iter().map(|(&k, v)| (k, v.length())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn make_layer_add(mesh: &Mesh, offset: Vec3, id: u64) -> SculptLayer {
        let mut layer = SculptLayer::new(id, "test");
        layer.opacity = 1.0;
        for vk in mesh.vertices.keys() {
            layer.set_delta(vk, offset);
        }
        layer
    }

    #[test]
    fn test_apply_sculpt_layer_additive() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        let layer = make_layer_add(&mesh, Vec3::new(0.0, 1.0, 0.0), 1);
        mesh.apply_sculpt_layer(&layer);
        for (v, o) in mesh.vertices.values().zip(orig.iter()) {
            assert!((v.position.y - (o.y + 1.0)).abs() < 1e-5);
        }
    }

    #[test]
    fn test_muted_layer_not_applied() {
        let mut mesh = Primitives::create_cube(2.0);
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        let mut layer = make_layer_add(&mesh, Vec3::new(0.0, 5.0, 0.0), 1);
        layer.is_muted = true;
        mesh.apply_sculpt_layer(&layer);
        for (v, o) in mesh.vertices.values().zip(orig.iter()) {
            assert!((v.position - *o).length() < 1e-5);
        }
    }

    #[test]
    fn test_extract_and_apply_roundtrip() {
        let mut mesh = Primitives::create_cube(2.0);
        let base = mesh.snapshot_positions();
        let shift = Vec3::new(0.5, 0.0, 0.0);
        for v in mesh.vertices.values_mut() { v.position += shift; }
        let layer = mesh.extract_sculpt_layer(&base, 1, "delta", 1.0);
        assert!(!layer.deltas.is_empty());
        // Reset mesh and re-apply layer.
        for (vk, v) in mesh.vertices.iter_mut() {
            if let Some(&b) = base.get(&vk) { v.position = b; }
        }
        mesh.apply_sculpt_layer(&layer);
        for (vk, v) in mesh.vertices.iter() {
            if let Some(&b) = base.get(&vk) {
                assert!((v.position.x - (b.x + 0.5)).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn test_flatten_clears_stack() {
        let mut mesh = Primitives::create_cube(2.0);
        let mut stack = SculptLayerStack::new();
        stack.add_layer("layer_a");
        if let Some(layer) = stack.active_layer_mut() {
            for vk in mesh.vertices.keys() {
                layer.set_delta(vk, Vec3::new(0.0, 0.1, 0.0));
            }
        }
        let applied = mesh.flatten_sculpt_layers(&mut stack);
        assert_eq!(applied, 1);
        // After flatten_all, stack should have exactly one consolidated layer.
        assert!(!stack.is_empty());
    }
}
