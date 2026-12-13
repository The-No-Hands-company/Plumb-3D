//! Live `wgpu::ComputePipeline` dispatch for GPU storage-texture brush stamping.

use bytemuck::{Pod, Zeroable};

/// WGSL compute shader operating directly on an `rgba8unorm` storage texture.
pub const PAINTER_BRUSH_COMPUTE_WGSL: &str = r#"
struct BrushComputeUniform {
    center_uv: vec2<f32>,
    radius_uv: f32,
    strength: f32,
    color: vec4<f32>,
    dims: vec2<u32>,
    _pad: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: BrushComputeUniform;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, read_write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let uv = (vec2<f32>(gid.xy) + vec2<f32>(0.5)) / vec2<f32>(params.dims);
    let dist = distance(uv, params.center_uv);
    if (dist > params.radius_uv) {
        return;
    }
    let t = clamp(1.0 - dist / max(params.radius_uv, 1e-5), 0.0, 1.0);
    let falloff = t * t * (3.0 - 2.0 * t);
    let w = clamp(falloff * params.strength, 0.0, 1.0);
    let prev = textureLoad(dst_tex, vec2<i32>(gid.xy));
    let out_col = mix(prev, params.color, w);
    textureStore(dst_tex, vec2<i32>(gid.xy), out_col);
}
"#;

/// Uniform buffer uploaded per GPU brush dab (16-byte aligned, 48 bytes total).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct BrushComputeUniform {
    pub center_uv: [f32; 2],
    pub radius_uv: f32,
    pub strength: f32,
    pub color: [f32; 4],
    pub dims: [u32; 2],
    pub _pad: [u32; 2],
}

/// Persistent GPU compute pass that stamps brush dabs directly on `rgba8unorm` storage textures.
pub struct PainterComputePass {
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
}

impl PainterComputePass {
    /// Creates the WGSL compute pipeline and uniform buffer on `device`.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Plumb Painter Brush Compute WGSL"),
            source: wgpu::ShaderSource::Wgsl(PAINTER_BRUSH_COMPUTE_WGSL.into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Painter Compute BindGroupLayout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::ReadWrite,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Painter Compute PipelineLayout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Painter Brush Compute Pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "main",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Painter Brush Uniform Buffer"),
            size: std::mem::size_of::<BrushComputeUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            bind_group_layout,
            uniform_buffer,
        }
    }

    /// Allocates a persistent `rgba8unorm` texture usable both for compute read/write and sampling.
    #[must_use]
    pub fn create_storage_canvas(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        label: &str,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    /// Dispatches one brush dab directly on `canvas_view` without CPU readback.
    pub fn dispatch_brush_dab(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        canvas_view: &wgpu::TextureView,
        params: &BrushComputeUniform,
    ) {
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(params));
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Painter Compute BindGroup"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(canvas_view),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Painter Compute Dispatch"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Painter Brush Compute Pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            let gx = params.dims[0].div_ceil(8).max(1);
            let gy = params.dims[1].div_ceil(8).max(1);
            pass.dispatch_workgroups(gx, gy, 1);
        }
        queue.submit(std::iter::once(encoder.finish()));
    }
}

/// Persistent GPU brush canvas pairing a [`PainterComputePass`] with its storage texture.
pub struct GpuBrushCanvas {
    pass: PainterComputePass,
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    dims: [u32; 2],
}

impl GpuBrushCanvas {
    /// Allocates a persistent `width x height` GPU storage canvas ready for live compute dabs.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let pass = PainterComputePass::new(device);
        let (_texture, view) =
            PainterComputePass::create_storage_canvas(device, w, h, "Plumb Painter GPU Canvas");
        Self {
            pass,
            _texture,
            view,
            dims: [w, h],
        }
    }

    /// Returns the `[width, height]` of this storage canvas.
    #[must_use]
    pub const fn dims(&self) -> [u32; 2] {
        self.dims
    }

    /// Dispatches one soft brush dab directly onto the persistent GPU storage texture.
    pub fn stamp_dab(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        center_uv: [f32; 2],
        radius_uv: f32,
        strength: f32,
        color: [f32; 4],
    ) {
        let uniform = BrushComputeUniform {
            center_uv,
            radius_uv,
            strength,
            color,
            dims: self.dims,
            _pad: [0, 0],
        };
        self.pass
            .dispatch_brush_dab(device, queue, &self.view, &uniform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brush_compute_uniform_size_should_be_16_byte_aligned() {
        let size = std::mem::size_of::<BrushComputeUniform>();
        assert_eq!(size, 48);
        assert_eq!(size % 16, 0);
    }
}
