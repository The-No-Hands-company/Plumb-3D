//! Reusable per-frame scratch buffers to eliminate per-frame heap allocations in `render_frame`.

use core_math::{Mat4, Vec3};
use graph_engine::NodeId;
use render_viewport::{GpuLight, SubMeshMaterial};
use std::collections::HashMap;

use super::passes::CurveGlyphData;

/// Per-frame CPU scratchpad whose `Vec` and `HashMap` capacities are retained across frames.
#[derive(Default)]
pub struct RenderFrameScratchpad {
    pub dirty_sim_nodes: Vec<NodeId>,
    pub submesh_materials_storage: HashMap<NodeId, Vec<SubMeshMaterial>>,
    pub custom_texture_requests: Vec<(u64, Option<String>, Option<String>, Option<String>)>,
    pub meshlets_to_render: Vec<(NodeId, Mat4, [f32; 4], [f32; 4])>,
    pub light_glyphs: Vec<(Vec3, Vec3, [f32; 4], u32, bool)>,
    pub camera_glyphs: Vec<(Mat4, f32, f32, bool)>,
    pub joint_glyphs: Vec<(Mat4, f32, f32, bool)>,
    pub curve_glyphs: Vec<CurveGlyphData>,
    pub scene_gpu_lights: Vec<GpuLight>,
}

impl RenderFrameScratchpad {
    /// Clears all scratch collections while preserving allocated heap capacity.
    pub fn clear(&mut self) {
        self.dirty_sim_nodes.clear();
        self.submesh_materials_storage.clear();
        self.custom_texture_requests.clear();
        self.meshlets_to_render.clear();
        self.light_glyphs.clear();
        self.camera_glyphs.clear();
        self.joint_glyphs.clear();
        self.curve_glyphs.clear();
        self.scene_gpu_lights.clear();
    }
}
