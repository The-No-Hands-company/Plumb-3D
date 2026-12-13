//! Bounded undo/redo snapshot history for Plumb Painter layer stack edits.

use std::collections::VecDeque;

use crate::layer_stack::LayerStack;

const MAX_HISTORY_ENTRIES: usize = 20;

/// Stores bounded undo/redo snapshots of [`LayerStack`] state.
#[derive(Debug, Default)]
pub struct PainterHistory {
    undo_stack: VecDeque<LayerStack>,
    redo_stack: VecDeque<LayerStack>,
}

impl PainterHistory {
    /// Captures the current stack before a destructive or paint operation.
    pub fn record(&mut self, current: &LayerStack) {
        if self.undo_stack.len() >= MAX_HISTORY_ENTRIES {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(current.clone());
        self.redo_stack.clear();
    }

    /// Reverts `current` to the previous snapshot if available.
    pub fn undo(&mut self, current: &mut LayerStack) -> bool {
        let Some(prev) = self.undo_stack.pop_back() else {
            return false;
        };
        let replaced = std::mem::replace(current, prev);
        self.redo_stack.push_back(replaced);
        current.mark_dirty();
        true
    }

    /// Re-applies the most recently undone snapshot if available.
    pub fn redo(&mut self, current: &mut LayerStack) -> bool {
        let Some(next) = self.redo_stack.pop_back() else {
            return false;
        };
        let replaced = std::mem::replace(current, next);
        self.undo_stack.push_back(replaced);
        current.mark_dirty();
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

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_when_undo_and_redo_should_restore_layer_count() {
        let mut stack = LayerStack::new(64, 64);
        let mut history = PainterHistory::default();

        history.record(&stack);
        stack.add_layer("Wear");
        assert_eq!(stack.layers.len(), 2);

        assert!(history.undo(&mut stack));
        assert_eq!(stack.layers.len(), 1);

        assert!(history.redo(&mut stack));
        assert_eq!(stack.layers.len(), 2);
    }
}
