//! Sparse 64x64 dirty-tile undo/redo engine for fast low-RAM painting at 2K-8K.

use std::collections::VecDeque;

use geo_kernel::PaintTexture;
use rayon::prelude::*;

use crate::layer_stack::LayerStack;

pub const TILE_SIZE: usize = 64;
const MAX_TILE_HISTORY: usize = 128;

/// Channel or mask targeted by a recorded tile patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileTarget {
    Albedo,
    Roughness,
    Metallic,
    Height,
    Mask,
}

/// Compact pixel diff for one modified `64x64` (or edge-clamped) tile.
#[derive(Debug, Clone)]
pub struct DirtyTilePatch {
    pub layer_index: usize,
    pub target: TileTarget,
    pub origin_x: usize,
    pub origin_y: usize,
    pub width: usize,
    pub height: usize,
    pub old_pixels: Vec<[u8; 4]>,
    pub new_pixels: Vec<[u8; 4]>,
}

/// One undoable stroke entry containing only the tiles modified by that stroke.
#[derive(Debug, Clone)]
pub struct TileUndoEntry {
    pub patches: Vec<DirtyTilePatch>,
}

/// Bounded sparse-tile undo/redo history storing only dirty tiles per stroke.
#[derive(Debug, Default)]
pub struct SparseTileHistory {
    undo_stack: VecDeque<TileUndoEntry>,
    redo_stack: VecDeque<TileUndoEntry>,
}

impl SparseTileHistory {
    /// Captures and stores only the `64x64` tiles that differ between `before` and `after`.
    pub fn record_diff(
        &mut self,
        layer_index: usize,
        target: TileTarget,
        before: &PaintTexture,
        after: &PaintTexture,
    ) -> usize {
        let patches = capture_dirty_tiles(layer_index, target, before, after);
        let count = patches.len();
        if count == 0 {
            return 0;
        }
        if self.undo_stack.len() >= MAX_TILE_HISTORY {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(TileUndoEntry { patches });
        self.redo_stack.clear();
        count
    }

    /// Reverts the most recent dirty-tile patch set onto `stack`.
    pub fn undo(&mut self, stack: &mut LayerStack) -> bool {
        let Some(entry) = self.undo_stack.pop_back() else {
            return false;
        };
        for patch in &entry.patches {
            apply_patch(stack, patch, true);
        }
        self.redo_stack.push_back(entry);
        stack.mark_dirty();
        true
    }

    /// Re-applies the most recently undone dirty-tile patch set onto `stack`.
    pub fn redo(&mut self, stack: &mut LayerStack) -> bool {
        let Some(entry) = self.redo_stack.pop_back() else {
            return false;
        };
        for patch in &entry.patches {
            apply_patch(stack, patch, false);
        }
        self.undo_stack.push_back(entry);
        stack.mark_dirty();
        true
    }

    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

/// Scans `before` vs `after` in parallel `64x64` tiles and returns only changed tiles.
#[must_use]
pub fn capture_dirty_tiles(
    layer_index: usize,
    target: TileTarget,
    before: &PaintTexture,
    after: &PaintTexture,
) -> Vec<DirtyTilePatch> {
    let w = before.width.min(after.width);
    let h = before.height.min(after.height);
    if w == 0 || h == 0 {
        return Vec::new();
    }
    let tiles_x = w.div_ceil(TILE_SIZE);
    let tiles_y = h.div_ceil(TILE_SIZE);
    let coords: Vec<(usize, usize)> = (0..tiles_y)
        .flat_map(|ty| (0..tiles_x).map(move |tx| (tx, ty)))
        .collect();

    coords
        .par_iter()
        .filter_map(|&(tx, ty)| {
            let ox = tx * TILE_SIZE;
            let oy = ty * TILE_SIZE;
            let tw = TILE_SIZE.min(w - ox);
            let th = TILE_SIZE.min(h - oy);

            let mut changed = false;
            'scan: for y in 0..th {
                let row_start = (oy + y) * w + ox;
                for x in 0..tw {
                    if before.data[row_start + x] != after.data[row_start + x] {
                        changed = true;
                        break 'scan;
                    }
                }
            }
            if !changed {
                return None;
            }

            let mut old_pixels = Vec::with_capacity(tw * th);
            let mut new_pixels = Vec::with_capacity(tw * th);
            for y in 0..th {
                let row_start = (oy + y) * w + ox;
                old_pixels.extend_from_slice(&before.data[row_start..row_start + tw]);
                new_pixels.extend_from_slice(&after.data[row_start..row_start + tw]);
            }
            Some(DirtyTilePatch {
                layer_index,
                target,
                origin_x: ox,
                origin_y: oy,
                width: tw,
                height: th,
                old_pixels,
                new_pixels,
            })
        })
        .collect()
}

fn apply_patch(stack: &mut LayerStack, patch: &DirtyTilePatch, use_old: bool) {
    let Some(layer) = stack.layers.get_mut(patch.layer_index) else {
        return;
    };
    let tex = match patch.target {
        TileTarget::Albedo => &mut layer.albedo,
        TileTarget::Roughness => &mut layer.roughness,
        TileTarget::Metallic => &mut layer.metallic,
        TileTarget::Height => &mut layer.height,
        TileTarget::Mask => {
            let Some(mask) = layer.mask.as_mut() else {
                return;
            };
            mask
        }
    };
    let src = if use_old {
        &patch.old_pixels
    } else {
        &patch.new_pixels
    };
    let w = tex.width;
    for y in 0..patch.height {
        let dst_y = patch.origin_y + y;
        if dst_y >= tex.height {
            break;
        }
        let dst_start = dst_y * w + patch.origin_x;
        let src_start = y * patch.width;
        let copy_len = patch.width.min(w.saturating_sub(patch.origin_x));
        tex.data[dst_start..dst_start + copy_len]
            .copy_from_slice(&src[src_start..src_start + copy_len]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_tile_history_when_single_pixel_edited_should_capture_one_tile() {
        let mut stack = LayerStack::new(256, 256);
        let before = stack.layers[0].albedo.clone();
        let orig_px = before.get_pixel(10, 10);
        let edited_px = [255, 0, 128, 255];
        stack.layers[0].albedo.set_pixel(10, 10, edited_px);

        let mut history = SparseTileHistory::default();
        let dirty = history.record_diff(0, TileTarget::Albedo, &before, &stack.layers[0].albedo);
        assert_eq!(dirty, 1);

        assert!(history.undo(&mut stack));
        assert_eq!(stack.layers[0].albedo.get_pixel(10, 10), orig_px);

        assert!(history.redo(&mut stack));
        assert_eq!(stack.layers[0].albedo.get_pixel(10, 10), edited_px);
    }
}
