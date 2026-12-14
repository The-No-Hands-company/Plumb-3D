//! WGSL compute pass for non-destructive GPU `Levels`, `HSL`, `Invert`, `Blur`, `Sharpen`, and `Mask` multiply.

use bytemuck::{Pod, Zeroable};

const GPU_FILTER_MASK_WGSL: &str = r#"
struct FilterUniform {
    mode: u32, // 0=Levels, 1=HSL, 2=Invert, 3=SoftBlur, 4=Sharpen, 5=MultiplyMask
    param_a: f32,
    param_b: f32,
    param_c: f32,
    dims: vec2<u32>,
    _pad: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: FilterUniform;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var mask_tex: texture_2d<f32>;
@group(0) @binding(3) var dst_tex: texture_storage_2d<rgba8unorm, write>;

fn load_clamped(c: vec2<i32>) -> vec4<f32> {
    let cl = clamp(c, vec2<i32>(0), vec2<i32>(params.dims) - vec2<i32>(1));
    return textureLoad(src_tex, cl, 0);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let c = vec2<i32>(gid.xy);
    let px = load_clamped(c);
    var rgb = px.rgb;
    var a = px.a;

    if (params.mode == 0u) {
        let span = max(params.param_b - params.param_a, 0.02);
        let norm = clamp((rgb - vec3<f32>(params.param_a)) / span, vec3<f32>(0.0), vec3<f32>(1.0));
        rgb = pow(norm, vec3<f32>(1.0 / max(params.param_c, 0.2)));
    } else if (params.mode == 1u) {
        let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        rgb = clamp(vec3<f32>(luma) + (rgb - vec3<f32>(luma)) * params.param_a + vec3<f32>(params.param_b), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (params.mode == 2u) {
        rgb = vec3<f32>(1.0) - rgb;
    } else if (params.mode == 3u) {
        let sum = load_clamped(c + vec2<i32>(-1, 0)).rgb + load_clamped(c + vec2<i32>(1, 0)).rgb
                + load_clamped(c + vec2<i32>(0, -1)).rgb + load_clamped(c + vec2<i32>(0, 1)).rgb;
        rgb = (rgb + sum) * 0.2;
    } else if (params.mode == 4u) {
        let nb = (load_clamped(c + vec2<i32>(-1, 0)).rgb + load_clamped(c + vec2<i32>(1, 0)).rgb
                + load_clamped(c + vec2<i32>(0, -1)).rgb + load_clamped(c + vec2<i32>(0, 1)).rgb) * 0.25;
        rgb = clamp(rgb + (rgb - nb) * params.param_a, vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (params.mode == 5u) {
        let m = textureLoad(mask_tex, c, 0).r;
        a = a * m;
    }

    textureStore(dst_tex, c, vec4<f32>(rgb, a));
}
"#;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct FilterUniform {
    mode: u32,
    param_a: f32,
    param_b: f32,
    param_c: f32,
    dims: [u32; 2],
    _pad: [u32; 2],
}

/// GPU compute pass evaluating layer filters and masks directly on `rgba8unorm` textures.
pub struct GpuFilterAndMaskPass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    _out_tex: wgpu::Texture,
    pub out_view: wgpu::TextureView,
    pub dims: [u32; 2],
}

impl GpuFilterAndMaskPass {
    /// Allocates the filter+mask WGSL compute pipeline and output storage texture.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Plumb Painter Filter/Mask Compute WGSL"),
            source: wgpu::ShaderSource::Wgsl(GPU_FILTER_MASK_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Painter Filter/Mask Layout"),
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
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Painter Filter/Mask PipelineLayout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Painter Filter/Mask Pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "main",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Painter Filter/Mask Uniform"),
            size: std::mem::size_of::<FilterUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (_out_tex, out_view) = crate::painter_compute::PainterComputePass::create_storage_canvas(
            device,
            w,
            h,
            "Painter Filter/Mask Output",
        );
        Self {
            pipeline,
            layout,
            uniform,
            _out_tex,
            out_view,
            dims: [w, h],
        }
    }

    /// Dispatches one filter or mask-multiply pass from `src_view` (+ `mask_view`) into `self.out_view`.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        src_view: &wgpu::TextureView,
        mask_view: &wgpu::TextureView,
        mode: u32,
        param_a: f32,
        param_b: f32,
        param_c: f32,
    ) {
        let u = FilterUniform {
            mode,
            param_a,
            param_b,
            param_c,
            dims: self.dims,
            _pad: [0, 0],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Painter Filter/Mask BindGroup"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(src_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(mask_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.out_view),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Painter Filter/Mask Encoder"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Painter Filter/Mask Pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(self.dims[0].div_ceil(8).max(1), self.dims[1].div_ceil(8).max(1), 1);
        }
        queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_uniform_size_should_be_32_bytes() {
        assert_eq!(std::mem::size_of::<FilterUniform>(), 32);
    }
}
