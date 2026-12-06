//! Non-destructive Weighted Normals / Auto-Smooth Modifier for hard-surface high-poly shading.

use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use serde::{Deserialize, Serialize};

/// Shading mode used by `AutoSmoothModifier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoSmoothMode {
    AreaWeighted,
    CreaseWeighted,
    Smooth,
    Flat,
}

/// Non-destructive modifier that recomputes vertex shading normals.
#[derive(Debug, Clone)]
pub struct AutoSmoothModifier {
    pub name: String,
    pub mode: AutoSmoothMode,
    pub enabled: bool,
}

impl AutoSmoothModifier {
    #[must_use]
    pub fn new(mode: AutoSmoothMode) -> Self {
        Self {
            name: "Weighted Normals".to_string(),
            mode,
            enabled: true,
        }
    }
}

impl Default for AutoSmoothModifier {
    fn default() -> Self {
        Self::new(AutoSmoothMode::AreaWeighted)
    }
}

impl Modifier for AutoSmoothModifier {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        match self.mode {
            AutoSmoothMode::AreaWeighted => out.apply_weighted_normals(),
            AutoSmoothMode::CreaseWeighted => out.crease_weighted_normals(),
            AutoSmoothMode::Smooth => out.set_smooth_shading(),
            AutoSmoothMode::Flat => out.set_flat_shading(),
        }
        Ok(out)
    }
}
