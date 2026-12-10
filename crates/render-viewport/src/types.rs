use bytemuck::{Pod, Zeroable};
use core_math::Mat4;

/// Viewport surface shading mode (Blender / ZBrush style)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewportShadingMode {
    #[default]
    Studio,
    MatCapRedWax,
    MatCapClay,
    MatCapChrome,
    MatCapCustom,
    NormalInspection,
    Zebra,
    GaussianCurvature,
    MeanCurvature,
    Pbr,
    Rendered,
}

impl ViewportShadingMode {
    pub fn as_shader_id(&self) -> f32 {
        match self {
            Self::Studio => 0.0,
            Self::MatCapRedWax => 1.0,
            Self::MatCapClay => 2.0,
            Self::MatCapChrome => 3.0,
            Self::MatCapCustom => 9.0,
            Self::NormalInspection => 4.0,
            Self::Zebra => 6.0,
            Self::GaussianCurvature => 7.0,
            Self::MeanCurvature => 8.0,
            Self::Pbr | Self::Rendered => 5.0,
        }
    }
}

/// Two-tier DCC viewport lighting mode (Modeling Headlights vs. Scene Lights).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewportLightingMode {
    /// Default 2-light camera-locked modeling rig until real scene lights exist (3ds Max / Houdini style).
    #[default]
    Auto = 0,
    /// Single directional headlight locked to the active camera (Maya / Wings 3D style).
    Headlight = 1,
    /// Two opposite key/fill directional lights locked to the camera so backfaces stay readable.
    TwoLightRig = 2,
    /// Only evaluate placed scene lights (no modeling headlight fallback).
    SceneOnly = 3,
}

impl ViewportLightingMode {
    pub fn as_shader_id(self) -> u32 {
        self as u32
    }
}

/// Viewport Tonemapping Operator (AgX / Filmic ACES / Reinhard / None)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TonemappingMode {
    None = 0,
    Reinhard = 1,
    Aces = 2,
    #[default]
    AgX = 3,
}

impl TonemappingMode {
    pub fn as_shader_id(self) -> f32 {
        self as u32 as f32
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct CameraUniform {
    pub(crate) view_proj: [f32; 16],
    pub(crate) eye_pos: [f32; 4],
    pub(crate) viewport_params: [f32; 4],
    pub(crate) light_view_proj: [f32; 16],
    pub(crate) inv_view_proj: [f32; 16],
}

pub const MAX_SCENE_LIGHTS: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct GpuLight {
    pub position: [f32; 4], // xyz = position, w = light_type (0: Directional, 1: Point, 2: Spot)
    pub direction: [f32; 4], // xyz = normalized direction, w = range
    pub color: [f32; 4],    // rgb = color, w = intensity
    pub spot_params: [f32; 4], // x = cos(inner_angle), y = cos(outer_angle), z = enabled (1.0/0.0), w = unused
}

impl Default for GpuLight {
    fn default() -> Self {
        Self {
            position: [0.0; 4],
            direction: [0.0, -1.0, 0.0, 100.0],
            color: [1.0, 1.0, 1.0, 1.0],
            spot_params: [0.0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LightsUniform {
    pub lights: [GpuLight; MAX_SCENE_LIGHTS],
    pub light_count: [u32; 4], // x = count, y = lighting_mode, zw = padding
    pub clip_min: [f32; 4],    // xyz = world min, w > 0.5 enables clipping
    pub clip_max: [f32; 4],    // xyz = world max, w = unused
}

impl Default for LightsUniform {
    fn default() -> Self {
        Self {
            lights: [GpuLight::default(); MAX_SCENE_LIGHTS],
            light_count: [0; 4],
            clip_min: [0.0; 4],
            clip_max: [0.0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct ModelUniform {
    pub(crate) model: [f32; 16],
    pub(crate) color: [f32; 4],
    pub(crate) material: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct SubMeshMaterial {
    pub color: [f32; 4],
    pub material: [f32; 4], // x: metallic, y: roughness, z: emissive, w: texture_pattern
}

impl Default for SubMeshMaterial {
    fn default() -> Self {
        Self {
            color: [0.72, 0.73, 0.75, 1.0],
            material: [0.0, 0.5, 0.0, 0.0],
        }
    }
}

pub struct MeshDrawCall<'a> {
    pub mesh: &'a GpuMesh,
    pub model_matrix: Mat4,
    pub color: [f32; 4],
    pub material: [f32; 4],
    pub show_wireframe: bool,
    pub submesh_materials: &'a [SubMeshMaterial],
    pub texture_bind_group: Option<&'a wgpu::BindGroup>,
}

pub struct GpuMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub vertex_count: u32,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub wireframe_index_buffer: wgpu::Buffer,
    pub wireframe_index_count: u32,
    pub submeshes: Vec<geo_kernel::SubMeshRange>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_viewport_lighting_mode_shader_ids_and_default() {
        assert_eq!(ViewportLightingMode::default(), ViewportLightingMode::Auto);
        assert_eq!(ViewportLightingMode::Auto.as_shader_id(), 0);
        assert_eq!(ViewportLightingMode::Headlight.as_shader_id(), 1);
        assert_eq!(ViewportLightingMode::TwoLightRig.as_shader_id(), 2);
        assert_eq!(ViewportLightingMode::SceneOnly.as_shader_id(), 3);
    }
}
