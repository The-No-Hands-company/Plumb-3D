//! Depth-Composited Hybrid SDF / Fractal Viewport Pass (Phase D).

use bytemuck::{Pod, Zeroable};
use core_math::{Mat4, Vec3};

use crate::shaders::HYBRID_SDF_RAYMARCH_SHADER;

/// Supported implicit/fractal raymarch primitives for depth-composited viewport rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum SdfRaymarchKind {
    Sphere = 0,
    RoundedBox = 1,
    Torus = 2,
    Mandelbulb = 3,
}

/// GPU uniform buffer for `HybridSdfPass`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SdfViewportUniform {
    pub inv_view_proj: [[f32; 4]; 4],
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub center_radius: [f32; 4],
    pub color_kind: [f32; 4],
    pub fractal_params: [f32; 4],
}

impl SdfViewportUniform {
    #[must_use]
    pub fn new(
        view_proj: Mat4,
        camera_pos: Vec3,
        center: Vec3,
        radius: f32,
        color: [f32; 3],
        kind: SdfRaymarchKind,
    ) -> Self {
        let inv = view_proj.inverse();
        Self {
            inv_view_proj: inv.to_cols_array_2d(),
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: [camera_pos.x, camera_pos.y, camera_pos.z, 1.0],
            center_radius: [center.x, center.y, center.z, radius.max(0.05)],
            color_kind: [color[0], color[1], color[2], (kind as u32) as f32],
            fractal_params: [8.0, 8.0, 2.0, 0.0],
        }
    }

    #[must_use]
    pub fn with_fractal_params(mut self, power: f32, iterations: u32, bailout: f32) -> Self {
        let p = if power.is_finite() { power.clamp(2.0, 16.0) } else { 8.0 };
        let iters = iterations.clamp(1, 16) as f32;
        let b = if bailout.is_finite() { bailout.clamp(1.2, 8.0) } else { 2.0 };
        self.fractal_params = [p, iters, b, 0.0];
        self
    }
}

/// Depth-composited `wgpu` pipeline for raymarching implicit SDFs/fractals alongside meshes.
pub struct HybridSdfPass {
    pub pipeline: wgpu::RenderPipeline,
    pub bind_group_layout: wgpu::BindGroupLayout,
}

impl HybridSdfPass {
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Hybrid SDF Raymarch Shader"),
            source: wgpu::ShaderSource::Wgsl(HYBRID_SDF_RAYMARCH_SHADER.into()),
        });

        let bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Hybrid SDF Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Hybrid SDF Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Hybrid SDF Raymarch Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            bind_group_layout,
        }
    }

    /// Executes a depth-composited raymarch pass for an implicit SDF / Mandelbulb node.
    pub fn render_sdf(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        uniform: &SdfViewportUniform,
    ) {
        use wgpu::util::DeviceExt;
        let ubo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Hybrid SDF Uniform Buffer"),
            contents: bytemuck::bytes_of(uniform),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Hybrid SDF Bind Group"),
            layout: &self.bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubo.as_entire_binding(),
            }],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Hybrid SDF Encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Hybrid SDF Raymarch Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sdf_uniform_size_is_16_byte_aligned() {
        assert_eq!(std::mem::size_of::<SdfViewportUniform>() % 16, 0);
        let u = SdfViewportUniform::new(
            Mat4::IDENTITY,
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
            1.5,
            [0.8, 0.4, 0.2],
            SdfRaymarchKind::Mandelbulb,
        );
        assert!((u.center_radius[3] - 1.5).abs() < 1e-6);
        assert!((u.color_kind[3] - 3.0).abs() < 1e-6);
    }
}
