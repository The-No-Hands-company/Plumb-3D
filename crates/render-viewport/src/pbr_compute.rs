//! Zero-readback GPU-resident PBR texture pipeline (`Albedo`, `Height`, `Normal`, `ORM`)
//! with live WGSL Sobel normal generation and direct viewport `BindGroup` binding.

use bytemuck::{Pod, Zeroable};

use crate::painter_compute::{BrushComputeUniform, PainterComputePass};
use crate::renderer::ViewportRenderer;

const SOBEL_NORMAL_WGSL: &str = r#"
struct SobelUniform {
    strength: f32,
    _pad: f32,
    dims: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: SobelUniform;
@group(0) @binding(1) var height_tex: texture_2d<f32>;
@group(0) @binding(2) var normal_out: texture_storage_2d<rgba8unorm, write>;

fn sample_h(c: vec2<i32>) -> f32 {
    let clamped = clamp(c, vec2<i32>(0), vec2<i32>(params.dims) - vec2<i32>(1));
    return textureLoad(height_tex, clamped, 0).r;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let c = vec2<i32>(gid.xy);
    let dx = (sample_h(c + vec2<i32>(1, -1)) + 2.0 * sample_h(c + vec2<i32>(1, 0)) + sample_h(c + vec2<i32>(1, 1)))
           - (sample_h(c + vec2<i32>(-1, -1)) + 2.0 * sample_h(c + vec2<i32>(-1, 0)) + sample_h(c + vec2<i32>(-1, 1)));
    let dy = (sample_h(c + vec2<i32>(-1, 1)) + 2.0 * sample_h(c + vec2<i32>(0, 1)) + sample_h(c + vec2<i32>(1, 1)))
           - (sample_h(c + vec2<i32>(-1, -1)) + 2.0 * sample_h(c + vec2<i32>(0, -1)) + sample_h(c + vec2<i32>(1, -1)));
    let n = normalize(vec3<f32>(-dx * params.strength, -dy * params.strength, 1.0));
    textureStore(normal_out, c, vec4<f32>(n * 0.5 + vec3<f32>(0.5), 1.0));
}
"#;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct SobelUniform {
    strength: f32,
    _pad: f32,
    dims: [u32; 2],
}

/// GPU-resident PBR texture suite that stamps dabs and generates Sobel normals without CPU readback.
pub struct GpuPbrComputePipeline {
    brush_pass: PainterComputePass,
    sobel_pipeline: wgpu::ComputePipeline,
    sobel_layout: wgpu::BindGroupLayout,
    sobel_uniform: wgpu::Buffer,
    _albedo_tex: wgpu::Texture,
    pub albedo_view: wgpu::TextureView,
    _height_tex: wgpu::Texture,
    pub height_view: wgpu::TextureView,
    _normal_tex: wgpu::Texture,
    pub normal_view: wgpu::TextureView,
    _orm_tex: wgpu::Texture,
    pub orm_view: wgpu::TextureView,
    pub dims: [u32; 2],
}

impl GpuPbrComputePipeline {
    /// Allocates persistent GPU storage textures (`Albedo`, `Height`, `Normal`, `ORM`) and compute pipelines.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let brush_pass = PainterComputePass::new(device);

        let sobel_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Plumb Painter Sobel Compute WGSL"),
            source: wgpu::ShaderSource::Wgsl(SOBEL_NORMAL_WGSL.into()),
        });
        let sobel_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Painter Sobel BindGroupLayout"),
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
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let sobel_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Painter Sobel PipelineLayout"),
            bind_group_layouts: &[&sobel_layout],
            push_constant_ranges: &[],
        });
        let sobel_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Painter Sobel Compute Pipeline"),
            layout: Some(&sobel_pipeline_layout),
            module: &sobel_shader,
            entry_point: "main",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        let sobel_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Painter Sobel Uniform"),
            size: std::mem::size_of::<SobelUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let (albedo_tex, albedo_view) =
            PainterComputePass::create_storage_canvas(device, w, h, "GPU PBR Albedo");
        let (height_tex, height_view) =
            PainterComputePass::create_storage_canvas(device, w, h, "GPU PBR Height");
        let (_normal_tex, normal_view) =
            PainterComputePass::create_storage_canvas(device, w, h, "GPU PBR Normal");
        let (orm_tex, orm_view) =
            PainterComputePass::create_storage_canvas(device, w, h, "GPU PBR ORM");

        Self {
            brush_pass,
            sobel_pipeline,
            sobel_layout,
            sobel_uniform,
            _albedo_tex: albedo_tex,
            albedo_view,
            _height_tex: height_tex,
            height_view,
            _normal_tex,
            normal_view,
            _orm_tex: orm_tex,
            orm_view,
            dims: [w, h],
        }
    }

    /// Uploads initial CPU-composited RGBA8 pixels into the GPU storage textures so GPU-resident
    /// painting starts from the existing layer stack rather than a blank canvas.
    pub fn seed_from_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        albedo_rgba: &[u8],
        height_rgba: &[u8],
        orm_rgba: &[u8],
        normal_strength: f32,
    ) {
        let [w, h] = self.dims;
        let expected = (w as usize) * (h as usize) * 4;
        let upload = |tex: &wgpu::Texture, data: &[u8]| {
            if data.len() == expected {
                queue.write_texture(
                    wgpu::ImageCopyTexture {
                        texture: tex,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    data,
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
        };
        upload(&self._albedo_tex, albedo_rgba);
        upload(&self._height_tex, height_rgba);
        upload(&self._orm_tex, orm_rgba);
        self.dispatch_sobel_normal(device, queue, normal_strength);
    }

    /// Stamps a multi-channel dab on GPU (`Albedo` + `Height`) and recomputes `Normal` via Sobel WGSL.
    pub fn stamp_pbr_dab(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        center_uv: [f32; 2],
        radius_uv: f32,
        strength: f32,
        albedo_rgba: [f32; 4],
        height_val: f32,
        normal_strength: f32,
    ) {
        self.brush_pass.dispatch_brush_dab(
            device,
            queue,
            &self.albedo_view,
            &BrushComputeUniform {
                center_uv,
                radius_uv,
                strength,
                color: albedo_rgba,
                dims: self.dims,
                _pad: [0, 0],
            },
        );
        self.brush_pass.dispatch_brush_dab(
            device,
            queue,
            &self.height_view,
            &BrushComputeUniform {
                center_uv,
                radius_uv,
                strength,
                color: [height_val, height_val, height_val, 1.0],
                dims: self.dims,
                _pad: [0, 0],
            },
        );
        self.dispatch_sobel_normal(device, queue, normal_strength);
    }

    /// Dispatches the WGSL Sobel filter from `height_view` directly into `normal_view`.
    pub fn dispatch_sobel_normal(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        strength: f32,
    ) {
        let u = SobelUniform {
            strength,
            _pad: 0.0,
            dims: self.dims,
        };
        queue.write_buffer(&self.sobel_uniform, 0, bytemuck::bytes_of(&u));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Painter Sobel BindGroup"),
            layout: &self.sobel_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.sobel_uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.height_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.normal_view),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Painter Sobel Encoder"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Painter Sobel Pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.sobel_pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(self.dims[0].div_ceil(8).max(1), self.dims[1].div_ceil(8).max(1), 1);
        }
        queue.submit(std::iter::once(encoder.finish()));
    }

    /// Creates a zero-copy viewport PBR `BindGroup` directly referencing the GPU storage textures.
    #[must_use]
    pub fn create_viewport_bind_group(&self, renderer: &ViewportRenderer) -> wgpu::BindGroup {
        renderer.create_pbr_texture_bind_group(&self.albedo_view, &self.normal_view, &self.orm_view)
    }

    /// Lazily reads back the GPU-resident `Albedo` storage texture into CPU RGBA8 bytes.
    pub fn readback_albedo_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, String> {
        self.readback_texture_rgba(device, queue, &self._albedo_tex)
    }

    /// Lazily reads back the GPU-resident `Height` storage texture into CPU RGBA8 bytes.
    pub fn readback_height_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, String> {
        self.readback_texture_rgba(device, queue, &self._height_tex)
    }

    /// Lazily reads back the GPU-resident `Normal` storage texture into CPU RGBA8 bytes.
    pub fn readback_normal_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, String> {
        self.readback_texture_rgba(device, queue, &self._normal_tex)
    }

    /// Lazily reads back the GPU-resident `ORM` storage texture into CPU RGBA8 bytes.
    pub fn readback_orm_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, String> {
        self.readback_texture_rgba(device, queue, &self._orm_tex)
    }

    fn readback_texture_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex: &wgpu::Texture,
    ) -> Result<Vec<u8>, String> {
        let [w, h] = self.dims;
        let unpadded_bpr = w * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bpr = unpadded_bpr.div_ceil(align) * align;
        let buf_size = u64::from(padded_bpr) * u64::from(h);

        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Painter GPU Readback Staging"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Painter GPU Readback Encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &staging,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|_| "GPU readback channel closed".to_string())?
            .map_err(|e| format!("GPU buffer map failed: {e:?}"))?;

        let mapped = slice.get_mapped_range();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h as usize {
            let start = row * padded_bpr as usize;
            out.extend_from_slice(&mapped[start..start + unpadded_bpr as usize]);
        }
        drop(mapped);
        staging.unmap();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sobel_uniform_size_should_be_16_bytes() {
        assert_eq!(std::mem::size_of::<SobelUniform>(), 16);
    }
}
