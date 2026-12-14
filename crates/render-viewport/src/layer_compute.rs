//! GPU `Texture2dArray` multi-layer compositor and non-destructive filter WGSL compute pass.

use bytemuck::{Pod, Zeroable};

const LAYER_ARRAY_COMPOSITE_WGSL: &str = r#"
struct LayerArrayUniform {
    layer_count: u32,
    blend_mode: u32,
    opacity: f32,
    gamma: f32,
    dims: vec2<u32>,
    _pad: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: LayerArrayUniform;
@group(0) @binding(1) var layer_array: texture_2d_array<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn blend_rgb(dst: vec3<f32>, src: vec3<f32>, mode: u32) -> vec3<f32> {
    if (mode == 1u) { return dst * src; }
    if (mode == 2u) { return min(dst + src, vec3<f32>(1.0)); }
    if (mode == 3u) { return vec3<f32>(1.0) - (vec3<f32>(1.0) - dst) * (vec3<f32>(1.0) - src); }
    if (mode == 4u) {
        let low = 2.0 * dst * src;
        let high = vec3<f32>(1.0) - 2.0 * (vec3<f32>(1.0) - dst) * (vec3<f32>(1.0) - src);
        return select(high, low, dst < vec3<f32>(0.5));
    }
    return src;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let c = vec2<i32>(gid.xy);
    var acc = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    for (var i = 0u; i < params.layer_count; i = i + 1u) {
        let s = textureLoad(layer_array, c, i32(i), 0);
        let a = clamp(s.a * params.opacity, 0.0, 1.0);
        let blended = blend_rgb(acc.rgb, s.rgb, params.blend_mode);
        acc = vec4<f32>(mix(acc.rgb, blended, a), max(acc.a, a));
    }
    let g = max(params.gamma, 0.1);
    let final_rgb = pow(clamp(acc.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / g));
    textureStore(out_tex, c, vec4<f32>(final_rgb, acc.a));
}
"#;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LayerArrayUniform {
    layer_count: u32,
    blend_mode: u32,
    opacity: f32,
    gamma: f32,
    dims: [u32; 2],
    _pad: [u32; 2],
}

/// Persistent GPU `Texture2dArray` layer compositor supporting up to `max_layers` slices.
pub struct GpuLayerArrayCompositor {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    array_tex: wgpu::Texture,
    array_view: wgpu::TextureView,
    _out_tex: wgpu::Texture,
    pub out_view: wgpu::TextureView,
    pub dims: [u32; 2],
    pub max_layers: u32,
}

impl GpuLayerArrayCompositor {
    /// Creates a persistent GPU `Texture2dArray` (`width x height x max_layers`) and compute pipeline.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32, max_layers: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let layers = max_layers.clamp(1, 16);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Plumb Painter Layer Array Compute WGSL"),
            source: wgpu::ShaderSource::Wgsl(LAYER_ARRAY_COMPOSITE_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Layer Array Compute Layout"),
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
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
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
            label: Some("Layer Array PipelineLayout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Layer Array Compute Pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "main",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Layer Array Uniform"),
            size: std::mem::size_of::<LayerArrayUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let array_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Painter GPU Layer Array"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: layers,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let array_view = array_tex.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let (out_tex, out_view) = crate::painter_compute::PainterComputePass::create_storage_canvas(
            device,
            w,
            h,
            "Layer Array Composited Out",
        );

        Self {
            pipeline,
            layout,
            uniform,
            array_tex,
            array_view,
            _out_tex: out_tex,
            out_view,
            dims: [w, h],
            max_layers: layers,
        }
    }

    /// Uploads `rgba` pixels into array slice `layer_index`.
    pub fn upload_layer_slice(&self, queue: &wgpu::Queue, layer_index: u32, rgba: &[u8]) {
        let [w, h] = self.dims;
        if layer_index >= self.max_layers || rgba.len() != (w * h * 4) as usize {
            return;
        }
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.array_tex,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer_index,
                },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Dispatches the WGSL compute compositor across `layer_count` slices into `self.out_view`.
    pub fn dispatch_composite(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layer_count: u32,
        blend_mode: u32,
        opacity: f32,
        gamma: f32,
    ) {
        let u = LayerArrayUniform {
            layer_count: layer_count.min(self.max_layers),
            blend_mode,
            opacity,
            gamma,
            dims: self.dims,
            _pad: [0, 0],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Layer Array BindGroup"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.array_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.out_view),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Layer Array Composite Encoder"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Layer Array Composite Pass"),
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
    fn test_layer_array_uniform_size_should_be_32_bytes() {
        assert_eq!(std::mem::size_of::<LayerArrayUniform>(), 32);
    }
}
