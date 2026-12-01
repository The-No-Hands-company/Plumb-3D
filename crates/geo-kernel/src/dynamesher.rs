//! DynaMesh Live Remesh (v2.21.0).
//!
//! ZBrush DynaMesh equivalent: voxel-remesh the mesh to restore uniform edge
//! length while projecting sculpted detail (position offsets + vertex colours +
//! sculpt mask) from the original. The result is a new mesh with clean topology
//! that preserves the sculpted form.
//!
//! Unlike `sculpt_dyntopo` (adaptive split/collapse that follows the brush),
//! DynaMesh applies a uniform remesh snapshot that "resets" topology uniformly —
//! typically triggered after every few brush strokes via the ⬡ DynaMesh toggle.
//!
//! # Workflow
//! ```ignore
//! let settings = DynaMeshSettings { resolution: 128, merge_dist: 0.01, strength: 0.8 };
//! let new_mesh = mesh.dynamesher_remesh(&settings);
//! // Replace the active mesh with new_mesh in the scene.
//! ```

use crate::mesh::Mesh;

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct DynaMeshSettings {
    /// Voxel grid resolution (cells along longest axis). Higher = more detail.
    pub resolution: u32,
    /// Vertices within this distance are considered merged (for open mesh closing).
    pub merge_dist: f32,
    /// How strongly sculpted detail from the source is projected onto the new mesh
    /// (0 = only shape from voxels, 1 = full detail projection).
    pub strength: f32,
    /// Search radius for detail projection as a multiple of `1 / resolution`.
    pub search_radius_scale: f32,
}

impl Default for DynaMeshSettings {
    fn default() -> Self {
        Self {
            resolution: 128,
            merge_dist: 0.01,
            strength: 0.8,
            search_radius_scale: 2.5,
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Remesh with uniform topology, projecting sculpt detail from `self`.
    ///
    /// Returns the new mesh. Callers should replace the active mesh in the scene.
    pub fn dynamesher_remesh(&self, settings: &DynaMeshSettings) -> Mesh {
        let mut result = self.sculpt_voxel_remesh(settings.resolution);

        // Project sculpt detail (vertex positions, colours, masks) from source.
        let bbox = self.bounding_box();
        let size = bbox.1 - bbox.0;
        let longest = size.x.max(size.y).max(size.z).max(0.001);
        let search_r = (longest / settings.resolution as f32) * settings.search_radius_scale;

        result.project_detail_from(self, search_r, settings.strength);
        result.transfer_vertex_colors(self, search_r);
        result.transfer_sculpt_mask(self, search_r);
        result.update_normals();
        result
    }

    /// Auto-remesh and replace `self` in-place. Convenience wrapper.
    pub fn dynamesher_apply(&mut self, settings: &DynaMeshSettings) {
        let new_mesh = self.dynamesher_remesh(settings);
        *self = new_mesh;
    }

    /// Estimate the resolution needed to preserve the current mesh's finest detail.
    /// Uses average edge length and the bounding box diagonal.
    pub fn dynamesher_suggest_resolution(&self) -> u32 {
        if self.vertices.is_empty() { return 64; }
        let bbox = self.bounding_box();
        let size = bbox.1 - bbox.0;
        let longest = size.x.max(size.y).max(size.z).max(0.001);
        let face_count = self.faces.len().max(1);
        // Estimate cells needed so each voxel contains ~1-2 faces.
        let target = (face_count as f32).cbrt() * 2.0 / longest;
        (target.ceil() as u32).clamp(32, 512)
    }

}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_dynamesher_produces_mesh() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let settings = DynaMeshSettings { resolution: 32, ..Default::default() };
        let result = mesh.dynamesher_remesh(&settings);
        assert!(result.vertices.len() > 0, "dynamesher should produce vertices");
        assert!(result.faces.len() > 0, "dynamesher should produce faces");
    }

    #[test]
    fn test_dynamesher_suggest_resolution_range() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let res = mesh.dynamesher_suggest_resolution();
        assert!(res >= 32 && res <= 512, "suggested resolution {res} out of range");
    }

    #[test]
    fn test_dynamesher_apply_in_place() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        let settings = DynaMeshSettings { resolution: 24, strength: 0.5, ..Default::default() };
        mesh.dynamesher_apply(&settings);
        assert!(mesh.vertices.len() > 0 && mesh.faces.len() > 0);
    }
}
