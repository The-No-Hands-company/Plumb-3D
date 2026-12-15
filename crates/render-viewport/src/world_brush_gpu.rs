//! World-space 3D spherical brush WGSL compute pass with X/Y/Z symmetry,
//! alpha mask sampling, and multi-channel (`Albedo`, `Height`, `ORM`) output.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub const WORLD_BRUSH_COMPUTE_WGSL: &str = r#"
struct WorldBrushUniform {
    hit_and_radius: vec4<f32>, // xyz = local_hit, w = world_radius
    color: vec4<f32>,
    params: vec4<f32>,         // x = strength, y = dims.x, z = dims.y, w = alpha_size
    sym_and_pbr: vec4<f32>,    // xyz = sym_mask (0/1), w = unused
    pbr_vals: vec4<f32>,       // x = roughness, y = metallic, z = height_val, w = write_pbr (>0.5)
};

@group(0) @binding(0) var<uniform> brush: WorldBrushUniform;
@group(0) @binding(1) var<storage, read> world_pos: array<vec4<f32>>;
@group(0) @binding(2) var albedo_tex: texture_storage_2d<rgba8unorm, read_write>;
@group(0) @binding(3) var height_tex: texture_storage_2d<rgba8unorm, read_write>;
@group(0) @binding(4) var orm_tex: texture_storage_2d<rgba8unorm, read_write>;
@group(0) @binding(5) var<storage, read> alpha_mask: array<f32>;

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
    let rad = max(brush.hit_and_radius.w, 1e-4);
    let base_hit = brush.hit_and_radius.xyz;
    var min_dist = 1e9;
    var best_delta = vec3<f32>(0.0);

    let sx_lim = select(1, 2, brush.sym_and_pbr.x > 0.5);
    let sy_lim = select(1, 2, brush.sym_and_pbr.y > 0.5);
    let sz_lim = select(1, 2, brush.sym_and_pbr.z > 0.5);
    for (var ix = 0; ix < sx_lim; ix = ix + 1) {
        let mx = select(1.0, -1.0, ix == 1);
        for (var iy = 0; iy < sy_lim; iy = iy + 1) {
            let my = select(1.0, -1.0, iy == 1);
            for (var iz = 0; iz < sz_lim; iz = iz + 1) {
                let mz = select(1.0, -1.0, iz == 1);
                let sym_hit = vec3<f32>(base_hit.x * mx, base_hit.y * my, base_hit.z * mz);
                let d = distance(wp.xyz, sym_hit);
                if (d < min_dist) {
                    min_dist = d;
                    best_delta = wp.xyz - sym_hit;
                }
            }
        }
    }
    if (min_dist > rad) {
        return;
    }
    let t = 1.0 - (min_dist / rad);
    var falloff = t * t * (3.0 - 2.0 * t);

    let a_sz = u32(brush.params.w);
    if (a_sz > 1u) {
        let u = clamp((best_delta.x / rad) * 0.5 + 0.5, 0.0, 1.0);
        let v = clamp((best_delta.y / rad) * 0.5 + 0.5, 0.0, 1.0);
        let ax = min(u32(u * f32(a_sz - 1u)), a_sz - 1u);
        let ay = min(u32(v * f32(a_sz - 1u)), a_sz - 1u);
        falloff = falloff * alpha_mask[ay * a_sz + ax];
    }

    let alpha = clamp(brush.params.x * falloff * brush.color.a, 0.0, 1.0);
    let coord = vec2<i32>(gid.xy);
    let dst_a = textureLoad(albedo_tex, coord);
    textureStore(albedo_tex, coord, vec4<f32>(mix(dst_a.rgb, brush.color.rgb, alpha), max(dst_a.a, alpha)));

    if (brush.pbr_vals.w > 0.5) {
        let dst_h = textureLoad(height_tex, coord);
        let nh = mix(dst_h.r, brush.pbr_vals.z, alpha);
        textureStore(height_tex, coord, vec4<f32>(nh, nh, nh, 1.0));

        let dst_o = textureLoad(orm_tex, coord);
        let nr = mix(dst_o.g, brush.pbr_vals.x, alpha);
        let nm = mix(dst_o.b, brush.pbr_vals.y, alpha);
        textureStore(orm_tex, coord, vec4<f32>(dst_o.r, nr, nm, 1.0));
    }
}
"#;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct WorldBrushUniform {
    hit_and_radius: [f32; 4],
    color: [f32; 4],
    params: [f32; 4],
    sym_and_pbr: [f32; 4],
    pbr_vals: [f32; 4],
}

/// GPU compute pass projecting 3D spherical dabs with symmetry, alpha, and multi-channel PBR.
pub struct GpuWorldBrushPass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    world_pos_buf: wgpu::Buffer,
    alpha_buf: wgpu::Buffer,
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
        let storage_tex = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::ReadWrite,
                format: wgpu::TextureFormat::Rgba8Unorm,
                view_dimension: wgpu::TextureViewDimension::D2,
            },
            count: None,
        };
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
                storage_tex(2),
                storage_tex(3),
                storage_tex(4),
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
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
        let alpha_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("World Brush Alpha Buffer"),
            contents: bytemuck::cast_slice(&[1.0_f32; 64 * 64]),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        Self {
            pipeline,
            layout,
            uniform,
            world_pos_buf,
            alpha_buf,
            dims: [w, h],
        }
    }

    /// Stamps one world-space 3D spherical dab onto `Albedo`, `Height`, and `ORM` with symmetry & alpha.
    #[allow(clippy::too_many_arguments)]
    pub fn stamp_pbr(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        albedo_view: &wgpu::TextureView,
        height_view: &wgpu::TextureView,
        orm_view: &wgpu::TextureView,
        local_hit: [f32; 3],
        world_radius: f32,
        strength: f32,
        color: [f32; 4],
        symmetry: [bool; 3],
        roughness: f32,
        metallic: f32,
        height_val: f32,
        multi_channel: bool,
        alpha_64x64: Option<&[f32]>,
    ) {
        let mut alpha_dim = 0.0_f32;
        if let Some(mask) = alpha_64x64 {
            if mask.len() == 64 * 64 {
                queue.write_buffer(&self.alpha_buf, 0, bytemuck::cast_slice(mask));
                alpha_dim = 64.0;
            }
        }
        let u = WorldBrushUniform {
            hit_and_radius: [local_hit[0], local_hit[1], local_hit[2], world_radius],
            color,
            params: [strength, self.dims[0] as f32, self.dims[1] as f32, alpha_dim],
            sym_and_pbr: [
                if symmetry[0] { 1.0 } else { 0.0 },
                if symmetry[1] { 1.0 } else { 0.0 },
                if symmetry[2] { 1.0 } else { 0.0 },
                0.0,
            ],
            pbr_vals: [
                roughness,
                metallic,
                height_val,
                if multi_channel { 1.0 } else { 0.0 },
            ],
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
                    resource: wgpu::BindingResource::TextureView(albedo_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(height_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(orm_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: self.alpha_buf.as_entire_binding(),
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
    fn test_world_brush_wgsl_should_support_symmetry_alpha_and_pbr() {
        assert!(WORLD_BRUSH_COMPUTE_WGSL.contains("distance(wp.xyz, sym_hit)"));
        assert!(WORLD_BRUSH_COMPUTE_WGSL.contains("alpha_mask"));
        assert!(WORLD_BRUSH_COMPUTE_WGSL.contains("orm_tex"));
    }
}
