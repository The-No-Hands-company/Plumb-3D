//! Per-stroke sculpt history ring buffer (v2.6.0).
//!
//! Records full mesh snapshots (positions, colours, masks) before each brush
//! stroke so the user can step backward without touching the main undo stack.
//! Capped at `capacity` entries; oldest entries are evicted automatically.

use std::collections::{HashMap, VecDeque};

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

/// A lightweight snapshot of all per-vertex data that sculpting modifies.
#[derive(Debug, Clone)]
pub struct StrokeSnapshot {
    positions: HashMap<VertexKey, Vec3>,
    colors: HashMap<VertexKey, [f32; 4]>,
    masks: HashMap<VertexKey, f32>,
}

impl StrokeSnapshot {
    fn from_mesh(mesh: &Mesh) -> Self {
        let mut positions = HashMap::with_capacity(mesh.vertices.len());
        let mut colors = HashMap::with_capacity(mesh.vertices.len());
        let mut masks = HashMap::with_capacity(mesh.vertices.len());
        for (vk, v) in &mesh.vertices {
            positions.insert(vk, v.position);
            colors.insert(vk, v.color);
            masks.insert(vk, v.sculpt_mask);
        }
        Self { positions, colors, masks }
    }

    fn apply_to_mesh(&self, mesh: &mut Mesh) {
        for (&vk, &pos) in &self.positions {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
        for (&vk, &col) in &self.colors {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                v.color = col;
            }
        }
        for (&vk, &mask) in &self.masks {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                v.sculpt_mask = mask;
            }
        }
        mesh.update_normals();
    }
}

/// Ring buffer of `StrokeSnapshot`s for per-stroke sculpt undo.
#[derive(Debug, Clone)]
pub struct SculptHistory {
    snapshots: VecDeque<StrokeSnapshot>,
    capacity: usize,
}

impl Default for SculptHistory {
    fn default() -> Self {
        Self::new(32)
    }
}

impl SculptHistory {
    /// Creates a history buffer that holds at most `capacity` snapshots.
    pub fn new(capacity: usize) -> Self {
        Self {
            snapshots: VecDeque::with_capacity(capacity.min(256)),
            capacity: capacity.max(1),
        }
    }

    /// Saves the current mesh state before a stroke is applied.
    /// Evicts the oldest snapshot when at capacity.
    pub fn push(&mut self, mesh: &Mesh) {
        if self.snapshots.len() >= self.capacity {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(StrokeSnapshot::from_mesh(mesh));
    }

    /// Restores the mesh to the last saved snapshot. Returns `true` on success.
    pub fn undo(&mut self, mesh: &mut Mesh) -> bool {
        if let Some(snap) = self.snapshots.pop_back() {
            snap.apply_to_mesh(mesh);
            true
        } else {
            false
        }
    }

    /// Clears all stored snapshots without modifying the mesh.
    pub fn clear(&mut self) {
        self.snapshots.clear();
    }

    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_sculpt_history_push_and_undo() {
        let original = Primitives::create_cube(2.0);
        let mut mesh = original.clone();
        let mut history = SculptHistory::new(8);

        history.push(&mesh);
        // Deform the mesh
        let vk = mesh.vertices.keys().next().unwrap();
        let orig_y = mesh.vertices[vk].position.y;
        mesh.vertices.get_mut(vk).unwrap().position.y += 5.0;

        assert!((mesh.vertices[vk].position.y - (orig_y + 5.0)).abs() < 1e-5);

        let restored = history.undo(&mut mesh);
        assert!(restored);
        assert!((mesh.vertices[vk].position.y - orig_y).abs() < 1e-5);
    }

    #[test]
    fn test_sculpt_history_capacity_eviction() {
        let mesh = Primitives::create_cube(2.0);
        let mut history = SculptHistory::new(4);
        for _ in 0..6 {
            history.push(&mesh);
        }
        assert_eq!(history.len(), 4);
    }

    #[test]
    fn test_sculpt_history_undo_empty_returns_false() {
        let mut mesh = Primitives::create_cube(2.0);
        let mut history = SculptHistory::new(8);
        assert!(!history.undo(&mut mesh));
    }
}
