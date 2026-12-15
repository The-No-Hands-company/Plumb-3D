//! # render-viewport
//!
//! Real-time interactive 3D viewport renderer powered by `wgpu 23`.
//!
//! ## Key Capabilities
//! - **Forward Rasterization Pipeline**: Studio MatCaps, flat shading, PBR preview, and infinite ground grid.
//! - **Interactive 3D Transform Gizmos**: 3D translation cones, rotation rings, scaling cubes, and planar handles with adaptive camera-distance scaling.
//! - **Actor Glyphs & Overlays**: Directional/point/spot lights, cameras, joints, and spline control cages rendered in real time.
//! - **Sub-Element Selection Overlays**: Vertex points, active edges, creased boundaries, and soft-selection heatmaps.

pub mod camera;
pub mod floating_origin;
pub mod gaussian_pipeline;
pub mod gaussian_render;
pub mod gizmo;
pub mod gizmo_render;
pub mod glyph_render;
pub mod gpu_filter_pass;
pub mod hdri_ibl;
pub mod hybrid_sdf;
pub mod id_pick;
pub mod layer_compute;
pub mod lookdev_udim;
pub mod meshlet;
pub mod npr;
pub mod overlay_render;
pub mod painter_compute;
pub mod pbr_compute;
pub mod udim_array;
pub mod udim_virtual;
pub mod world_brush_gpu;
pub mod viewport_overlays;
pub mod pipeline;
pub mod reference_render;
pub mod rendered_blit;
pub mod renderer;
pub mod bloom_viewport;
pub mod hair_viewport;
pub mod ibl_probe;
pub mod rtao;
pub mod shaders;
pub mod spatial_xr;
pub mod ssr_dof;
pub mod ssao_viewport;
pub mod types;
pub mod id_pick_pass;

pub use camera::{CameraProjection, StandardView, ViewportCamera};
pub use floating_origin::{stream_dirty_slice, FloatingOriginScratch};
pub use gaussian_pipeline::{
    GaussianParamsUniform, GaussianPipeline, GpuGaussianCloud, GpuGaussianInstance,
};
pub use gizmo::{GizmoAxis, GizmoMode, TransformGizmo, TransformOrientation};
pub use gpu_filter_pass::GpuFilterAndMaskPass;
pub use hdri_ibl::{
    config_from_hdri, create_default_hdri_texture, load_equirectangular_hdri,
    upload_equirectangular_hdri_texture, LoadedHdriSummary,
};
pub use hybrid_sdf::{HybridSdfPass, SdfRaymarchKind, SdfViewportUniform};
pub use id_pick::{decode_pick_pixel_r32uint, PickTargetId, ID_PICK_WGSL};
pub use layer_compute::GpuLayerArrayCompositor;
pub use lookdev_udim::{
    create_udim_mesh_pipeline, create_udim_texture_bind_group, create_udim_texture_layout,
    LookDevEnvConfig, StudioHdriPreset,
};
pub use meshlet::{GpuMeshletMesh, MeshletPipeline, MeshletTelemetry};
pub use npr::{NprPipeline, NprSettings};
pub use painter_compute::{
    BrushComputeUniform, GpuBrushCanvas, PainterComputePass, PAINTER_BRUSH_COMPUTE_WGSL,
};
pub use pbr_compute::GpuPbrComputePipeline;
pub use udim_array::{GpuUdimTextureArray, UDIM_TILE_SAMPLE_WGSL};
pub use udim_virtual::VirtualUdimPageTable;
pub use world_brush_gpu::{GpuWorldBrushPass, WORLD_BRUSH_COMPUTE_WGSL};
pub use reference_render::ReferenceImageDrawItem;
pub use rendered_blit::RenderedBlitPass;
pub use renderer::ViewportRenderer;
pub use bloom_viewport::{apply_bloom, ViewportBloomSettings};
pub use hair_viewport::{upload_hair_strands, GpuHairStrands, HairViewportSettings};
pub use ibl_probe::{
    compute_sh_from_procedural, eval_sh_irradiance, IblProbeSettings, IblSh9,
};
pub use pipeline::{compute_cascade_view_projections, CsmCascadeView};
pub use rtao::{RtaoKernel, RtaoSettings};
pub use spatial_xr::{SpatialController, SpatialModelingSession, SpatialToolMode, StereoRig};
pub use ssr_dof::{DofKernel, DofSettings, SsrRaymarcher, SsrSettings};
pub use ssao_viewport::{SsaoKernel, SsaoSettings};
pub use types::{
    GpuLight, GpuMesh, LightsUniform, MeshDrawCall, SubMeshMaterial, TonemappingMode,
    ViewportLightingMode, ViewportShadingMode, MAX_SCENE_LIGHTS,
};
pub use id_pick_pass::{compute_camera_relative_origins, IdPickPass};
pub use viewport_overlays::{MeasurementUnit, NormalsDisplayMode, OverlaySettings};
