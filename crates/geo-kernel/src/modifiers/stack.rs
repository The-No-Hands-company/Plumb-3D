use crate::mesh::{Mesh, MeshError};
use std::any::Any;

/// Blanket helper enabling safe runtime downcasting on trait-object modifiers.
pub trait AsAny {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: 'static> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Trait defining a non-destructive parametric geometric modifier (3ds Max style)
pub trait Modifier: std::fmt::Debug + Send + Sync + AsAny {
    fn name(&self) -> &str;
    fn is_enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError>;
}

impl dyn Modifier {
    #[must_use]
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }

    #[must_use]
    pub fn downcast_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut::<T>()
    }
}

/// 3ds Max style Modifier Stack evaluation manager
#[derive(Debug, Default)]
pub struct ModifierStack {
    modifiers: Vec<Box<dyn Modifier>>,
    dirty: bool,
    cached_output: Option<Mesh>,
}

impl ModifierStack {
    pub fn new() -> Self {
        Self {
            modifiers: Vec::new(),
            dirty: true,
            cached_output: None,
        }
    }

    pub fn add_modifier(&mut self, modifier: Box<dyn Modifier>) {
        self.modifiers.push(modifier);
        self.dirty = true;
    }

    pub fn remove_modifier(&mut self, index: usize) -> Box<dyn Modifier> {
        self.dirty = true;
        self.modifiers.remove(index)
    }

    /// Moves a modifier from index `from` to index `to`, reordering the stack.
    pub fn move_modifier(&mut self, from: usize, to: usize) {
        if from < self.modifiers.len() && to < self.modifiers.len() && from != to {
            let m = self.modifiers.remove(from);
            self.modifiers.insert(to, m);
            self.dirty = true;
        }
    }

    /// Swaps the position of two modifiers in the stack.
    pub fn swap_modifiers(&mut self, i: usize, j: usize) {
        if i < self.modifiers.len() && j < self.modifiers.len() && i != j {
            self.modifiers.swap(i, j);
            self.dirty = true;
        }
    }

    pub fn clear(&mut self) {
        self.modifiers.clear();
        self.cached_output = None;
        self.dirty = true;
    }

    pub fn modifiers(&self) -> &[Box<dyn Modifier>] {
        &self.modifiers
    }

    pub fn modifiers_mut(&mut self) -> &mut [Box<dyn Modifier>] {
        self.dirty = true;
        &mut self.modifiers
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Evaluate the stack sequentially from base mesh to final deformed mesh.
    #[must_use = "handle or propagate the result"]
    pub fn evaluate(&mut self, base_mesh: &Mesh) -> Result<&Mesh, MeshError> {
        if self.dirty || self.cached_output.is_none() {
            let mut current_mesh = base_mesh.clone();
            for modifier in &self.modifiers {
                if modifier.is_enabled() {
                    current_mesh = modifier.apply(&current_mesh)?;
                }
            }
            self.cached_output = Some(current_mesh);
            self.dirty = false;
        }

        self.cached_output
            .as_ref()
            .ok_or_else(|| MeshError::InvariantFailed("Modifier stack cache empty".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modifiers::generate::{BevelModifier, SolidifyModifier};

    #[test]
    fn test_modifier_reorder_and_move() {
        let mut stack = ModifierStack::default();
        stack.add_modifier(Box::new(BevelModifier::new(0.1)));
        stack.add_modifier(Box::new(SolidifyModifier::new(0.2)));
        assert_eq!(stack.modifiers()[0].name(), "Bevel");
        assert_eq!(stack.modifiers()[1].name(), "Solidify");

        stack.move_modifier(0, 1);
        assert_eq!(stack.modifiers()[0].name(), "Solidify");
        assert_eq!(stack.modifiers()[1].name(), "Bevel");

        stack.swap_modifiers(0, 1);
        assert_eq!(stack.modifiers()[0].name(), "Bevel");
        assert_eq!(stack.modifiers()[1].name(), "Solidify");
    }
}
