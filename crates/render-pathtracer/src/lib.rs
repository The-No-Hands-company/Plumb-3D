//! # crates/render-pathtracer
//!
//! Pure-Rust physically based Monte Carlo production path tracer.
//!
//! Provides an offline, multi-threaded CPU render engine for final image
//! and cinematic synthesis in Plumb 3D.
//!
//! Features:
//! - Multi-threaded Rayon parallel execution across all CPU cores.
//! - Bounding Volume Hierarchy (BVH) for O(log N) ray-triangle traversal.
//! - Microfacet PBR BSDF: Lambertian diffuse, specular metallic, dielectric glass/water refraction, and emissive area lights.
//! - Next Event Estimation (NEE) direct light sampling for clean, low-noise renders.
//! - Progressive accumulation buffer with interactive intermediate preview support.
//! - Reinhard/Filmic tone mapping and sRGB gamma correction.
//! - Direct export to PNG images.

pub mod baker;
pub mod bevel_normal;
pub mod bsdf;
pub mod color_management;
pub mod bvh;
pub mod camera;
pub mod cryptomatte;
pub mod delegate;
pub mod denoiser;
pub mod env_map;
pub mod gpu_pathtracer;
pub mod hardware_rt;
pub mod integrator;
pub mod material;
pub mod post_process;
pub mod renderer;
pub mod scene;

#[cfg(test)]
mod tests;

pub use baker::{bake_texture, BakeMapType, BakeSettings};
pub use bevel_normal::compute_beveled_normal;
pub use bvh::{BvhNode, RayHit, Triangle};
pub use camera::PathtracerCamera;
pub use cryptomatte::{cryptomatte_id_hash, CryptomatteBuffer};
pub use color_management::{
    apply_view_transform, ColorLook, ColorManagementSettings, ColorSpace, ViewTransform,
};
pub use delegate::PathTracerDelegate;
pub use denoiser::{denoise_radiance, denoise_radiance_guided, DenoiseSettings};
pub use env_map::EnvImportanceTable;
pub use gpu_pathtracer::{
    pack_scene_for_gpu, GpuBvhNode, GpuCameraUniform, GpuMaterial, GpuTriangle, GPU_PATHTRACER_WGSL,
};
pub use hardware_rt::{
    evaluate_hardware_rt_speedup, BlasGeometryDesc, HardwareRtProfile, RtPerformanceReport,
    TlasInstanceDesc, HARDWARE_RAY_QUERY_WGSL,
};
pub use integrator::{trace_path, trace_path_with_aovs, PathTraceSample};
pub use material::{BsdfSample, Material};
pub use post_process::{apply_post_processing, apply_post_processing_with_aovs, PostProcessSettings};
pub use renderer::{RenderBuffer, RenderPassView, RenderSettings};
pub use scene::PathTracerScene;
