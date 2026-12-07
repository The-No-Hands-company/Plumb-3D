use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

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

/// Blanket helper enabling safe runtime cloning on trait-object modifiers.
pub trait ModifierClone {
    fn clone_box(&self) -> Box<dyn Modifier>;
}

impl<T: Modifier + Clone + 'static> ModifierClone for T {
    fn clone_box(&self) -> Box<dyn Modifier> {
        Box::new(self.clone())
    }
}

/// Trait defining a non-destructive parametric geometric modifier (3ds Max style)
pub trait Modifier: std::fmt::Debug + Send + Sync + AsAny + ModifierClone {
    fn name(&self) -> &str;
    fn is_enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError>;

    /// Deterministic hash of modifier parameters for stage-cache invalidation.
    fn params_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        format!("{self:?}").hash(&mut hasher);
        hasher.finish()
    }

    /// Evaluates on a multi-representation `GeometryPayload` (defaults to HalfEdge fallback).
    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        let mesh = input.to_half_edge_cow()?;
        let out = self.apply(&mesh)?;
        Ok(GeometryPayload::HalfEdge(Arc::new(out)))
    }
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

#[derive(Debug, Clone)]
struct StageCacheEntry {
    input_hash: u64,
    params_hash: u64,
    output_hash: u64,
    output: Arc<GeometryPayload>,
}

/// 3ds Max style Modifier Stack evaluation manager with per-stage CoW caching.
#[derive(Debug, Default)]
pub struct ModifierStack {
    modifiers: Vec<Box<dyn Modifier>>,
    dirty: bool,
    cached_output: Option<Mesh>,
    stage_cache: Vec<Option<StageCacheEntry>>,
}

impl ModifierStack {
    pub fn new() -> Self {
        Self {
            modifiers: Vec::new(),
            dirty: true,
            cached_output: None,
            stage_cache: Vec::new(),
        }
    }

    pub fn add_modifier(&mut self, modifier: Box<dyn Modifier>) {
        self.modifiers.push(modifier);
        self.stage_cache.push(None);
        self.dirty = true;
    }

    pub fn remove_modifier(&mut self, index: usize) -> Box<dyn Modifier> {
        self.dirty = true;
        if index < self.stage_cache.len() {
            self.stage_cache.remove(index);
        }
        self.modifiers.remove(index)
    }

    /// Moves a modifier from index `from` to index `to`, reordering the stack.
    pub fn move_modifier(&mut self, from: usize, to: usize) {
        if from < self.modifiers.len() && to < self.modifiers.len() && from != to {
            let m = self.modifiers.remove(from);
            self.modifiers.insert(to, m);
            self.stage_cache.clear();
            self.dirty = true;
        }
    }

    /// Swaps the position of two modifiers in the stack.
    pub fn swap_modifiers(&mut self, i: usize, j: usize) {
        if i < self.modifiers.len() && j < self.modifiers.len() && i != j {
            self.modifiers.swap(i, j);
            self.stage_cache.clear();
            self.dirty = true;
        }
    }

    pub fn clear(&mut self) {
        self.modifiers.clear();
        self.stage_cache.clear();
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

    /// Evaluates the stack using per-stage `(input_hash, params_hash)` CoW caching.
    /// Tweaking modifier #N reuses cached `Arc<GeometryPayload>` outputs for stages 0..N.
    #[must_use = "handle or propagate the result"]
    pub fn evaluate_payload(
        &mut self,
        base: &GeometryPayload,
    ) -> Result<Arc<GeometryPayload>, MeshError> {
        if self.stage_cache.len() != self.modifiers.len() {
            self.stage_cache.resize(self.modifiers.len(), None);
        }

        let mut current = Arc::new(base.clone());
        let mut current_hash = base.content_hash();

        for (idx, modifier) in self.modifiers.iter().enumerate() {
            if !modifier.is_enabled() {
                continue;
            }
            let p_hash = modifier.params_hash();
            if let Some(entry) = &self.stage_cache[idx] {
                if entry.input_hash == current_hash && entry.params_hash == p_hash {
                    current = Arc::clone(&entry.output);
                    current_hash = entry.output_hash;
                    continue;
                }
            }
            let in_hash = current_hash;
            let next_payload = Arc::new(modifier.evaluate_payload(&current)?);
            current_hash = next_payload.content_hash();
            self.stage_cache[idx] = Some(StageCacheEntry {
                input_hash: in_hash,
                params_hash: p_hash,
                output_hash: current_hash,
                output: Arc::clone(&next_payload),
            });
            current = next_payload;
        }

        self.dirty = false;
        Ok(current)
    }

    /// Returns the cached stage output for `index` if populated (for diagnostics/tests).
    #[must_use]
    pub fn cached_stage_payload(&self, index: usize) -> Option<Arc<GeometryPayload>> {
        self.stage_cache
            .get(index)
            .and_then(|e| e.as_ref().map(|c| Arc::clone(&c.output)))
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

    #[test]
    fn test_stage_cache_reuses_upstream_arc_when_downstream_changes() {
        let cube = crate::primitives::Primitives::create_cube(2.0);
        let base = GeometryPayload::from_half_edge(cube);

        let mut stack = ModifierStack::new();
        stack.add_modifier(Box::new(BevelModifier::new(0.05)));
        stack.add_modifier(Box::new(SolidifyModifier::new(0.1)));

        let _ = stack.evaluate_payload(&base).expect("initial eval");
        let stage0_ptr = stack
            .cached_stage_payload(0)
            .expect("stage 0 cached");

        // Tweak downstream modifier #1 (Solidify) -> stage #0 must keep exact same Arc pointer!
        if let Some(sol) = stack.modifiers_mut()[1].downcast_mut::<SolidifyModifier>() {
            sol.thickness = 0.25;
        }
        let _ = stack.evaluate_payload(&base).expect("re-eval after tweak");
        let stage0_ptr_after = stack
            .cached_stage_payload(0)
            .expect("stage 0 still cached");
        assert!(Arc::ptr_eq(&stage0_ptr, &stage0_ptr_after));
    }

    #[test]
    fn test_soa_deformers_preserve_index_and_uv_arc_sharing() {
        use crate::geometry_payload::SoaMesh;
        use crate::modifiers::deform::{DisplaceModifier, SimpleDeformMethod, SimpleDeformModifier};

        let cube = crate::primitives::Primitives::create_cube(2.0);
        let base_soa = Arc::new(SoaMesh::from_half_edge(&cube));
        let base = GeometryPayload::Soa(Arc::clone(&base_soa));

        let mut stack = ModifierStack::new();
        stack.add_modifier(Box::new(DisplaceModifier::new(0.1, 2.0)));
        stack.add_modifier(Box::new(SimpleDeformModifier::new(
            SimpleDeformMethod::Twist,
            0.5,
        )));

        let out = stack.evaluate_payload(&base).expect("soa deform eval");
        let out_soa = out.as_soa().expect("stays in Soa representation");
        assert!(Arc::ptr_eq(&base_soa.indices, &out_soa.indices));
        assert!(Arc::ptr_eq(&base_soa.uvs, &out_soa.uvs));
        assert!(!Arc::ptr_eq(&base_soa.positions, &out_soa.positions));
    }
}
