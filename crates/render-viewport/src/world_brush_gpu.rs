//! World-space 3D spherical brush WGSL compute pass (zero UV-seam distortion on GPU).

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub const WORLD_BRUSH_COMPUTE_WGSL: &str = r#"
struct WorldBrushUniform {
    hit_and_radius: vec4<f32>, // xyz = local_hit, w = world_radius
    color: vec4<f32>,
    params: vec4<f32>,         // x = strength, y = dims.x, z = dims.y, w = unused
};

@group(0) @binding(0) var<uniform> brush: WorldBrushUniform;
@group(0) @binding(1) var<storage, read> world_pos: array<vec4<f32>>;
@group(0) @binding(2) var canvas_tex: texture_storage_2d<rgba8unorm, read_write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u32(brush.params.y);
    let h = u32(brush.params.z);
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let wp = world_pos[idx];
    if (wp.w < 0.5) {
        return;
    }
    let dist = distance(wp.xyz, brush.hit_and_radius.xyz);
    let rad = max(brush.hit_and_radius.w, 1e-4);
    if (dist > rad) {
        return;
    }
    let t = 1.0 - (dist / rad);
    let falloff = t * t * (3.0 - 2.0 * t);
    let alpha = clamp(brush.params.x * falloff * brush.color.a, 0.0, 1.0);
    let dst = textureLoad(canvas_tex, vec2<i32>(gid.xy));
    let out_rgb = mix(dst.rgb, brush.color.rgb, alpha);
    textureStore(canvas_tex, vec2<i32>(gid.xy), vec4<f32>(out_rgb, max(dst.a, alpha)));
}
"#;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct WorldBrushUniform {
    hit_and_radius: [f32; 4],
    color: [f32; 4],
    params: [f32; 4],
}

/// GPU compute pass that projects 3D spherical dabs across all UV islands via `world_pos`.
pub struct GpuWorldBrushPass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    world_pos_buf: wgpu::Buffer,
    dims: [u32; 2],
}

impl GpuWorldBrushPass {
    /// Allocates the world-space brush compute pipeline and uploads `world_pos_xyz_valid`.
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        world_pos_xyz_valid: &[[f32; 4]],
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("World Brush Compute WGSL"),
            source: wgpu::ShaderSource::Wgsl(WORLD_BRUSH_COMPUTE_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("World Brush Layout"),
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
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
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
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("World Brush Pipeline Layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("World Brush Pipeline"),
            layout: Some(&pl),
            module: &shader,
            entry_point: "main",
            compilation_options: Default::default(),
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("World Brush Uniform"),
            size: std::mem::size_of::<WorldBrushUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let fallback = vec![[0.0_f32; 4]; (w * h) as usize];
        let src = if world_pos_xyz_valid.len() == (w * h) as usize {
            world_pos_xyz_valid
        } else {
            &fallback
        };
        let world_pos_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("World Brush Position Buffer"),
            contents: bytemuck::cast_slice(src),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        Self {
            pipeline,
            layout,
            uniform,
            world_pos_buf,
            dims: [w, h],
        }
    }

    /// Stamps one world-space 3D spherical dab directly onto `target_view`.
    pub fn stamp(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        local_hit: [f32; 3],
        world_radius: f32,
        strength: f32,
        color: [f32; 4],
    ) {
        let u = WorldBrushUniform {
            hit_and_radius: [local_hit[0], local_hit[1], local_hit[2], world_radius],
            color,
            params: [strength, self.dims[0] as f32, self.dims[1] as f32, 0.0],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("World Brush BG"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.world_pos_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(target_view),
                },
            ],
        });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("World Brush Encoder"),
        });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(self.dims[0].div_ceil(8), self.dims[1].div_ceil(8), 1);
        }
        queue.submit(std::iter::once(enc.finish()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_brush_wgsl_should_use_3d_distance() {
        assert!(WORLD_BRUSH_COMPUTE_WGSL.contains("distance(wp.xyz, brush.hit_and_radius.xyz)"));
    }
}
